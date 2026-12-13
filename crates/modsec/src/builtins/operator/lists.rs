//! Phrase and IP list operators, including their file-backed forms.
//!
//! Los operadores de listas de frases y direcciones IP, incluidas sus formas basadas en archivos.

use std::fmt;
use std::fs;
use std::net::IpAddr;
use std::path::{Path, PathBuf};

/// A parsed phrase or address-list operator.
///
/// Operador de lista de frases o direcciones analizado.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Lists {
    /// Case-insensitive phrase matching (`@pm`).
    Pm(Vec<Vec<u8>>),
    /// IP address or CIDR matching (`@ipMatch`).
    IpMatch(Vec<Network>),
    /// Phrase entries read from a local file (`@pmFromFile`).
    PmFromFile(PathBuf),
    /// IP entries read from a local file (`@ipMatchFromFile`).
    IpMatchFromFile(PathBuf),
}

/// An IPv4 or IPv6 network in canonical numeric form.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Network {
    address: IpAddr,
    prefix: u8,
}

/// Errors encountered while parsing or loading list operators.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ListError {
    /// The operator parameter contains no list members.
    EmptyList,
    /// A supplied address or CIDR is invalid.
    InvalidNetwork(String),
    /// A list file could not be read.
    Io { path: PathBuf, message: String },
}

impl fmt::Display for ListError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyList => f.write_str("list must not be empty"),
            Self::InvalidNetwork(value) => write!(f, "invalid IP network: {value}"),
            Self::Io { path, message } => {
                write!(f, "cannot read list file {}: {message}", path.display())
            }
        }
    }
}

impl std::error::Error for ListError {}

impl Network {
    /// Parse an IP address or CIDR network.
    pub fn parse(value: &str) -> Result<Self, ListError> {
        let (address_text, prefix_text) = value.split_once('/').unwrap_or((value, ""));
        let address = address_text
            .parse::<IpAddr>()
            .map_err(|_| ListError::InvalidNetwork(value.to_owned()))?;
        let max = if address.is_ipv4() { 32 } else { 128 };
        let prefix = if prefix_text.is_empty() {
            max
        } else {
            prefix_text
                .parse::<u8>()
                .ok()
                .filter(|n| *n <= max)
                .ok_or_else(|| ListError::InvalidNetwork(value.to_owned()))?
        };
        Ok(Self { address, prefix })
    }

    /// Return whether the address belongs to this network.
    pub fn contains(self, candidate: IpAddr) -> bool {
        match (self.address, candidate) {
            (IpAddr::V4(a), IpAddr::V4(b)) => {
                let mask = if self.prefix == 0 {
                    0
                } else {
                    u32::MAX << (32 - self.prefix)
                };
                u32::from(a) & mask == u32::from(b) & mask
            }
            (IpAddr::V6(a), IpAddr::V6(b)) => {
                let mask = if self.prefix == 0 {
                    0
                } else {
                    u128::MAX << (128 - self.prefix)
                };
                u128::from(a) & mask == u128::from(b) & mask
            }
            _ => false,
        }
    }
}

impl Lists {
    /// Parse a named operator and its byte-valued parameter. Unknown names return `Ok(None)`.
    pub fn parse(name: &[u8], parameter: &[u8]) -> Result<Option<Self>, ListError> {
        let name = name.strip_prefix(b"@").unwrap_or(name);
        let text = String::from_utf8_lossy(parameter);
        let parsed = match name {
            b"pm" => Self::Pm(split_phrases(parameter)?),
            b"ipMatch" => Self::IpMatch(split_networks(&text)?),
            b"pmFromFile" => Self::PmFromFile(PathBuf::from(text.trim())),
            b"ipMatchFromFile" => Self::IpMatchFromFile(PathBuf::from(text.trim())),
            _ => return Ok(None),
        };
        Ok(Some(parsed))
    }

    /// Resolve and read a file-backed operator relative to a rule source directory.
    pub fn resolve(&self, source_dir: &Path) -> Result<Self, ListError> {
        match self {
            Self::PmFromFile(path) => {
                let path = resolve_path(source_dir, path);
                let data = fs::read(&path).map_err(|e| ListError::Io {
                    path: path.clone(),
                    message: e.to_string(),
                })?;
                Ok(Self::Pm(file_lines(&data)))
            }
            Self::IpMatchFromFile(path) => {
                let path = resolve_path(source_dir, path);
                let data = fs::read_to_string(&path).map_err(|e| ListError::Io {
                    path: path.clone(),
                    message: e.to_string(),
                })?;
                Ok(Self::IpMatch(
                    data.lines()
                        .map(str::trim)
                        .filter(|s| !s.is_empty() && !s.starts_with('#'))
                        .map(Network::parse)
                        .collect::<Result<Vec<_>, _>>()?,
                ))
            }
            other => Ok(other.clone()),
        }
    }

    /// Match input bytes; matching never performs filesystem or network access.
    pub fn is_match(&self, input: &[u8]) -> bool {
        match self {
            Self::Pm(phrases) => phrases
                .iter()
                .any(|phrase| contains_ascii_case_insensitive(input, phrase)),
            Self::IpMatch(networks) => std::str::from_utf8(input)
                .ok()
                .and_then(|s| s.trim().parse::<IpAddr>().ok())
                .is_some_and(|ip| networks.iter().any(|network| network.contains(ip))),
            Self::PmFromFile(_) | Self::IpMatchFromFile(_) => false,
        }
    }

    /// Return the first phrase hit, preserving phrase-list order, for capture handling.
    pub fn capture(&self, input: &[u8]) -> Option<Vec<u8>> {
        match self {
            Self::Pm(phrases) => phrases
                .iter()
                .find(|phrase| contains_ascii_case_insensitive(input, phrase))
                .cloned(),
            _ => None,
        }
    }
}

fn resolve_path(source_dir: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        source_dir.join(path)
    }
}

fn split_phrases(input: &[u8]) -> Result<Vec<Vec<u8>>, ListError> {
    let phrases: Vec<_> = input
        .split(|b| b.is_ascii_whitespace())
        .filter(|p| !p.is_empty())
        .map(<[u8]>::to_vec)
        .collect();
    if phrases.is_empty() {
        Err(ListError::EmptyList)
    } else {
        Ok(phrases)
    }
}

fn split_networks(input: &str) -> Result<Vec<Network>, ListError> {
    let networks = input
        .split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(Network::parse)
        .collect::<Result<Vec<_>, _>>()?;
    if networks.is_empty() {
        Err(ListError::EmptyList)
    } else {
        Ok(networks)
    }
}

fn file_lines(input: &[u8]) -> Vec<Vec<u8>> {
    input
        .split(|b| *b == b'\n')
        .map(|line| line.strip_suffix(b"\r").unwrap_or(line))
        .filter(|line| !line.is_empty() && !line.starts_with(b"#"))
        .map(<[u8]>::to_vec)
        .collect()
}

fn contains_ascii_case_insensitive(haystack: &[u8], needle: &[u8]) -> bool {
    needle.is_empty()
        || haystack
            .windows(needle.len())
            .any(|window| window.eq_ignore_ascii_case(needle))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phrases_are_case_insensitive_and_capture_first_list_order_hit() {
        let op = Lists::parse(b"@pm", b"last first").unwrap().unwrap();
        assert!(op.is_match(b"FIRST then last"));
        assert_eq!(op.capture(b"FIRST then last"), Some(b"last".to_vec()));
        assert!(!op.is_match(b"unrelated"));
    }

    #[test]
    fn ip_networks_handle_boundaries_family_and_bad_input() {
        let net = Network::parse("192.0.2.0/24").unwrap();
        assert!(net.contains("192.0.2.255".parse().unwrap()));
        assert!(!net.contains("192.0.3.0".parse().unwrap()));
        assert!(!net.contains("::1".parse().unwrap()));
        assert!(Network::parse("10.0.0.1/33").is_err());
    }

    #[test]
    fn file_inputs_are_source_relative_and_reject_unreadable_path() {
        let op = Lists::parse(b"@pmFromFile", b"phrases.txt")
            .unwrap()
            .unwrap();
        assert!(matches!(
            op.resolve(Path::new("/not/a/real/source")),
            Err(ListError::Io { .. })
        ));
        assert_eq!(
            resolve_path(Path::new("/rules"), Path::new("lists/a")),
            Path::new("/rules/lists/a")
        );
        assert_eq!(file_lines(b"# comment\r\nhello\n"), vec![b"hello".to_vec()]);
    }
}
