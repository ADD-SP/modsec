//! Safe, bounded XPath-like selectors used by the supported CRS XML targets.
//!
//! Implements a small local XPath subset: absolute child paths, `/*`, `//@*`
//! and named attributes. Prefixed element QNames are resolved from the
//! caller-supplied namespace table (never implicitly from document bindings).
//! Predicates and axes other than child/attribute remain unsupported.

use roxmltree::{Document, Node};
use std::borrow::Cow;
use std::collections::BTreeMap;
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
    let source = without_doctype(source)?;
    let document = Document::parse(&source).map_err(|e| XmlError(format!("invalid XML: {e}")))?;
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
    select_with_namespaces(source, selector, &BTreeMap::new())
}

/// Select elements using caller-provided XPath prefix-to-namespace bindings.
/// Prefixes are resolved against the supplied table (not declarations in the
/// document); unbound and unknown prefixes are reported as selector errors.
pub fn select_with_namespaces(
    source: &str,
    selector: &str,
    namespaces: &BTreeMap<String, String>,
) -> Result<Vec<XmlValue>, XmlError> {
    let source = without_doctype(source)?;
    let document = Document::parse(&source).map_err(|e| XmlError(format!("invalid XML: {e}")))?;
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
                    .any(|part| part.is_empty() || !valid_qname(part))
            {
                return Err(XmlError(format!("unsupported XML selector: {selector}")));
            }
            let expanded: Result<Vec<_>, _> = parts
                .iter()
                .map(|part| {
                    if let Some((prefix, local)) = part.split_once(':') {
                        let uri = namespaces.get(prefix).ok_or_else(|| {
                            XmlError(format!("unbound or unknown XML namespace prefix: {prefix}"))
                        })?;
                        if !valid_name(prefix) || !valid_name(local) {
                            return Err(XmlError(format!("unsupported XML selector: {selector}")));
                        }
                        Ok((Some(uri.as_str()), local))
                    } else {
                        Ok((None, *part))
                    }
                })
                .collect();
            let expanded = expanded?;
            let mut current = vec![root];
            for (index, _part) in parts.iter().enumerate() {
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
                            .filter(|child| {
                                child.tag_name().name() == expanded[index].1
                                    && child.tag_name().namespace() == expanded[index].0
                            })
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

/// Ignore a document type declaration without loading external subsets/entities.
/// `roxmltree` intentionally rejects every DTD, while ModSecurity accepts safe
/// documents carrying an external-ID declaration. The scanner only removes the
/// declaration itself; all remaining XML is still parsed strictly.
fn without_doctype(source: &str) -> Result<Cow<'_, str>, XmlError> {
    let Some(start) = source.find("<!DOCTYPE") else {
        return Ok(Cow::Borrowed(source));
    };
    let bytes = source.as_bytes();
    let mut quote = None;
    let mut subset_depth = 0usize;
    let mut end = None;
    for (offset, byte) in bytes.iter().copied().enumerate().skip(start + 9) {
        if let Some(delimiter) = quote {
            if byte == delimiter {
                quote = None;
            }
            continue;
        }
        match byte {
            b'\'' | b'"' => quote = Some(byte),
            b'[' => subset_depth += 1,
            b']' if subset_depth > 0 => subset_depth -= 1,
            b'>' if subset_depth == 0 => {
                end = Some(offset + 1);
                break;
            }
            _ => {}
        }
    }
    let Some(end) = end else {
        return Err(XmlError(
            "invalid XML: unterminated DOCTYPE declaration".into(),
        ));
    };
    let mut sanitized = String::with_capacity(source.len() - (end - start));
    sanitized.push_str(&source[..start]);
    sanitized.push_str(&source[end..]);
    Ok(Cow::Owned(sanitized))
}

fn valid_qname(name: &str) -> bool {
    let mut parts = name.split(':');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(local), None, None) => valid_name(local),
        (Some(prefix), Some(local), None) => valid_name(prefix) && valid_name(local),
        _ => false,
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
    fn xpath_accepts_external_entity_doctype_without_resolving_it() {
        let xml = "<?xml version=\"1.0\"?><!DOCTYPE author [<!ELEMENT book ANY><!ENTITY js SYSTEM \"/etc/passwd\">]><bookstore><some-tag>aaa</some-tag><some-tag>bbb</some-tag></bookstore>";
        assert_eq!(select(xml, "/*").unwrap()[0].value, "aaabbb");
    }

    #[test]
    fn malformed_document_remains_a_fatal_xml_error_after_doctype_filtering() {
        assert!(select("<!DOCTYPE root><root><broken></root>", "/*").is_err());
        assert!(select("<!DOCTYPE root [", "/*").is_err());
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
    fn caller_namespace_bindings_select_expanded_names_and_report_unbound_prefixes() {
        let xml = "<r xmlns:a='urn:one' xmlns:b='urn:two'><a:item>one</a:item><b:item>two</b:item><item>plain</item></r>";
        let bindings = BTreeMap::from([
            ("x".to_owned(), "urn:one".to_owned()),
            ("x2".to_owned(), "urn:two".to_owned()),
        ]);
        let values = select_with_namespaces(xml, "/r/x:item", &bindings).unwrap();
        assert_eq!(
            values.iter().map(|v| v.value.as_str()).collect::<Vec<_>>(),
            ["one"]
        );
        assert_eq!(
            select_with_namespaces(xml, "/r/x2:item", &bindings).unwrap()[0].value,
            "two"
        );
        assert!(
            select_with_namespaces(xml, "/r/missing:item", &bindings)
                .unwrap_err()
                .to_string()
                .contains("prefix")
        );
        assert!(select_with_namespaces(xml, "/r/x:item", &BTreeMap::new()).is_err());
        assert_eq!(
            select_with_namespaces(xml, "/r/item", &bindings).unwrap()[0].value,
            "plain"
        );
        // Prefix spelling is immaterial: the supplied mapping, not the
        // document's chosen prefixes, determines expanded-name matching.
        assert_eq!(
            select_with_namespaces(xml, "/r/x:item/x:item", &bindings)
                .unwrap()
                .len(),
            0
        );
        assert!(select_with_namespaces(xml, "/r/x:", &bindings).is_err());
        assert!(
            select_with_namespaces(
                xml,
                "/r/x:item",
                &BTreeMap::from([("x".to_owned(), "urn:absent".to_owned())])
            )
            .unwrap()
            .is_empty()
        );
    }

    #[test]
    fn rejects_malformed_xml_and_unknown_selector_but_accepts_declaration() {
        assert!(select("<root>", "/*").is_err());
        assert_eq!(select("<!DOCTYPE root><root/>", "/*").unwrap().len(), 1);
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
