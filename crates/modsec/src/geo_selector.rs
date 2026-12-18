//! Compiled GEO selectors over transaction-owned database results.
use crate::{
    target_list::{NameMatch, SelectionError, Target},
    variables::Value,
};
use std::{borrow::Cow, collections::BTreeMap};

#[derive(Debug, Clone)]
pub(crate) struct GeoSelector {
    name: NameMatch,
    exclusions: Vec<NameMatch>,
    suppressed: bool,
    count_identity: Option<Vec<u8>>,
}

pub(crate) fn is_geo(family: &str) -> bool {
    family
        .strip_prefix('&')
        .unwrap_or(family)
        .eq_ignore_ascii_case("GEO")
}

impl GeoSelector {
    pub(crate) fn compile(
        target: &Target<'_>,
        all: &[Target<'_>],
    ) -> Result<Option<Self>, SelectionError> {
        if !is_geo(target.variable) || target.excluded {
            return Ok(None);
        }
        let member = target.selector.map(|s| s.trim_matches(['\'', '"']));
        let pattern = member.filter(|s| s.starts_with('/') && s.ends_with('/'));
        let count = target.variable.starts_with('&');
        let excluded = all
            .iter()
            .filter(|t| t.excluded && t.variable.eq_ignore_ascii_case("GEO"));
        // Native removes identical selector identities before evaluation. Counts
        // wrap the underlying variable and do not inherit member-key exclusions.
        let suppressed = excluded
            .clone()
            .any(|t| t.selector.map(|s| s.trim_matches(['\'', '"'])) == member);
        let exclusions = if count || (member.is_some() && pattern.is_none()) {
            Vec::new()
        } else {
            excluded
                .filter_map(|t| t.selector)
                .map(|s| NameMatch::compile(Some(s), true, false, true))
                .collect::<Result<_, _>>()?
        };
        let count_identity = count.then(|| match (member, pattern) {
            (_, Some(p)) => format!("GEO:regex({})", &p[1..p.len() - 1]).into_bytes(),
            (Some(m), _) => format!("GEO:{m}").into_bytes(),
            _ => b"GEO".to_vec(),
        });
        Ok(Some(Self {
            name: NameMatch::compile(target.selector, true, false, false)?,
            exclusions,
            suppressed,
            count_identity,
        }))
    }

    pub(crate) fn count_identity(&self) -> Option<&[u8]> {
        self.count_identity.as_deref()
    }

    pub(crate) fn select<'a>(
        &self,
        fields: &'a BTreeMap<String, Vec<u8>>,
    ) -> Result<Vec<Value<'a>>, SelectionError> {
        if self.suppressed {
            return Ok(Vec::new());
        }
        // The reference MaxMind backend inserts fields in this schema order.
        // Its anchored dictionary resolves in the same selected GNU policy as
        // headers. Project the complete dictionary before filtering, so absent
        // or excluded fields cannot reorder the retained physical candidates.
        const FIELD_ORDER: [&str; 7] = [
            "COUNTRY_CODE",
            "COUNTRY_NAME",
            "COUNTRY_CONTINENT",
            "CITY",
            "POSTAL_CODE",
            "LATITUDE",
            "LONGITUDE",
        ];
        let mut fields: Vec<_> = fields.iter().collect();
        fields.sort_by_key(|(name, _)| {
            FIELD_ORDER
                .iter()
                .position(|field| field == name)
                .unwrap_or(usize::MAX)
        });
        let names: Vec<_> = fields.iter().map(|(name, _)| name.as_bytes()).collect();
        let order = crate::variables::collection_indices(&names)
            .unwrap_or_else(|| (0..fields.len()).collect());
        let mut values = Vec::new();
        for index in order {
            let (name, bytes) = fields[index];
            if !self.name.matches(name.as_bytes())? {
                continue;
            }
            let mut excluded = false;
            for exclusion in &self.exclusions {
                if exclusion.matches(name.as_bytes())? {
                    excluded = true;
                    break;
                }
            }
            if !excluded {
                values.push(Value {
                    key: Some(name.as_bytes()),
                    bytes: Cow::Owned(bytes.clone()),
                });
            }
        }
        if self.count_identity.is_some() {
            Ok(vec![Value {
                key: None,
                bytes: Cow::Owned(values.len().to_string().into_bytes()),
            }])
        } else {
            Ok(values)
        }
    }
}
