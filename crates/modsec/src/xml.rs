//! Safe, bounded XPath-like selectors used by the supported CRS XML targets.
//!
//! Implements a small local XPath subset: absolute child paths, `/*`, `//@*`
//! and named attributes. Predicates, axes other than child/attribute and
//! namespace prefixes and namespace bindings are intentionally unsupported;
//! prefixed QNames are rejected rather than treated as unmatched local names.

use roxmltree::{Document, Node};
use std::error::Error;
use std::fmt;

/// A selected XML node value, retaining whether it came from an attribute.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XmlValue {
    /// Element text content or attribute value.
    pub value: String,
    /// Attribute name, or `None` for an element.
    pub attribute: Option<String>,
    /// Absolute element path used for XML-derived argument names.
    pub(crate) element_path: Option<String>,
}

/// Extract ordinary leaf element text as name/value pairs in document order.
/// The existing safe `roxmltree` parser is used; mixed-content and container
/// elements are deliberately not projected as arguments.
pub(crate) fn leaf_arguments(source: &str) -> Result<Vec<XmlValue>, XmlError> {
    if source.contains("<!DOCTYPE") || source.contains("<!doctype") {
        return Err(XmlError("DOCTYPE declarations are unsupported".into()));
    }
    let document = Document::parse(source).map_err(|e| XmlError(format!("invalid XML: {e}")))?;
    Ok(document
        .descendants()
        .filter(Node::is_element)
        .filter(|node| node.children().all(|child| !child.is_element()))
        .map(|node| {
            let value = element_string_value(node);
            XmlValue {
                value,
                attribute: None,
                element_path: Some(element_path(node)),
            }
        })
        .collect())
}

fn element_path(node: Node<'_, '_>) -> String {
    let mut names: Vec<_> = node
        .ancestors()
        .filter(Node::is_element)
        .map(|element| element.tag_name().name().to_owned())
        .collect();
    names.reverse();
    names.join(".")
}

/// XML parsing or unsupported selector failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XmlError(String);

impl fmt::Display for XmlError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl Error for XmlError {}

/// XPath element string-value: concatenation of descendant text nodes in document order.
fn element_string_value(node: Node<'_, '_>) -> String {
    node.descendants()
        .filter(Node::is_text)
        .filter_map(|text| text.text())
        .collect()
}

/// Parse and select against an XML document without resolving external data.
pub fn select(source: &str, selector: &str) -> Result<Vec<XmlValue>, XmlError> {
    if source.contains("<!DOCTYPE") || source.contains("<!doctype") {
        return Err(XmlError("DOCTYPE declarations are unsupported".into()));
    }
    let document = Document::parse(source).map_err(|e| XmlError(format!("invalid XML: {e}")))?;
    let root = document.root_element();
    match selector {
        "/*" => Ok(vec![XmlValue {
            value: element_string_value(root),
            attribute: None,
            element_path: None,
        }]),
        "//@*" => Ok(document
            .descendants()
            .filter(Node::is_element)
            .flat_map(|node| {
                node.attributes()
                    .map(|attribute| XmlValue {
                        value: attribute.value().to_owned(),
                        attribute: Some(attribute.name().to_owned()),
                        element_path: None,
                    })
                    .collect::<Vec<_>>()
            })
            .collect()),
        _ if selector.starts_with('/') && !selector.starts_with("//") => {
            let parts: Vec<_> = selector[1..].split('/').collect();
            if parts.is_empty()
                || parts
                    .iter()
                    .any(|part| part.is_empty() || !valid_name(part))
            {
                return Err(XmlError(format!("unsupported XML selector: {selector}")));
            }
            let mut current = vec![root];
            for (index, part) in parts.iter().enumerate() {
                current = current
                    .into_iter()
                    .flat_map(|node| {
                        let candidates = if index == 0 {
                            vec![node]
                        } else {
                            node.children().filter(Node::is_element).collect()
                        };
                        candidates
                            .into_iter()
                            .filter(|child| child.tag_name().name() == *part)
                            .collect::<Vec<_>>()
                    })
                    .collect();
            }
            Ok(current
                .into_iter()
                .map(|node| XmlValue {
                    value: element_string_value(node),
                    attribute: None,
                    element_path: None,
                })
                .collect())
        }
        _ if selector.starts_with("//@") && selector.len() > 3 => {
            let name = &selector[3..];
            if !valid_name(name) {
                return Err(XmlError(format!("unsupported XML selector: {selector}")));
            }
            Ok(document
                .descendants()
                .filter(Node::is_element)
                .filter_map(|node| {
                    node.attribute(name).map(|attribute| XmlValue {
                        value: attribute.to_owned(),
                        attribute: Some(name.to_owned()),
                        element_path: None,
                    })
                })
                .collect())
        }
        _ => Err(XmlError(format!("unsupported XML selector: {selector}"))),
    }
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.'))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn root_and_attributes_preserve_document_order() {
        let xml = "<root><fruit color='red'>apple</fruit><fruit color='gold'>banana</fruit></root>";
        assert_eq!(
            select(xml, "/*")
                .unwrap()
                .iter()
                .map(|v| v.value.as_str())
                .collect::<Vec<_>>(),
            ["applebanana"]
        );
        assert_eq!(
            select(xml, "//@*")
                .unwrap()
                .iter()
                .map(|v| v.value.as_str())
                .collect::<Vec<_>>(),
            ["red", "gold"]
        );
    }
    #[test]
    fn element_value_includes_nested_descendant_text() {
        let values = select("<root><fruit>red<b>gold</b> green</fruit></root>", "/*").unwrap();
        assert_eq!(values[0].value, "redgold green");
        assert_eq!(values.len(), 1);
    }

    #[test]
    fn selects_named_attributes_and_returns_empty_for_absence() {
        let xml = "<fruit color='red'/>";
        assert_eq!(select(xml, "//@color").unwrap()[0].value, "red");
        assert!(select(xml, "//@ripeness").unwrap().is_empty());
        assert_eq!(select(xml, "//@*").unwrap()[0].value, "red");
        assert!(select("<fruit p:color='red' xmlns:p='urn:test'/>", "//@p:color").is_err());
    }

    #[test]
    fn selects_absolute_child_paths_in_document_order_with_string_values() {
        let xml = "<root><item>one<b> nested</b></item><other/><item>two</item></root>";
        let values = select(xml, "/root/item").unwrap();
        assert_eq!(
            values.iter().map(|v| v.value.as_str()).collect::<Vec<_>>(),
            ["one nested", "two"]
        );
        assert!(select(xml, "/root/missing").unwrap().is_empty());
        assert_eq!(select(xml, "/root/item/b").unwrap()[0].value, " nested");
        assert!(select("<root/>", "/root/").is_err());
        assert!(select(xml, "/root/item[1]").is_err());
        assert!(
            select(
                "<root xmlns:p='urn:test'><p:item>value</p:item></root>",
                "/root/p:item"
            )
            .is_err()
        );
    }

    #[test]
    fn rejects_malformed_dtd_and_unknown_selector() {
        assert!(select("<root>", "/*").is_err());
        assert!(select("<!DOCTYPE root><root/>", "/*").is_err());
        assert!(select("<root/>", "//fruit").is_err());
    }

    #[test]
    fn extracts_repeated_leaf_arguments_in_order() {
        let args = leaf_arguments(
            "<root><color>blue</color><fruit>apple</fruit><fruit>pear</fruit></root>",
        )
        .unwrap();
        assert_eq!(
            args.iter()
                .map(|a| (a.element_path.as_deref(), a.value.as_str()))
                .collect::<Vec<_>>(),
            [
                (Some("root.color"), "blue"),
                (Some("root.fruit"), "apple"),
                (Some("root.fruit"), "pear")
            ]
        );
    }
}
