use modsec::operators::IpMatch;

#[test]
fn ipv4_ipv6_literals_and_cidrs_match() {
    let matcher = IpMatch::parse("192.0.2.0/24,2001:db8::/32\n198.51.100.7").unwrap();
    assert!(matcher.evaluate(b"192.0.2.19"));
    assert!(matcher.evaluate(b"198.51.100.7"));
    assert!(matcher.evaluate(b"2001:db8::abcd"));
    assert!(!matcher.evaluate(b"192.0.3.1"));
    assert!(!matcher.evaluate(b"2001:db9::1"));
}

#[test]
fn whitespace_comments_invalid_and_family_are_handled() {
    let matcher = IpMatch::parse("192.0.2.1,,2001:db8::1# local test values\n").unwrap();
    assert!(matcher.evaluate(b"192.0.2.1"));
    assert!(!matcher.evaluate(b" 192.0.2.1 "));
    assert!(!matcher.evaluate(b"192.0.2.1\xff"));
    assert!(!matcher.evaluate(b"not-an-address"));
    assert!(!matcher.evaluate(b""));
    assert!(IpMatch::parse("192.0.2.1,garbage").is_err());
    assert!(!IpMatch::parse("").unwrap().evaluate(b"192.0.2.1"));
    assert!(IpMatch::parse("# comment only").is_ok());
    assert!(IpMatch::parse(" 192.0.2.1").is_err());
    assert!(IpMatch::parse("192.0.2.1 ").is_err());
    assert!(IpMatch::parse("192.0.2.1, ,2001:db8::1").is_err());
    assert!(IpMatch::parse("192.0.2.1\r\n").is_err());
    assert!(IpMatch::parse("192.0.2.1\r\n2001:db8::1").is_err());
    assert!(IpMatch::parse(",,192.0.2.1,,").is_ok());
    assert!(IpMatch::parse("192.0.2.0/33").is_err());
}

#[test]
fn zero_and_full_prefixes_have_expected_boundaries() {
    let any_v4 = IpMatch::parse("0.0.0.0/0").unwrap();
    assert!(any_v4.evaluate(b"203.0.113.9"));
    assert!(!any_v4.evaluate(b"2001:db8::1"));
    let host = IpMatch::parse("2001:db8::1/128").unwrap();
    assert!(host.evaluate(b"2001:db8::1"));
    assert!(!host.evaluate(b"2001:db8::2"));
}
