//! Standalone production predicates: no engine, rules, or transaction required.
use modsec::operators::StringOperator;

fn main() {
    for (index, input) in [
        b"marigold".as_slice(),
        b"ceramic bowl",
        b"",
        b"\0",
        b"iris\0petal",
        b"\xff",
    ]
    .into_iter()
    .enumerate()
    {
        let yes = StringOperator::UnconditionalMatch.evaluate(input, b"ignored");
        let no = StringOperator::NoMatch.evaluate(input, b"ignored");
        assert!(yes);
        assert!(!no);
        println!("{index}|{}|{}", u8::from(yes), u8::from(no));
    }
}
