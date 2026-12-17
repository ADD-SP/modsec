use modsec::{Engine, Outcome, Request, Transformation, apply_transformations};
use std::borrow::Cow;

#[test]
fn comment_transforms_match_byte_semantics_and_preserve_no_change_borrows() {
    assert_eq!(
        apply_transformations(b"pear/*apple*/plum", &[Transformation::ReplaceComments]).as_ref(),
        b"pear plum"
    );
    assert_eq!(
        apply_transformations(b"pear/*apple", &[Transformation::ReplaceComments]).as_ref(),
        b"pear "
    );
    assert_eq!(
        apply_transformations(b"pear", &[Transformation::ReplaceComments]),
        Cow::Borrowed(&b"pear"[..])
    );
    assert_eq!(
        apply_transformations(b"pear/*plum*/apple", &[Transformation::RemoveCommentsChar]).as_ref(),
        b"pearplumapple"
    );
    assert_eq!(
        apply_transformations(
            b"pear<!--plum-->--apple#fig",
            &[Transformation::RemoveCommentsChar]
        )
        .as_ref(),
        b"pearplumapplefig"
    );
    assert_eq!(
        apply_transformations(b"pear", &[Transformation::RemoveCommentsChar]),
        Cow::Borrowed(&b"pear"[..])
    );
    assert_eq!(
        apply_transformations(b"", &[Transformation::RemoveCommentsChar]).as_ref(),
        b""
    );
}

#[test]
fn comments_transforms_compose_reset_and_match_phase_one_public_results() {
    let chain = [
        Transformation::ReplaceComments,
        Transformation::RemoveCommentsChar,
    ];
    assert_eq!(
        apply_transformations(b"pear/*plum*/#apple", &chain).as_ref(),
        b"pear apple"
    );
    assert_eq!(
        apply_transformations(
            b"pear/*plum*/",
            &[Transformation::ReplaceComments, Transformation::None]
        )
        .as_ref(),
        b"pear/*plum*/"
    );

    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq pear plum\" \"id:933553,phase:1,deny,status:403,t:replaceComments\"\n",
        "SecRule REQUEST_METHOD \"@streq pearplumapple\" \"id:942206,phase:1,deny,status:403,t:removeCommentsChar\"\n",
    )).unwrap();
    let mut replaced = rules.transaction(Request::new("pear/*apple*/plum"));
    assert_eq!(
        replaced.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 933553
        }
    );
    let mut removed = rules.transaction(Request::new("pear/*plum*/apple"));
    assert_eq!(
        removed.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 942206
        }
    );

    assert!(Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq pear\" \"id:7,phase:1,pass,t:replaceComment\"\n").is_err());
}

#[test]
fn remove_comments_builtin_handles_ordinary_fruit_labels_and_boundaries() {
    let t = Transformation::RemoveComments;
    assert_eq!(apply_transformations(b"", &[t]).as_ref(), b"");
    assert_eq!(
        apply_transformations(b"pear/*apple*/plum", &[t]).as_ref(),
        b"pearplum"
    );
    assert_eq!(
        apply_transformations(b"pear<!--apple-->plum", &[t]).as_ref(),
        b"pearplum"
    );
    assert_eq!(
        apply_transformations(b"pear#apple", &[t]).as_ref(),
        b"pear "
    );
    assert_eq!(
        apply_transformations(b"pear--apple", &[t]).as_ref(),
        b"pear "
    );
    assert_eq!(
        apply_transformations(b"pear/*apple", &[t]).as_ref(),
        b"pear "
    );
    assert_eq!(
        apply_transformations(b"pear<!--apple", &[t]).as_ref(),
        b"pear "
    );
    assert_eq!(
        apply_transformations(b"plain fruit", &[t]),
        Cow::Borrowed(&b"plain fruit"[..])
    );
    assert_eq!(
        apply_transformations(b"pear\xff/*apple*/plum", &[t]).as_ref(),
        b"pear\xffplum"
    );
    assert_eq!(
        apply_transformations(b"pear/*apple*//*plum*/", &[t]).as_ref(),
        b"pear"
    );
    assert_eq!(
        apply_transformations(b"pear/*apple*/plum", &[t, Transformation::Lowercase]).as_ref(),
        b"pearplum"
    );
    assert_eq!(
        apply_transformations(b"pear/*apple*/plum", &[t, Transformation::None]).as_ref(),
        b"pear/*apple*/plum"
    );

    let rules = Engine.load(concat!(
        "SecRuleEngine On\n",
        "SecRule REQUEST_METHOD \"@streq pearplum\" \"id:933554,phase:1,deny,status:403,t:none,t:removeComments\"\n",
    )).unwrap();
    let mut tx = rules.transaction(Request::new("pear/*apple*/plum"));
    assert_eq!(
        tx.process_request_headers().unwrap(),
        Outcome::Deny {
            status: 403,
            rule_id: 933554
        }
    );
    assert!(Engine.load("SecRuleEngine On\nSecRule REQUEST_METHOD \"@streq pear\" \"id:933555,phase:1,pass,t:removeComment\"\n").is_err());
}
