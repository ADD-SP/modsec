//! Borrowed HTTP request fields, headers, and URL-encoded form arguments.
//!
//! 字节借用的 HTTP 请求字段、请求头和 URL 编码表单参数。

use std::{error::Error, fmt};

/// Engine-prepared, caller-held effective correlation bytes for one request.
///
/// This is an opt-in ordinary transaction label, not a secret or a security
/// token. Keep it alive while a [`Request`] borrows [`as_bytes`](Self::as_bytes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EffectiveUniqueId(Vec<u8>);

impl EffectiveUniqueId {
    /// Prepare a process-local correlation label. Values are monotonically
    /// allocated; this makes no claim of global uniqueness or unpredictability.
    pub fn prepare() -> Result<Self, EffectiveUniqueIdError> {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(1);
        let value = NEXT
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |current| {
                current.checked_add(1)
            })
            .map_err(|_| EffectiveUniqueIdError)?;
        Ok(Self(format!("modsec-tx-{value}").into_bytes()))
    }

    /// Borrow the byte representation for `Request::with_effective_unique_id`.
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }
}

/// Exhaustion of the process-local effective correlation counter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EffectiveUniqueIdError;

impl fmt::Display for EffectiveUniqueIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("effective transaction correlation space exhausted")
    }
}
impl Error for EffectiveUniqueIdError {}

/// Owned response bytes assembled from caller-supplied pieces before attachment.
///
/// This deliberately does not perform transaction processing or I/O. Call
/// [`Transaction::attach_response_body`](crate::Transaction::attach_response_body)
/// with [`as_slice`](Self::as_slice) once assembly is complete; the transaction
/// then borrows this buffer for its lifetime.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ResponseBodyBuilder(Vec<u8>);

impl ResponseBodyBuilder {
    /// Create an empty response-body buffer. An empty assembled body is present-empty.
    pub fn new() -> Self {
        Self::default()
    }

    /// Append one byte piece without interpreting or decoding it.
    pub fn push(&mut self, piece: &[u8]) {
        self.0.extend_from_slice(piece);
    }

    /// Borrow the assembled bytes for attachment to a transaction.
    pub fn as_slice(&self) -> &[u8] {
        &self.0
    }

    /// Return the assembled byte count.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Whether no bytes have been accumulated.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// A request's method, borrowed for its transaction's lifetime.
#[derive(Debug, Clone, Copy)]
pub struct Request<'a> {
    method: &'a [u8],
    uri: &'a [u8],
    protocol: Option<&'a [u8]>,
    request_line: Option<&'a [u8]>,
    headers: &'a [Header<'a>],
    arguments: &'a [Argument<'a>],
    legacy_arguments_supplied: bool,
    query_arguments: Option<&'a [Argument<'a>]>,
    query_origins: &'a [ArgumentOrigin],
    form_arguments: Option<&'a [Argument<'a>]>,
    json_arguments: Option<&'a [Argument<'a>]>,
    xml_arguments: Option<&'a [Argument<'a>]>,
    multipart_arguments: Option<&'a [OwnedArgument<'a>]>,
    multipart_part_headers: Option<&'a [Option<&'a [u8]>]>,
    multipart_boundary_quoted: Option<bool>,
    multipart_strict_error: Option<bool>,
    multipart_invalid_quoting: Option<bool>,
    multipart_unmatched_boundary: Option<u8>,
    multipart_lf_line: Option<bool>,
    multipart_crlf_lf_lines: Option<bool>,
    multipart_file_sizes: Option<&'a [(Vec<u8>, usize)]>,
    multipart_file_metadata: Option<&'a [UploadMetadata<'a>]>,
    multipart_filename_parameters: Option<&'a [crate::multipart::FilenameParameter<'a>]>,
    request_body: Option<&'a [u8]>,
    full_request_published: Option<bool>,
    response_headers: Option<&'a [Header<'a>]>,
    response_content_type: Option<&'a [u8]>,
    response_body: Option<&'a [u8]>,
    response_body_length_unavailable: bool,
    response_status: Option<u16>,
    response_protocol: Option<&'a [u8]>,
    remote_addr: Option<&'a [u8]>,
    remote_port: Option<&'a [u8]>,
    server_addr: Option<&'a [u8]>,
    server_port: Option<&'a [u8]>,
    unique_id: Option<&'a [u8]>,
    remote_user: Option<&'a [u8]>,
    effective_unique_id: Option<&'a [u8]>,
    upload_metadata: Option<&'a [UploadMetadata<'a>]>,
    environment: &'a [(&'a [u8], &'a [u8])],
}
impl<'a> Request<'a> {
    /// Construct a request from borrowed method and URI bytes.
    pub fn with_uri(method: &'a [u8], uri: &'a [u8]) -> Self {
        Self {
            method,
            uri,
            protocol: None,
            request_line: None,
            headers: &[],
            arguments: &[],
            legacy_arguments_supplied: false,
            query_arguments: None,
            query_origins: &[],
            form_arguments: None,
            json_arguments: None,
            xml_arguments: None,
            multipart_arguments: None,
            multipart_part_headers: None,
            multipart_boundary_quoted: None,
            multipart_strict_error: None,
            multipart_invalid_quoting: None,
            multipart_unmatched_boundary: None,
            multipart_lf_line: None,
            multipart_crlf_lf_lines: None,
            multipart_file_sizes: None,
            multipart_file_metadata: None,
            multipart_filename_parameters: None,
            request_body: None,
            full_request_published: None,
            response_headers: None,
            response_content_type: None,
            response_body: None,
            response_body_length_unavailable: false,
            response_status: None,
            response_protocol: None,
            remote_addr: None,
            remote_port: None,
            server_addr: None,
            server_port: None,
            unique_id: None,
            remote_user: None,
            effective_unique_id: None,
            upload_metadata: None,
            environment: &[],
        }
    }

    pub(crate) fn with_query_origins(mut self, origins: &'a [ArgumentOrigin]) -> Self {
        self.query_origins = origins;
        self
    }

    pub(crate) fn query_value_origin(&self, bytes: &[u8]) -> Option<ArgumentOrigin> {
        // Identity, not equality: repeated equal values must keep their own origin.
        self.query_arguments?
            .iter()
            .zip(self.query_origins)
            .find_map(|(arg, origin)| std::ptr::eq(arg.value, bytes).then_some(*origin))
    }

    /// Construct a request from a UTF-8 method with an empty URI.
    pub fn new(method: &'a str) -> Self {
        Self::with_uri(method.as_bytes(), b"")
    }

    /// Attach ordered borrowed headers. Repeated names and values are preserved.
    pub fn with_headers(mut self, headers: &'a [Header<'a>]) -> Self {
        self.headers = headers;
        self
    }

    /// Attach host-provided upload labels; no file data is read or retained.
    ///
    /// This is an explicit host integration input, not multipart parsing. Since
    /// it is attached to the request, rules can observe it from the first
    /// processing phase. This host-defined availability is not equivalent to
    /// ModSecurity's multipart processor phase timing. For multipart requests,
    /// these labels are ignored by rule evaluation: only processor-produced
    /// metadata is published, starting with request-body processing. This also
    /// applies when body inspection is disabled or multipart parsing fails.
    /// The original borrowed labels remain accessible through `upload_metadata`.
    pub fn with_upload_metadata(mut self, uploads: &'a [UploadMetadata<'a>]) -> Self {
        self.upload_metadata = Some(uploads);
        self
    }

    /// Host-supplied upload metadata, or `None` when not supplied.
    pub fn upload_metadata(&self) -> Option<&'a [UploadMetadata<'a>]> {
        self.upload_metadata
    }

    /// Attach request protocol/version bytes without text conversion.
    pub fn with_protocol(mut self, protocol: &'a [u8]) -> Self {
        self.protocol = Some(protocol);
        self
    }

    /// Attach the complete host-supplied request line without parsing or copying it.
    /// Otherwise `REQUEST_LINE` is composed only when protocol is supplied.
    pub fn with_request_line(mut self, request_line: &'a [u8]) -> Self {
        self.request_line = Some(request_line);
        self
    }

    /// Attach ordered parsed arguments, preserving duplicates and raw bytes.
    pub fn with_arguments(mut self, arguments: &'a [Argument<'a>]) -> Self {
        self.arguments = arguments;
        self.legacy_arguments_supplied = true;
        self.query_arguments = None;
        self.form_arguments = None;
        self
    }

    /// Attach query and form arguments separately; [`Request::argument_view`] preserves both sources and their order.
    /// `Some(&[])` distinguishes a supplied empty source from a missing source.
    pub fn with_argument_sources(
        mut self,
        query: Option<&'a [Argument<'a>]>,
        form: Option<&'a [Argument<'a>]>,
    ) -> Self {
        self.query_arguments = query;
        self.form_arguments = form;
        self.legacy_arguments_supplied = false;
        self.arguments = match (query, form) {
            // A single borrowed slice cannot represent two independent sources. Do not
            // silently expose only one source through the legacy flat accessor.
            (Some(_), Some(_)) => &[],
            (Some(query), None) => query,
            (None, Some(form)) => form,
            (None, None) => &[],
        };
        self
    }

    /// Arguments parsed from the URI query, or `None` if no query source was supplied.
    pub fn query_arguments(&self) -> Option<&'a [Argument<'a>]> {
        self.query_arguments
    }

    /// Arguments parsed from the form body, or `None` if no form source was supplied.
    pub fn form_arguments(&self) -> Option<&'a [Argument<'a>]> {
        self.form_arguments
    }

    /// Arguments parsed from a JSON object request body, when that processor supplied them.
    pub fn json_arguments(&self) -> Option<&'a [Argument<'a>]> {
        self.json_arguments
    }

    pub(crate) fn with_json_arguments(mut self, args: &'a [Argument<'a>]) -> Self {
        self.json_arguments = Some(args);
        self
    }

    pub(crate) fn with_xml_arguments(mut self, args: &'a [Argument<'a>]) -> Self {
        self.xml_arguments = Some(args);
        self
    }

    /// Return the source-aware view, with query arguments before form arguments.
    pub fn argument_view(&self) -> ArgumentView<'a> {
        match (self.query_arguments, self.form_arguments) {
            (Some(query), Some(form)) => ArgumentView::Combined { query, form },
            (Some(query), None) => ArgumentView::Query(query),
            (None, Some(form)) => ArgumentView::Form(form),
            (None, None) => ArgumentView::Query(self.arguments),
        }
    }

    /// Borrow every ordinary member exposed by the combined ARGS projection.
    /// Query/form retain their established order; generated body members follow them.
    pub(crate) fn combined_argument_slices(&self) -> Vec<&'a [Argument<'a>]> {
        let mut slices = match self.argument_view() {
            ArgumentView::Query(args) | ArgumentView::Form(args) => vec![args],
            ArgumentView::Combined { query, form } => vec![query, form],
        };
        if let Some(args) = self.json_arguments {
            slices.push(args);
        }
        if let Some(args) = self.xml_arguments {
            slices.push(args);
        }
        slices
    }

    /// Attach request-body bytes by borrow. `Some(&[])` denotes a present empty body.
    /// Ordinary multipart filename labels are borrowed during body processing
    /// and become available to FILES rules in that and later phases. They are
    /// metadata only: this API never opens filenames or saves body data.
    pub fn with_request_body(mut self, body: &'a [u8]) -> Self {
        self.request_body = Some(body);
        self
    }

    pub(crate) fn with_multipart_arguments(mut self, args: &'a [OwnedArgument<'a>]) -> Self {
        self.multipart_arguments = Some(args);
        self
    }

    pub(crate) fn with_multipart_part_headers(mut self, headers: &'a [Option<&'a [u8]>]) -> Self {
        self.multipart_part_headers = Some(headers);
        self
    }

    pub(crate) fn multipart_part_headers(&self) -> Option<&'a [Option<&'a [u8]>]> {
        self.multipart_part_headers
    }

    pub(crate) fn multipart_boundary_quoted(&self) -> Option<bool> {
        self.multipart_boundary_quoted
    }
    pub(crate) fn with_multipart_boundary_quoted(mut self, quoted: bool) -> Self {
        self.multipart_boundary_quoted = Some(quoted);
        self
    }
    pub(crate) fn multipart_strict_error(&self) -> Option<bool> {
        self.multipart_strict_error
    }
    pub(crate) fn with_multipart_strict_error(mut self, value: bool) -> Self {
        self.multipart_strict_error = Some(value);
        self
    }
    pub(crate) fn multipart_invalid_quoting(&self) -> Option<bool> {
        self.multipart_invalid_quoting
    }
    pub(crate) fn with_multipart_invalid_quoting(mut self, value: bool) -> Self {
        self.multipart_invalid_quoting = Some(value);
        self
    }
    pub(crate) fn multipart_unmatched_boundary(&self) -> Option<u8> {
        self.multipart_unmatched_boundary
    }
    pub(crate) fn with_multipart_unmatched_boundary(mut self, status: u8) -> Self {
        self.multipart_unmatched_boundary = Some(status);
        self
    }
    pub(crate) fn multipart_lf_line(&self) -> Option<bool> {
        self.multipart_lf_line
    }
    pub(crate) fn with_multipart_lf_line(mut self, value: bool) -> Self {
        self.multipart_lf_line = Some(value);
        self
    }
    pub(crate) fn multipart_crlf_lf_lines(&self) -> Option<bool> {
        self.multipart_crlf_lf_lines
    }
    pub(crate) fn with_multipart_crlf_lf_lines(mut self, value: bool) -> Self {
        self.multipart_crlf_lf_lines = Some(value);
        self
    }

    pub(crate) fn with_multipart_file_metadata(mut self, labels: &'a [UploadMetadata<'a>]) -> Self {
        self.multipart_file_metadata = Some(labels);
        self
    }

    pub(crate) fn multipart_file_metadata(&self) -> Option<&'a [UploadMetadata<'a>]> {
        self.multipart_file_metadata
    }

    pub(crate) fn with_multipart_filename_parameters(
        mut self,
        values: &'a [crate::multipart::FilenameParameter<'a>],
    ) -> Self {
        self.multipart_filename_parameters = Some(values);
        self
    }

    pub(crate) fn multipart_filename_parameters(
        &self,
    ) -> Option<&'a [crate::multipart::FilenameParameter<'a>]> {
        self.multipart_filename_parameters
    }

    pub(crate) fn with_multipart_file_sizes(mut self, sizes: &'a [(Vec<u8>, usize)]) -> Self {
        self.multipart_file_sizes = Some(sizes);
        self
    }

    pub(crate) fn multipart_file_sizes(&self) -> Option<&'a [(Vec<u8>, usize)]> {
        self.multipart_file_sizes
    }
    pub(crate) fn multipart_arguments(&self) -> Option<&'a [OwnedArgument<'a>]> {
        self.multipart_arguments
    }

    /// Attach response headers in caller order, preserving duplicate fields.
    pub fn with_response_headers(mut self, headers: &'a [Header<'a>]) -> Self {
        self.response_headers = Some(headers);
        self.response_content_type = headers
            .iter()
            .rfind(|header| header.name.eq_ignore_ascii_case(b"Content-Type"))
            .map(|header| {
                header
                    .value
                    .split(|byte| *byte == b';')
                    .next()
                    .unwrap_or_default()
            });
        self
    }

    /// Attach an HTTP response status code, distinct from its headers and body.
    pub fn with_response_status(mut self, status: u16) -> Self {
        self.response_status = Some(status);
        self
    }

    /// Attach response protocol/version bytes without text conversion.
    pub fn with_response_protocol(mut self, protocol: &'a [u8]) -> Self {
        self.response_protocol = Some(protocol);
        self
    }

    /// Attach response-body bytes by borrow. No text decoding or copy is performed.
    pub fn with_response_body(mut self, body: &'a [u8]) -> Self {
        self.response_body = Some(body);
        self.response_body_length_unavailable = false;
        self
    }

    /// Give phase four the native empty-body view without changing the
    /// ordinary scalar length projection (which is zero for this view).
    pub(crate) fn with_phase4_empty_response_body(mut self) -> Self {
        self.response_body = Some(&[]);
        self.response_body_length_unavailable = false;
        self
    }

    /// Give a late-phase evaluator an empty rule-facing body while keeping its
    /// scalar content-length projection unavailable.
    pub(crate) fn with_unavailable_response_body(mut self) -> Self {
        self.response_body = Some(&[]);
        self.response_body_length_unavailable = true;
        self
    }

    /// Attach the host-supplied client address as borrowed bytes.
    pub fn with_remote_addr(mut self, value: &'a [u8]) -> Self {
        self.remote_addr = Some(value);
        self
    }
    /// Attach an explicit, transaction-local environment snapshot. No process environment is read.
    pub fn with_environment(mut self, values: &'a [(&'a [u8], &'a [u8])]) -> Self {
        self.environment = values;
        self
    }

    /// Host-supplied environment entries; empty when omitted.
    pub fn environment(&self) -> &'a [(&'a [u8], &'a [u8])] {
        self.environment
    }

    /// Attach the host-supplied client port as borrowed bytes.
    pub fn with_remote_port(mut self, value: &'a [u8]) -> Self {
        self.remote_port = Some(value);
        self
    }
    /// Attach the host-supplied server address as borrowed bytes.
    pub fn with_server_addr(mut self, value: &'a [u8]) -> Self {
        self.server_addr = Some(value);
        self
    }
    /// Attach the host-supplied server port as borrowed bytes.
    pub fn with_server_port(mut self, value: &'a [u8]) -> Self {
        self.server_port = Some(value);
        self
    }
    /// Attach the host-supplied per-transaction identity as borrowed bytes.
    pub fn with_unique_id(mut self, value: &'a [u8]) -> Self {
        self.unique_id = Some(value);
        self
    }

    /// Attach an inert, host-supplied `REMOTE_USER` label for this transaction.
    /// The engine does not inspect credentials or derive this value from headers.
    pub fn with_remote_user(mut self, value: &'a [u8]) -> Self {
        self.remote_user = Some(value);
        self
    }

    /// Host-supplied `REMOTE_USER`, or `None` when omitted.
    pub fn remote_user(&self) -> Option<&'a [u8]> {
        self.remote_user
    }

    /// Opt in to a host-selected effective `UNIQUE_ID` while retaining the
    /// separately supplied ID (if any) through [`Request::unique_id`].
    /// This is borrowed, byte-preserving, and never generated by the engine.
    /// Callers should use only transaction-local opaque labels.
    pub fn with_effective_unique_id(mut self, value: &'a [u8]) -> Self {
        self.effective_unique_id = Some(value);
        self
    }

    pub(crate) fn effective_unique_id(&self) -> Option<&'a [u8]> {
        self.effective_unique_id.or(self.unique_id)
    }

    /// Client address supplied by the host, or `None` when omitted.
    pub fn remote_addr(&self) -> Option<&'a [u8]> {
        self.remote_addr
    }
    /// Client port supplied by the host, or `None` when omitted.
    pub fn remote_port(&self) -> Option<&'a [u8]> {
        self.remote_port
    }
    /// Server address supplied by the host, or `None` when omitted.
    pub fn server_addr(&self) -> Option<&'a [u8]> {
        self.server_addr
    }
    /// Server port supplied by the host, or `None` when omitted.
    pub fn server_port(&self) -> Option<&'a [u8]> {
        self.server_port
    }
    /// SERVER_NAME as derived by v3 from the Host request header.
    pub fn server_name(&self) -> Option<&'a [u8]> {
        self.headers
            .iter()
            .find(|header| header.name.eq_ignore_ascii_case(b"Host"))
            .map(|header| {
                header
                    .value
                    .split(|byte| *byte == b':')
                    .next()
                    .unwrap_or(header.value)
            })
    }
    /// Per-transaction identity supplied by the host, or `None` when omitted.
    pub fn unique_id(&self) -> Option<&'a [u8]> {
        self.unique_id
    }

    /// The request method supplied at construction.
    pub fn method(&self) -> &'a [u8] {
        self.method
    }

    /// The original request-target bytes, if supplied.
    pub fn uri(&self) -> &'a [u8] {
        self.uri
    }

    /// Request protocol/version bytes, or None when omitted.
    pub fn protocol(&self) -> Option<&'a [u8]> {
        self.protocol
    }

    /// The complete request line supplied by the host, if any.
    pub fn request_line(&self) -> Option<&'a [u8]> {
        self.request_line
    }

    /// Headers in caller-provided order, including duplicates.
    pub fn headers(&self) -> &'a [Header<'a>] {
        self.headers
    }

    /// Legacy flat arguments supplied with [`Request::with_arguments`].
    /// When query/form sources were supplied separately, returns an empty slice;
    /// use [`Request::argument_view`] to access every source without copying.
    pub fn arguments(&self) -> &'a [Argument<'a>] {
        self.arguments
    }

    pub(crate) fn has_legacy_arguments(&self) -> bool {
        self.legacy_arguments_supplied
    }

    /// Request body bytes, or `None` when not supplied.
    pub fn request_body(&self) -> Option<&'a [u8]> {
        self.request_body
    }

    // Transaction phase views override aggregate publication independently of
    // host body attachment. Standalone RequestVariables retains its host view.
    pub(crate) fn with_full_request_publication(mut self, published: bool) -> Self {
        self.full_request_published = Some(published);
        self
    }

    pub(crate) fn full_request_body(&self) -> Option<&'a [u8]> {
        self.full_request_published
            .unwrap_or(self.request_body.is_some())
            .then(|| self.request_body.unwrap_or_default())
    }

    /// Response headers, or `None` when not supplied; order and duplicates are intact.
    pub fn response_headers(&self) -> Option<&'a [Header<'a>]> {
        self.response_headers
    }

    /// Return the effective response media-type token used by scalar
    /// `RESPONSE_CONTENT_TYPE` resolution. Duplicate header collection
    /// members remain available through `response_headers`; the scalar uses
    /// the last matching field, as does the v3.0.17 public transaction API.
    pub(crate) fn response_content_type(&self) -> Option<&'a [u8]> {
        self.response_content_type
    }

    pub(crate) fn response_body_for_content_length(&self) -> Option<&'a [u8]> {
        if self.response_body_length_unavailable {
            None
        } else {
            self.response_body
        }
    }

    /// Response body bytes, or `None` when not supplied.
    pub fn response_body(&self) -> Option<&'a [u8]> {
        self.response_body
    }

    /// Response status code, or None when not supplied.
    pub fn response_status(&self) -> Option<u16> {
        self.response_status
    }

    /// Hide the host's staged response status from request-phase rule evaluation.
    pub(crate) fn without_response_status(mut self) -> Self {
        self.response_status = None;
        self
    }

    /// Hide response metadata except for host-attached headers, which native
    /// phase 1/2 collection lookup can observe once the host has attached them.
    pub(crate) fn without_response_status_protocol_and_body(mut self) -> Self {
        self.response_status = None;
        self.response_protocol = None;
        self.response_body = None;
        self.response_body_length_unavailable = false;
        self
    }

    /// Hide host-staged response bytes until the response-body phase.
    pub(crate) fn without_response_body(mut self) -> Self {
        self.response_body = None;
        self.response_body_length_unavailable = false;
        self
    }

    /// Response protocol/version bytes, or None when omitted.
    pub fn response_protocol(&self) -> Option<&'a [u8]> {
        self.response_protocol
    }

    /// URI path bytes before the first `?`, or the full URI if absent.
    pub fn uri_path(&self) -> Option<&'a [u8]> {
        let uri = self.uri_semantic();
        Some(uri.split(|byte| *byte == b'?').next().unwrap_or(uri))
    }

    /// Ordinary request-target semantic projection; caller bytes remain in `uri`.
    pub(crate) fn uri_semantic(&self) -> &'a [u8] {
        self.uri
            .split(|byte| *byte == b'#')
            .next()
            .unwrap_or(self.uri)
    }

    /// URI query bytes after the first `?`, without the delimiter.
    pub fn uri_query(&self) -> Option<&'a [u8]> {
        let uri = self.uri_semantic();
        uri.iter()
            .position(|byte| *byte == b'?')
            .map(|i| &uri[i + 1..])
    }
}

/// One borrowed request header. Names and values are byte-preserving.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header<'a> {
    pub name: &'a [u8],
    pub value: &'a [u8],
}

/// One borrowed parsed request argument (query or body source supplied by caller).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Argument<'a> {
    pub name: &'a [u8],
    pub value: &'a [u8],
}

/// In-memory upload labels supplied by the host; contains no path or file bytes.
/// These labels are host-only metadata and do not establish native multipart
/// processor timing or compatibility.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UploadMetadata<'a> {
    /// Form field name.
    pub field_name: &'a [u8],
    /// Client-provided filename.
    pub file_name: &'a [u8],
}

/// Selects which sources contribute to a request argument view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArgumentView<'a> {
    /// Arguments parsed from the URI query string.
    Query(&'a [Argument<'a>]),
    /// Arguments parsed from an URL-encoded request body.
    Form(&'a [Argument<'a>]),
    /// Query arguments followed by form arguments.
    Combined {
        query: &'a [Argument<'a>],
        form: &'a [Argument<'a>],
    },
}

/// Parsing limits for an `application/x-www-form-urlencoded` byte sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FormLimits {
    /// Maximum input bytes accepted.
    pub max_bytes: usize,
    /// Maximum number of fields accepted.
    pub max_fields: usize,
}

/// Errors from parsing a URL-encoded form body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormError {
    /// The input exceeded `FormLimits::max_bytes`.
    BodyTooLarge,
    /// The input contained more fields than `FormLimits::max_fields`.
    TooManyFields,
}
impl fmt::Display for FormError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BodyTooLarge => f.write_str("form body exceeds byte limit"),
            Self::TooManyFields => f.write_str("form body exceeds field limit"),
        }
    }
}
impl Error for FormError {}

/// Parse form fields without UTF-8 conversion. Unchanged components borrow the input;
/// components requiring percent or plus decoding are stored in the returned owned buffers.
pub fn parse_form(body: &[u8], limits: FormLimits) -> Result<Vec<OwnedArgument<'_>>, FormError> {
    parse_form_with_separator(body, limits, b'&')
}

/// Parse the query component of an origin-form request target as URL-encoded bytes.
/// A target without `?` has no query source; a trailing `?` is a present empty source.
pub fn parse_query(
    uri: &[u8],
    limits: FormLimits,
) -> Result<Option<Vec<OwnedArgument<'_>>>, FormError> {
    parse_query_with_separator(uri, limits, b'&')
}

/// Parse a URI query using the configured argument separator byte.
pub fn parse_query_with_separator(
    uri: &[u8],
    limits: FormLimits,
    separator: u8,
) -> Result<Option<Vec<OwnedArgument<'_>>>, FormError> {
    let Some(question) = uri.iter().position(|byte| *byte == b'?') else {
        return Ok(None);
    };
    let query = &uri[question + 1..];
    // Fragments are not part of an HTTP request target, but treating a supplied
    // fragment marker as the end of the query avoids exposing it as a parameter.
    let query = &query[..query
        .iter()
        .position(|byte| *byte == b'#')
        .unwrap_or(query.len())];
    parse_form_with_separator(query, limits, separator).map(Some)
}

pub(crate) fn parse_form_with_separator(
    body: &[u8],
    limits: FormLimits,
    separator: u8,
) -> Result<Vec<OwnedArgument<'_>>, FormError> {
    parse_form_with_origins(body, limits, separator, None).map(|(arguments, _)| arguments)
}

/// Native variable origin, captured while splitting the original input.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ArgumentOrigin {
    pub offset: usize,
    pub length: usize,
}

pub(crate) fn parse_query_with_origins(
    uri: &[u8],
    limits: FormLimits,
    separator: u8,
    method_length: usize,
) -> Result<(Option<Vec<OwnedArgument<'_>>>, Vec<ArgumentOrigin>), FormError> {
    let Some(question) = uri.iter().position(|byte| *byte == b'?') else {
        return Ok((None, Vec::new()));
    };
    let query = &uri[question + 1..];
    let query = &query[..query
        .iter()
        .position(|byte| *byte == b'#')
        .unwrap_or(query.len())];
    let (arguments, origins) = parse_form_with_origins(
        query,
        limits,
        separator,
        Some(method_length + 1 + question + 1),
    )?;
    Ok((Some(arguments), origins))
}

pub(crate) fn query_urlencoded_error(uri: &[u8], separator: u8) -> bool {
    // processURI removes the fragment before finding the raw query.
    let uri = uri.split(|byte| *byte == b'#').next().unwrap_or_default();
    uri.iter()
        .position(|byte| *byte == b'?')
        .is_some_and(|index| urlencoded_error(&uri[index + 1..], separator))
}

// Native extractArguments resets its invalid-encoding counter for each
// component, then inspects it after decoding the value. Malformed names alone
// therefore do not set URLENCODED_ERROR. Inspect raw bytes without allocating
// or changing the existing non-strict decoder's output.
pub(crate) fn urlencoded_error(input: &[u8], separator: u8) -> bool {
    input.split(|byte| *byte == separator).any(|field| {
        let Some(equal) = field.iter().position(|byte| *byte == b'=') else {
            return false;
        };
        let value = &field[equal + 1..];
        let mut index = 0;
        while index < value.len() {
            if value[index] == b'%' {
                if value
                    .get(index + 1)
                    .is_none_or(|byte| !byte.is_ascii_hexdigit())
                    || value
                        .get(index + 2)
                        .is_none_or(|byte| !byte.is_ascii_hexdigit())
                {
                    return true;
                }
                index += 3;
            } else {
                index += 1;
            }
        }
        false
    })
}

fn parse_form_with_origins(
    body: &[u8],
    limits: FormLimits,
    separator: u8,
    base: Option<usize>,
) -> Result<(Vec<OwnedArgument<'_>>, Vec<ArgumentOrigin>), FormError> {
    if body.len() > limits.max_bytes {
        return Err(FormError::BodyTooLarge);
    }
    let mut fields = Vec::new();
    let mut origins = Vec::new();
    let mut offset = base.unwrap_or(0);
    if body.is_empty() {
        return Ok((fields, origins));
    }
    for field in body.split(|b| *b == separator) {
        if fields.len() == limits.max_fields {
            return Err(FormError::TooManyFields);
        }
        let (name, value) = match field.iter().position(|b| *b == b'=') {
            Some(i) => (&field[..i], &field[i + 1..]),
            None => (field, &field[0..0]),
        };
        let name = decode_component(name);
        let value = decode_component(value);
        // v3.0.17 addArgument uses the decoded key length, not raw key length.
        if base.is_some() {
            origins.push(ArgumentOrigin {
                offset: offset + name.as_bytes().len() + 1,
                length: value.as_bytes().len(),
            });
        }
        offset += field.len() + 1;
        fields.push(OwnedArgument { name, value });
    }
    Ok((fields, origins))
}

/// An argument component that borrows unchanged bytes and owns decoded bytes when needed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArgumentBytes<'a> {
    /// The bytes were unchanged, so they remain borrowed from the input.
    Borrowed(&'a [u8]),
    /// Decoding changed the bytes, so this component owns its decoded value.
    Decoded(Vec<u8>),
}
impl ArgumentBytes<'_> {
    /// Bytes represented by this component.
    pub fn as_bytes(&self) -> &[u8] {
        match self {
            Self::Borrowed(b) => b,
            Self::Decoded(b) => b,
        }
    }
}
/// One form argument with byte-preserving name and value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnedArgument<'a> {
    /// Argument name.
    pub name: ArgumentBytes<'a>,
    /// Argument value (empty when `=` is absent).
    pub value: ArgumentBytes<'a>,
}

fn decode_component(input: &[u8]) -> ArgumentBytes<'_> {
    if !input.iter().any(|b| *b == b'%' || *b == b'+') {
        return ArgumentBytes::Borrowed(input);
    }
    let mut out = Vec::with_capacity(input.len());
    let mut i = 0;
    while i < input.len() {
        match input[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < input.len() => match (hex(input[i + 1]), hex(input[i + 2])) {
                (Some(a), Some(b)) => {
                    out.push(a * 16 + b);
                    i += 3;
                }
                _ => {
                    out.push(b'%');
                    i += 1;
                }
            },
            b'%' => {
                out.push(b'%');
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    ArgumentBytes::Decoded(out)
}
fn hex(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}
