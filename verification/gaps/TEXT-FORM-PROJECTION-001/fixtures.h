#include <string>
const std::string rules=R"RULES(SecRuleEngine On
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
)RULES";
const std::pair<std::string,std::string> cases[]={
{"single","--garden\r\nContent-Disposition: form-data; name=\"mint\"\r\nContent-Type: text/plain\r\n\r\ngreen\r\n--garden--\r\n"},
{"several","--garden\r\nContent-Disposition: form-data; name=\"mint\"\r\nContent-Type: text/plain\r\n\r\ngreen\r\n--garden\r\nContent-Disposition: form-data; name=\"rose\"\r\nContent-Type: text/plain\r\n\r\npink\r\n--garden--\r\n"},
{"empty","--garden\r\nContent-Disposition: form-data; name=\"mint\"\r\nContent-Type: text/plain\r\n\r\n\r\n--garden--\r\n"},
{"repeated","--garden\r\nContent-Disposition: form-data; name=\"mint\"\r\nContent-Type: text/plain\r\n\r\ngreen\r\n--garden\r\nContent-Disposition: form-data; name=\"mint\"\r\nContent-Type: text/plain\r\n\r\nfresh\r\n--garden\r\nContent-Disposition: form-data; name=\"rose\"\r\nContent-Type: text/plain\r\n\r\npink\r\n--garden--\r\n"}};
