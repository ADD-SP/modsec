//! Verification-only model of libmodsecurity 3.0.17 Transformation::instantiate.
//! This deliberately does not participate in rule loading or the public registry.
use modsec::{Transformation, apply_transformations};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FactoryBinding {
    Component(Transformation),
    GenericBase,
    #[allow(dead_code)]
    MissingBinding(&'static str),
}

#[derive(Debug, PartialEq, Eq)]
pub enum BindingDiagnostic {
    MissingComponent {
        name: String,
        component: &'static str,
    },
}

pub fn resolve(name: &str) -> FactoryBinding {
    use Transformation as T;
    let entries = [
        ("base64DecodeExt", Some(T::Base64DecodeExt)),
        ("base64Decode", Some(T::Base64Decode)),
        ("base64Encode", Some(T::Base64Encode)),
        ("cmd_line", Some(T::CmdLine)),
        ("compress_whitespace", Some(T::CompressWhitespace)),
        ("cssDecode", Some(T::CssDecode)),
        ("escapeSeqDecode", Some(T::EscapeSeqDecode)),
        ("hexDecode", Some(T::HexDecode)),
        ("hexEncode", Some(T::HexEncode)),
        ("htmlEntityDecode", Some(T::HtmlEntityDecode)),
        ("jsDecode", Some(T::JsDecode)),
        ("length", Some(T::Length)),
        ("lowercase", Some(T::Lowercase)),
        ("md5", Some(T::Md5)),
        ("none", Some(T::None)),
        ("normalizePathWin", Some(T::NormalizePathWin)),
        ("normalisePathWin", Some(T::NormalizePathWin)),
        ("normalizePath", Some(T::NormalizePath)),
        ("normalisePath", Some(T::NormalizePath)),
        ("parityEven7bit", Some(T::ParityEven7bit)),
        ("parityOdd7bit", Some(T::ParityOdd7bit)),
        ("parityZero7bit", Some(T::ParityZero7bit)),
        ("removeCommentsChar", Some(T::RemoveCommentsChar)),
        ("removeComments", Some(T::RemoveComments)),
        ("removeNulls", Some(T::RemoveNulls)),
        ("removeWhitespace", Some(T::RemoveWhitespace)),
        ("compressWhitespace", Some(T::CompressWhitespace)),
        ("replaceComments", Some(T::ReplaceComments)),
        ("replaceNulls", Some(T::ReplaceNulls)),
        ("sha1", Some(T::Sha1)),
        ("sqlHexDecode", Some(T::SqlHexDecode)),
        ("transformation", None),
        ("trimLeft", Some(T::TrimLeft)),
        ("trimRight", Some(T::TrimRight)),
        ("trim", Some(T::Trim)),
        ("uppercase", Some(T::Uppercase)),
        ("urlDecodeUni", Some(T::UrlDecodeUni)),
        ("urlDecode", Some(T::UrlDecode)),
        ("urlEncode", Some(T::UrlEncode)),
        ("utf8toUnicode", Some(T::Utf8ToUnicode)),
    ];
    for (prefix, component) in entries {
        if name.starts_with(prefix) {
            return component
                .map_or_else(|| FactoryBinding::GenericBase, FactoryBinding::Component);
        }
    }
    FactoryBinding::GenericBase
}

pub fn apply(name: &str, input: &[u8]) -> Result<Vec<u8>, BindingDiagnostic> {
    match resolve(name) {
        FactoryBinding::GenericBase => Ok(input.to_vec()),
        FactoryBinding::Component(transform) => {
            Ok(apply_transformations(input, &[transform]).into_owned())
        }
        FactoryBinding::MissingBinding(component) => Err(BindingDiagnostic::MissingComponent {
            name: name.into(),
            component,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use modsec::{Engine, TransformationRegistry};

    #[test]
    fn fruit_profile_keeps_factory_registry_and_rule_admission_distinct() {
        let input = b"  Apricot Pear  ";
        assert_eq!(apply("lowercase", input).unwrap(), b"  apricot pear  ");
        assert_eq!(apply("apricot", input).unwrap(), input);
        assert!(matches!(resolve("apricot"), FactoryBinding::GenericBase));
        assert!(matches!(
            TransformationRegistry::new().prepare("apricot"),
            Err(modsec::TransformationResolutionError::UnknownName(_))
        ));
        assert!(TransformationRegistry::new().prepare("LOWERCASE").is_ok());
        for name in ["md5", "sqlHexDecode", "urlEncode"] {
            assert!(matches!(resolve(name), FactoryBinding::Component(_)));
            assert!(apply(name, input).is_ok());
            assert!(TransformationRegistry::new().prepare(name).is_ok());
        }
        for name in ["cmd_line", "compress_whitespace"] {
            assert!(matches!(resolve(name), FactoryBinding::Component(_)));
            assert!(TransformationRegistry::new().prepare(name).is_err());
        }
        assert!(Engine.load("SecRuleEngine On\nSecRule REQUEST_HEADERS:X-Fruit \"@streq apricot\" \"id:72471,phase:1,pass,nolog,t:cmd_line\"\n").is_err());
    }

    #[test]
    fn prefix_order_and_original_input_are_retained() {
        assert_eq!(
            resolve("base64DecodeExt"),
            FactoryBinding::Component(Transformation::Base64DecodeExt)
        );
        assert_eq!(
            resolve("trimLeftPear"),
            FactoryBinding::Component(Transformation::TrimLeft)
        );
        let input = b"Pear";
        let _ = apply("lowercase", input).unwrap();
        assert_eq!(input, b"Pear");
    }
}
