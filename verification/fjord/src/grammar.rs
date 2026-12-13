//! Small typed derivation layer for reachable SecLang production families.
//! The checked-in inventory is extracted from the v3.0.17 Bison source.

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Expr {
    Rule {
        target: String,
        operator: String,
        actions: String,
    },
    Action(String),
    Marker(String),
    Directive(String),
    Sequence(Vec<Expr>),
    Chain {
        head: Box<Expr>,
        tail: Box<Expr>,
    },
}

impl Expr {
    pub fn render(&self) -> String {
        match self {
            Self::Rule {
                target,
                operator,
                actions,
            } => format!("SecRule {target} {operator} {actions}"),
            Self::Action(actions) => format!("SecAction {actions}"),
            Self::Marker(name) => format!("SecMarker {name}"),
            Self::Directive(line) => line.clone(),
            Self::Sequence(items) => items
                .iter()
                .map(Self::render)
                .collect::<Vec<_>>()
                .join("\n"),
            Self::Chain { head, tail } => {
                let rendered = head.render();
                let chained = rendered.rfind('"').map_or_else(
                    || format!("{rendered},chain"),
                    |end| format!("{},chain{}", &rendered[..end], &rendered[end..]),
                );
                format!("{chained}\n {}", tail.render())
            }
        }
    }
}

/// Construct alternatives across expression, directive/configuration, variable,
/// operator, action-list, and recursive line families using bounded choices.
pub fn derive(index: u64, id: u64) -> Expr {
    let target = [
        "REQUEST_METHOD",
        "REQUEST_URI",
        "ARGS:alpha",
        "!ARGS:password",
        "&ARGS",
        "REQUEST_HEADERS:X-Fjord",
        "ARGS|!ARGS:password",
        "REQUEST_METHOD|REQUEST_URI",
    ][((index / 2) % 8) as usize];
    let op = [
        "\"@streq GET\"",
        "\"@contains fjord\"",
        "\"@rx ^(GET|POST)$\"",
        "\"!@streq TRACE\"",
    ][(index as usize / 6) % 4];
    let act = [
        "pass,log",
        "pass,t:lowercase",
        "pass,setvar:tx.fjord=+1",
        "deny,status:403,log",
    ][(index as usize / 24) % 4];
    let base = Expr::Rule {
        target: target.into(),
        operator: op.into(),
        actions: format!("\"id:{id},phase:1,{act}\""),
    };
    match index % 12 {
        0 => base,
        1 => Expr::Action(format!("\"id:{id},phase:1,pass,setvar:tx.count=+1\"")),
        2 => Expr::Marker(format!("fjord-{id}")),
        3 => Expr::Sequence(vec![
            Expr::Directive("SecDefaultAction \"phase:1,pass,log\"".into()),
            base,
        ]),
        4 => Expr::Sequence(vec![
            Expr::Directive("SecRequestBodyAccess On".into()),
            base,
        ]),
        5 => Expr::Sequence(vec![base.clone(), Expr::Marker(format!("fjord-{id}"))]),
        6 => Expr::Chain {
            head: Box::new(Expr::Rule {
                target: "REQUEST_METHOD".into(),
                operator: "\"@streq GET\"".into(),
                actions: format!("\"id:{id},phase:1,chain,pass,log\""),
            }),
            tail: Box::new(Expr::Rule {
                target: "REQUEST_URI".into(),
                operator: "\"@contains fjord\"".into(),
                actions: "\"t:none\"".into(),
            }),
        },
        7 => Expr::Sequence(vec![
            base.clone(),
            Expr::Rule {
                target: "TX:fjord".into(),
                operator: "\"@streq 1\"".into(),
                actions: format!("\"id:{},phase:1,pass,log\"", id + 1),
            },
        ]),
        8 => Expr::Sequence(vec![Expr::Directive("SecRuleEngine On".into()), base]),
        9 => Expr::Sequence(vec![Expr::Directive("SecMarker start".into()), base]),
        10 => Expr::Rule {
            target: "REQUEST_METHOD|REQUEST_URI".into(),
            operator: op.into(),
            actions: format!("\"id:{id},phase:1,t:none,{act}\""),
        },
        _ => Expr::Sequence(vec![
            Expr::Directive("SecResponseBodyAccess On".into()),
            Expr::Action(format!("\"id:{id},phase:3,pass,log\"")),
        ]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn typed_derivations_reach_each_expression_shape_and_render_recursion() {
        let rendered: Vec<_> = (0..12).map(|i| derive(i, 100 + i).render()).collect();
        assert!(rendered.iter().any(|s| s.contains("SecAction")));
        assert!(rendered.iter().any(|s| s.contains("SecMarker")));
        assert!(rendered.iter().any(|s| s.contains("chain")));
        assert!(rendered.iter().any(|s| s.contains("SecDefaultAction")));
        assert!(rendered.iter().any(|s| s.contains("TX:fjord")));
        assert!(
            rendered
                .iter()
                .any(|s| s.contains("REQUEST_METHOD|REQUEST_URI"))
        );
    }
}
