#[path = "body_contracts/request/body_fields_later_phases.rs"]
mod body_fields_later_phases;
#[path = "body_contracts/request/body_length_t1323.rs"]
mod body_length_t1323;
#[path = "body_contracts/request/deferred_request_body.rs"]
mod deferred_request_body;
#[path = "body_contracts/request/request_body_chunks.rs"]
mod request_body_chunks;
#[path = "body_contracts/request/request_body_length_macro.rs"]
mod request_body_length_macro;
#[path = "body_contracts/request/request_body_phase_snapshot.rs"]
mod request_body_phase_snapshot;

// Related request-body and host-input regressions share this harness while remaining
// individually selectable through their module-qualified test names.
#[path = "request_body_contracts/full_request.rs"]
mod full_request;
#[path = "request_body_contracts/host_metadata.rs"]
mod host_metadata;
#[path = "request_body_contracts/multipart_filenames.rs"]
mod multipart_filenames;
#[path = "request_body_contracts/multipart_names.rs"]
mod multipart_names;
#[path = "request_body_contracts/paired_json_fruit.rs"]
mod paired_json_fruit;
#[path = "request_body_contracts/xml_empty_early_phase.rs"]
mod xml_empty_early_phase;
#[path = "request_body_contracts/xml_origin_trial.rs"]
mod xml_origin_trial;

#[path = "request_body_contracts/multipart_file_metadata.rs"]
mod multipart_file_metadata;

#[path = "request_body_contracts/ordinary_text_projection.rs"]
mod ordinary_text_projection;

#[path = "request_body_contracts/full_request_order.rs"]
mod full_request_order;

#[path = "request_body_contracts/multipart_file_sizes.rs"]
mod multipart_file_sizes;

#[path = "body_contracts/body_projection.rs"]
mod body_projection;
#[path = "request_body_contracts/form_error_state.rs"]
mod form_error_state;

#[path = "request_body_contracts/native_composition.rs"]
mod native_composition;
#[path = "request_body_contracts/omitted_limit_action.rs"]
mod omitted_limit_action;
#[path = "request_body_contracts/reject_submission.rs"]
mod reject_submission;

#[path = "request_body_contracts/host_attachment.rs"]
mod host_attachment;
#[path = "request_body_contracts/urlencoded_error.rs"]
mod urlencoded_error;

#[path = "request_body_contracts/append_lifecycle.rs"]
mod append_lifecycle;

#[path = "request_body_contracts/attached_submission.rs"]
mod attached_submission;

#[path = "request_body_contracts/access_control.rs"]
mod access_control;
#[path = "request_body_contracts/multipart_no_files_limit.rs"]
mod multipart_no_files_limit;
#[path = "request_body_contracts/uploaded_files.rs"]
mod uploaded_files;
