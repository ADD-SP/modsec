//! XML request-body parsing and XPath selection through the system libxml2.
//!
//! The adapter owns each parsed document and never enables network entity
//! loading. XPath namespaces belong to an individual evaluation context.

use std::{
    ffi::{CStr, CString, c_char, c_int, c_void},
    marker::PhantomData,
    ptr::NonNull,
};

use crate::error::{EngineError, ErrorKind, Result};

#[repr(C)]
struct XmlDoc {
    _private: [u8; 0],
}
#[repr(C)]
struct XmlXPathContext {
    _private: [u8; 0],
}
#[repr(C)]
struct XmlXPathObject {
    _private: [u8; 0],
}
#[repr(C)]
struct XmlXPathObjectLayout {
    kind: c_int,
    nodes: *mut XmlNodeSet,
    boolval: c_int,
    number: f64,
    string: *mut u8,
    user: *mut c_void,
    index: c_int,
    user2: *mut c_void,
    index2: c_int,
}
#[repr(C)]
struct XmlNodeSet {
    count: c_int,
    capacity: c_int,
    items: *mut *mut XmlNode,
}
#[repr(C)]
struct XmlNode {
    _private: [u8; 0],
}

#[link(name = "xml2")]
unsafe extern "C" {
    fn xmlReadMemory(
        buffer: *const c_char,
        size: c_int,
        url: *const c_char,
        encoding: *const c_char,
        options: c_int,
    ) -> *mut XmlDoc;
    fn xmlFreeDoc(doc: *mut XmlDoc);
    fn xmlXPathNewContext(doc: *mut XmlDoc) -> *mut XmlXPathContext;
    fn xmlXPathFreeContext(ctx: *mut XmlXPathContext);
    fn xmlXPathRegisterNs(ctx: *mut XmlXPathContext, prefix: *const u8, uri: *const u8) -> c_int;
    fn xmlXPathEvalExpression(expr: *const u8, ctx: *mut XmlXPathContext) -> *mut XmlXPathObject;
    fn modsec_xpath_silence(context: *mut XmlXPathContext);
    fn xmlXPathFreeObject(obj: *mut XmlXPathObject);
    fn xmlNodeGetContent(node: *const XmlNode) -> *mut u8;
    static mut xmlFree: Option<unsafe extern "C" fn(mem: *mut c_void)>;
}

const XML_PARSE_NOERROR: c_int = 1 << 5;
const XML_PARSE_NOWARNING: c_int = 1 << 6;
const XML_PARSE_NONET: c_int = 1 << 11;
const XML_PARSE_COMPACT: c_int = 1 << 16;

/// Prefix/URI pair registered for one XPath evaluation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Namespace {
    pub prefix: String,
    pub uri: String,
}

/// An owned parsed XML body, confined to the thread where it was created.
///
/// Independent bodies may be parsed, queried, and dropped concurrently on
/// separate threads. A body itself must not be transferred between threads:
/// libxml2 does not provide a documented guarantee that parsed documents can
/// be migrated safely between threads.
///
/// ```compile_fail
/// use modsec::xml_body::XmlBody;
/// let body = XmlBody::parse(b"<root/>").unwrap();
/// std::thread::spawn(move || drop(body));
/// ```
pub struct XmlBody {
    doc: NonNull<XmlDoc>,
    _not_sync: PhantomData<std::cell::Cell<()>>,
}

impl XmlBody {
    /// Parse arbitrary XML body bytes without network or filesystem entity access.
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let size = c_int::try_from(bytes.len()).map_err(|_| {
            EngineError::new(ErrorKind::Limit, "XML body exceeds libxml2 input limit")
        })?;
        let input = if bytes.is_empty() { &[0][..] } else { bytes };
        // SAFETY: `input` is readable for `size` bytes (including the empty
        // case); libxml2 copies/parses synchronously and does not retain it.
        let doc = unsafe {
            xmlReadMemory(
                input.as_ptr().cast(),
                size,
                std::ptr::null(),
                std::ptr::null(),
                XML_PARSE_NONET | XML_PARSE_NOERROR | XML_PARSE_NOWARNING | XML_PARSE_COMPACT,
            )
        };
        let doc = NonNull::new(doc)
            .ok_or_else(|| EngineError::new(ErrorKind::Processor, "malformed XML body"))?;
        Ok(Self {
            doc,
            _not_sync: PhantomData,
        })
    }

    /// Evaluate an XPath expression and return node content in document order.
    pub fn select(&self, expression: &str, namespaces: &[Namespace]) -> Result<Vec<String>> {
        let expr = cstring(expression, "XPath expression")?;
        // SAFETY: The document remains alive for this context's entire lifetime.
        let ctx =
            NonNull::new(unsafe { xmlXPathNewContext(self.doc.as_ptr()) }).ok_or_else(|| {
                EngineError::new(ErrorKind::Resource, "unable to create XPath context")
            })?;
        let context = XPathContext(ctx);
        for ns in namespaces {
            let prefix = cstring(&ns.prefix, "namespace prefix")?;
            let uri = cstring(&ns.uri, "namespace URI")?;
            // SAFETY: Context and C strings remain valid through this call.
            if unsafe {
                xmlXPathRegisterNs(
                    context.0.as_ptr(),
                    prefix.as_ptr().cast(),
                    uri.as_ptr().cast(),
                )
            } != 0
            {
                return Err(EngineError::new(
                    ErrorKind::Processor,
                    "unable to register XPath namespace",
                ));
            }
        }
        // SAFETY: The shim uses the public libxml2 xpath.h context API and changes
        // only this context's callback; it has no process-global state.
        unsafe { modsec_xpath_silence(context.0.as_ptr()) };
        // SAFETY: Expression and context are valid; result is owned by caller.
        let obj = NonNull::new(unsafe {
            xmlXPathEvalExpression(expr.as_ptr().cast(), context.0.as_ptr())
        })
        .ok_or_else(|| EngineError::new(ErrorKind::Processor, "invalid XPath expression"))?;
        let result = XPathObject(obj);
        // libxml2's installed public xpath.h defines this ABI structure; it is
        // not an internal/private layout. Keep the opaque pointer and read only
        // fields specified in that public header.
        // SAFETY: `result` points to a live xmlXPathObject allocated by libxml2.
        let layout = unsafe { &*result.0.as_ptr().cast::<XmlXPathObjectLayout>() };
        if layout.kind != 1 || layout.nodes.is_null() {
            return Ok(Vec::new());
        }
        // SAFETY: Public xmlNodeSet fields are valid while the owning XPath
        // object remains alive; count is supplied by libxml2.
        let set = unsafe { &*layout.nodes };
        if set.count < 0 || (set.count > 0 && set.items.is_null()) {
            return Err(EngineError::new(
                ErrorKind::Processor,
                "invalid XPath node-set",
            ));
        }
        let length = set.count;
        let mut values = Vec::with_capacity(length as usize);
        for index in 0..length {
            // SAFETY: Index is bounded by the node count supplied by libxml2.
            let node = unsafe { *set.items.add(index as usize) };
            if node.is_null() {
                continue;
            }
            // SAFETY: Node belongs to the live document, and returned content
            // is separately allocated and released with xmlFree below.
            let content = unsafe { xmlNodeGetContent(node) };
            if content.is_null() {
                continue;
            }
            // SAFETY: xmlNodeGetContent returns a NUL-terminated UTF-8 buffer.
            let value = unsafe { CStr::from_ptr(content.cast()) }
                .to_string_lossy()
                .into_owned();
            // SAFETY: Buffer was allocated by libxml2's xmlNodeGetContent.
            // SAFETY: libxml2 exports its configured allocator as a function
            // pointer; it is initialized by the library before parsing.
            unsafe {
                if let Some(free) = xmlFree {
                    free(content.cast())
                }
            }
            values.push(value);
        }
        Ok(values)
    }
}

impl Drop for XmlBody {
    fn drop(&mut self) {
        // SAFETY: This instance uniquely owns its parsed document.
        unsafe { xmlFreeDoc(self.doc.as_ptr()) }
    }
}

struct XPathContext(NonNull<XmlXPathContext>);
impl Drop for XPathContext {
    fn drop(&mut self) {
        // SAFETY: This wrapper uniquely owns its context.
        unsafe { xmlXPathFreeContext(self.0.as_ptr()) }
    }
}
struct XPathObject(NonNull<XmlXPathObject>);
impl Drop for XPathObject {
    fn drop(&mut self) {
        // SAFETY: This wrapper uniquely owns its XPath result.
        unsafe { xmlXPathFreeObject(self.0.as_ptr()) }
    }
}

fn cstring(value: &str, label: &str) -> Result<CString> {
    CString::new(value)
        .map_err(|_| EngineError::new(ErrorKind::Processor, format!("{label} contains NUL")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xpath_text_and_namespace_values_preserve_order() {
        let body = XmlBody::parse(br#"<r xmlns="urn:x"><v>A&amp;B</v><v>C</v></r>"#).unwrap();
        let ns = [Namespace {
            prefix: "x".into(),
            uri: "urn:x".into(),
        }];
        assert_eq!(body.select("//x:v", &ns).unwrap(), ["A&B", "C"]);
        assert!(body.select("//missing", &[]).unwrap().is_empty());
    }

    #[test]
    fn errors_and_repeated_calls_release_all_temporary_resources() {
        assert!(matches!(XmlBody::parse(b"<r>"), Err(error) if error.kind == ErrorKind::Processor));
        let body = XmlBody::parse(b"<root><item>ok</item></root>").unwrap();
        assert!(body.select("//*[", &[]).is_err());
        assert!(body.select("//item", &[]).is_ok());
        assert!(
            body.select(
                "//item",
                &[Namespace {
                    prefix: "".into(),
                    uri: "urn:x".into()
                }]
            )
            .is_err()
        );
    }

    #[test]
    fn independent_documents_can_be_used_concurrently() {
        let workers: Vec<_> = (0..4)
            .map(|index| {
                std::thread::spawn(move || {
                    let xml = format!("<root><v>{index}</v></root>");
                    let doc = XmlBody::parse(xml.as_bytes()).unwrap();
                    doc.select("//v", &[]).unwrap()
                })
            })
            .collect();
        for (index, worker) in workers.into_iter().enumerate() {
            assert_eq!(worker.join().unwrap(), [index.to_string()]);
        }
    }
}
