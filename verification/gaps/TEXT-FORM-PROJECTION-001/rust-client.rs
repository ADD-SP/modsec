const RULES: &str = r###"SecRuleEngine On
SecRequestBodyAccess On
SecRule &ARGS_POST "@ge 0" "id:254301,phase:1,pass,log,msg:'p1 ARGS_POST count=%{MATCHED_VAR} first=%{ARGS_POST}'"
SecRule &ARGS "@ge 0" "id:254302,phase:1,pass,log,msg:'p1 ARGS count=%{MATCHED_VAR} first=%{ARGS}'"
SecRule &ARGS_POST_NAMES "@ge 0" "id:254303,phase:1,pass,log,msg:'p1 ARGS_POST_NAMES count=%{MATCHED_VAR} first=%{ARGS_POST_NAMES}'"
SecRule &ARGS_NAMES "@ge 0" "id:254304,phase:1,pass,log,msg:'p1 ARGS_NAMES count=%{MATCHED_VAR} first=%{ARGS_NAMES}'"
SecRule &MULTIPART_NAME "@ge 0" "id:254305,phase:1,pass,log,msg:'p1 MULTIPART_NAME count=%{MATCHED_VAR} first=%{MULTIPART_NAME}'"
SecRule &ARGS_POST:mint "@ge 0" "id:254306,phase:1,pass,log,msg:'p1 ARGS_POST:mint count=%{MATCHED_VAR} first=%{ARGS_POST:mint}'"
SecRule &ARGS_POST_NAMES:mint "@ge 0" "id:254307,phase:1,pass,log,msg:'p1 ARGS_POST_NAMES:mint count=%{MATCHED_VAR} first=%{ARGS_POST_NAMES:mint}'"
SecRule &MULTIPART_NAME:mint "@ge 0" "id:254308,phase:1,pass,log,msg:'p1 MULTIPART_NAME:mint count=%{MATCHED_VAR} first=%{MULTIPART_NAME:mint}'"
SecRule ARGS_POST:mint "@streq green" "id:254309,phase:1,pass,log,msg:'p1 ARGS_POST:mint matches [green]'"
SecRule ARGS_POST:mint "@streq fresh" "id:254310,phase:1,pass,log,msg:'p1 ARGS_POST:mint matches [fresh]'"
SecRule ARGS_POST:rose "@streq pink" "id:254311,phase:1,pass,log,msg:'p1 ARGS_POST:rose matches [pink]'"
SecRule ARGS_POST_NAMES:mint "@streq mint" "id:254312,phase:1,pass,log,msg:'p1 ARGS_POST_NAMES:mint matches [mint]'"
SecRule MULTIPART_NAME:mint "@streq mint" "id:254313,phase:1,pass,log,msg:'p1 MULTIPART_NAME:mint matches [mint]'"
SecRule &ARGS_POST "@ge 0" "id:254314,phase:2,pass,log,msg:'p2 ARGS_POST count=%{MATCHED_VAR} first=%{ARGS_POST}'"
SecRule &ARGS "@ge 0" "id:254315,phase:2,pass,log,msg:'p2 ARGS count=%{MATCHED_VAR} first=%{ARGS}'"
SecRule &ARGS_POST_NAMES "@ge 0" "id:254316,phase:2,pass,log,msg:'p2 ARGS_POST_NAMES count=%{MATCHED_VAR} first=%{ARGS_POST_NAMES}'"
SecRule &ARGS_NAMES "@ge 0" "id:254317,phase:2,pass,log,msg:'p2 ARGS_NAMES count=%{MATCHED_VAR} first=%{ARGS_NAMES}'"
SecRule &MULTIPART_NAME "@ge 0" "id:254318,phase:2,pass,log,msg:'p2 MULTIPART_NAME count=%{MATCHED_VAR} first=%{MULTIPART_NAME}'"
SecRule &ARGS_POST:mint "@ge 0" "id:254319,phase:2,pass,log,msg:'p2 ARGS_POST:mint count=%{MATCHED_VAR} first=%{ARGS_POST:mint}'"
SecRule &ARGS_POST_NAMES:mint "@ge 0" "id:254320,phase:2,pass,log,msg:'p2 ARGS_POST_NAMES:mint count=%{MATCHED_VAR} first=%{ARGS_POST_NAMES:mint}'"
SecRule &MULTIPART_NAME:mint "@ge 0" "id:254321,phase:2,pass,log,msg:'p2 MULTIPART_NAME:mint count=%{MATCHED_VAR} first=%{MULTIPART_NAME:mint}'"
SecRule ARGS_POST:mint "@streq green" "id:254322,phase:2,pass,log,msg:'p2 ARGS_POST:mint matches [green]'"
SecRule ARGS_POST:mint "@streq fresh" "id:254323,phase:2,pass,log,msg:'p2 ARGS_POST:mint matches [fresh]'"
SecRule ARGS_POST:rose "@streq pink" "id:254324,phase:2,pass,log,msg:'p2 ARGS_POST:rose matches [pink]'"
SecRule ARGS_POST_NAMES:mint "@streq mint" "id:254325,phase:2,pass,log,msg:'p2 ARGS_POST_NAMES:mint matches [mint]'"
SecRule MULTIPART_NAME:mint "@streq mint" "id:254326,phase:2,pass,log,msg:'p2 MULTIPART_NAME:mint matches [mint]'"
SecRule &ARGS_POST "@ge 0" "id:254327,phase:3,pass,log,msg:'p3 ARGS_POST count=%{MATCHED_VAR} first=%{ARGS_POST}'"
SecRule &ARGS "@ge 0" "id:254328,phase:3,pass,log,msg:'p3 ARGS count=%{MATCHED_VAR} first=%{ARGS}'"
SecRule &ARGS_POST_NAMES "@ge 0" "id:254329,phase:3,pass,log,msg:'p3 ARGS_POST_NAMES count=%{MATCHED_VAR} first=%{ARGS_POST_NAMES}'"
SecRule &ARGS_NAMES "@ge 0" "id:254330,phase:3,pass,log,msg:'p3 ARGS_NAMES count=%{MATCHED_VAR} first=%{ARGS_NAMES}'"
SecRule &MULTIPART_NAME "@ge 0" "id:254331,phase:3,pass,log,msg:'p3 MULTIPART_NAME count=%{MATCHED_VAR} first=%{MULTIPART_NAME}'"
SecRule &ARGS_POST:mint "@ge 0" "id:254332,phase:3,pass,log,msg:'p3 ARGS_POST:mint count=%{MATCHED_VAR} first=%{ARGS_POST:mint}'"
SecRule &ARGS_POST_NAMES:mint "@ge 0" "id:254333,phase:3,pass,log,msg:'p3 ARGS_POST_NAMES:mint count=%{MATCHED_VAR} first=%{ARGS_POST_NAMES:mint}'"
SecRule &MULTIPART_NAME:mint "@ge 0" "id:254334,phase:3,pass,log,msg:'p3 MULTIPART_NAME:mint count=%{MATCHED_VAR} first=%{MULTIPART_NAME:mint}'"
SecRule ARGS_POST:mint "@streq green" "id:254335,phase:3,pass,log,msg:'p3 ARGS_POST:mint matches [green]'"
SecRule ARGS_POST:mint "@streq fresh" "id:254336,phase:3,pass,log,msg:'p3 ARGS_POST:mint matches [fresh]'"
SecRule ARGS_POST:rose "@streq pink" "id:254337,phase:3,pass,log,msg:'p3 ARGS_POST:rose matches [pink]'"
SecRule ARGS_POST_NAMES:mint "@streq mint" "id:254338,phase:3,pass,log,msg:'p3 ARGS_POST_NAMES:mint matches [mint]'"
SecRule MULTIPART_NAME:mint "@streq mint" "id:254339,phase:3,pass,log,msg:'p3 MULTIPART_NAME:mint matches [mint]'"
"###;
const CASES: &[(&str, &str)] = &[
("single","--garden\r\nContent-Disposition: form-data; name=\"mint\"\r\nContent-Type: text/plain\r\n\r\ngreen\r\n--garden--\r\n"),
("several","--garden\r\nContent-Disposition: form-data; name=\"mint\"\r\nContent-Type: text/plain\r\n\r\ngreen\r\n--garden\r\nContent-Disposition: form-data; name=\"rose\"\r\nContent-Type: text/plain\r\n\r\npink\r\n--garden--\r\n"),
("empty","--garden\r\nContent-Disposition: form-data; name=\"mint\"\r\nContent-Type: text/plain\r\n\r\n\r\n--garden--\r\n"),
("repeated","--garden\r\nContent-Disposition: form-data; name=\"mint\"\r\nContent-Type: text/plain\r\n\r\ngreen\r\n--garden\r\nContent-Disposition: form-data; name=\"mint\"\r\nContent-Type: text/plain\r\n\r\nfresh\r\n--garden\r\nContent-Disposition: form-data; name=\"rose\"\r\nContent-Type: text/plain\r\n\r\npink\r\n--garden--\r\n")];
fn main() {
 let rules = modsec::Engine.load(RULES).unwrap();
 println!("LOAD accepted");
 for (name, body) in CASES {
  println!("CASE {name} bytes={}", body.len());
  let length = body.len().to_string();
  let headers = [modsec::Header { name: b"Content-Type", value: b"multipart/form-data; boundary=garden" },modsec::Header { name: b"Content-Length", value: length.as_bytes() }];
  let mut tx = rules.transaction(modsec::Request::with_uri(b"POST",b"/garden").with_headers(&headers).with_request_body(body.as_bytes()));
  println!("HEADERS {:?}",tx.process_request_headers());
  println!("BODY {:?}",tx.process_request_body());
  println!("RESPONSE_HEADERS {:?}",tx.process_response_headers());
  for m in tx.messages() { println!("MESSAGE {}",m.message.as_deref().unwrap_or("")); }
  for selector in [b"ARGS_POST".as_slice(), b"ARGS_POST_NAMES",b"MULTIPART_NAME"] { println!("READBACK {} {:?}",String::from_utf8_lossy(selector),tx.readback(selector)); }
 }
}
