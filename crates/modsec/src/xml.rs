//! Safe, bounded XPath-like selectors used by the supported CRS XML targets.
//!
//! This intentionally implements only `/*` (document element's children) and
//! `//@*` (attributes in document order); other expressions are errors.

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

/// Parse and select against an XML document without resolving external data.
pub fn select(source: &str, selector: &str) -> Result<Vec<XmlValue>, XmlError> {
    if source.contains("<!DOCTYPE") || source.contains("<!doctype") {
        return Err(XmlError("DOCTYPE declarations are unsupported".into()));
    }
    let document = Document::parse(source).map_err(|e| XmlError(format!("invalid XML: {e}")))?;
    let root = document.root_element();
    match selector {
        "/*" => Ok(root
            .children()
            .filter(Node::is_element)
            .map(|node| XmlValue {
                value: node.text().unwrap_or("").to_owned(),
                attribute: None,
            })
            .collect()),
        "//@*" => Ok(document
            .descendants()
            .filter(Node::is_element)
            .flat_map(|node| {
                node.attributes()
                    .map(|attribute| XmlValue {
                        value: attribute.value().to_owned(),
                        attribute: Some(attribute.name().to_owned()),
                    })
                    .collect::<Vec<_>>()
            })
            .collect()),
        _ => Err(XmlError(format!("unsupported XML selector: {selector}"))),
    }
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
            ["apple", "banana"]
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
    fn rejects_malformed_dtd_and_unknown_selector() {
        assert!(select("<root>", "/*").is_err());
        assert!(select("<!DOCTYPE root><root/>", "/*").is_err());
        assert!(select("<root/>", "//fruit").is_err());
    }
}
