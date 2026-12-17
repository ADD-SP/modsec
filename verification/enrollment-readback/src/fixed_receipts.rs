//! Opt-in ordered source receipts for the one approved fixed profile.
//! Declarations are expectations only; evidence is built from public loader snapshots.
use modsec::SourceRead;
use std::path::PathBuf;

const ROOT: &str = "verification/crs_offline/fixed-startup-profile.conf";
const ROOT_SHA: &str = "0f3d3ac350a72f77e903ce148955de982c9e7a637cc5913bd06fd4224e757165";
// Copied from the pinned initial-profile-manifest.json, in declaration order.
const SOURCES: &[(&str, &str)] = &[
    (
        "/opt/owasp-crs-4.31.0/crs-setup.conf.example",
        "5259f90525ffff92143c423f632991f4f893cb7fcdcd3a7d01394909f8094ebf",
    ),
    (
        "/opt/owasp-crs-4.31.0/rules/REQUEST-901-INITIALIZATION.conf",
        "12795c67b098ba725dcc65ae9934277f2ae965746714ac4033096f084243d0b7",
    ),
    (
        "/opt/owasp-crs-4.31.0/rules/REQUEST-905-COMMON-EXCEPTIONS.conf",
        "3e7e9a3ba048f0fcebeefe2ab56ba3d78bba796582c492deeb8a0f6c4e613537",
    ),
    (
        "/opt/owasp-crs-4.31.0/rules/REQUEST-911-METHOD-ENFORCEMENT.conf",
        "f01cc7d18fe1a0fff4733c97390378715bd7e63fb7dd0f5d29f57db2d40d365d",
    ),
    (
        "/opt/owasp-crs-4.31.0/rules/REQUEST-913-SCANNER-DETECTION.conf",
        "12bc09aa528ee684cc7aac94c901685466776a97bbe6136677cbce0638656707",
    ),
    (
        "/opt/owasp-crs-4.31.0/rules/REQUEST-920-PROTOCOL-ENFORCEMENT.conf",
        "86f9c6755907711c7e4e7ae7dd2c6ce665dd2d5612efc3366de618394ad5850f",
    ),
    (
        "/opt/owasp-crs-4.31.0/rules/REQUEST-921-PROTOCOL-ATTACK.conf",
        "849285f009dd7adc1427e5eba2343e7bca1b3c7d85c7069049a6b9af5d096e9f",
    ),
    (
        "/opt/owasp-crs-4.31.0/rules/REQUEST-922-MULTIPART-ATTACK.conf",
        "dd09f32b8aa24b1dd434277ed53098b66d32fcfc3e56195087e1ccc53b5f2461",
    ),
    (
        "/opt/owasp-crs-4.31.0/rules/REQUEST-930-APPLICATION-ATTACK-LFI.conf",
        "a9a91f0f6a1e061803e43c52b997944c04e5acd3fb4830d2d9778fb2d2fc8368",
    ),
    (
        "/opt/owasp-crs-4.31.0/rules/REQUEST-931-APPLICATION-ATTACK-RFI.conf",
        "5581d00f9e534b27dfa6bc85d3af266717e96f223a57e0e3a1132ad5fab7a7d5",
    ),
    (
        "/opt/owasp-crs-4.31.0/rules/REQUEST-932-APPLICATION-ATTACK-RCE.conf",
        "e571642a441c2e13f8a22ecae4ac93bc57fe84d1340075bdba116cf818750948",
    ),
    (
        "/opt/owasp-crs-4.31.0/rules/REQUEST-933-APPLICATION-ATTACK-PHP.conf",
        "64a75982547d41c3e4fac991cd9bf73e62182b352e27a01f3fbbeb3ca47720f6",
    ),
    (
        "/opt/owasp-crs-4.31.0/rules/REQUEST-934-APPLICATION-ATTACK-GENERIC.conf",
        "13aa48791873a1e05c1ad6173c5abcee808f542253296046d04b414888b6e85d",
    ),
    (
        "/opt/owasp-crs-4.31.0/rules/REQUEST-941-APPLICATION-ATTACK-XSS.conf",
        "b35208ba7bbe9629275c03e0dccf8ef3ee6bd12b2f38273c6dfad5dd77c7839d",
    ),
    (
        "/opt/owasp-crs-4.31.0/rules/REQUEST-942-APPLICATION-ATTACK-SQLI.conf",
        "5c64cf3b30e24df416c2972f92b8b051f9c94e32e21e6730d4182f2614b47a97",
    ),
    (
        "/opt/owasp-crs-4.31.0/rules/REQUEST-943-APPLICATION-ATTACK-SESSION-FIXATION.conf",
        "4850deeca496edfe4491fe0a4423a1542c57c86f166b33d56765b1502f45ca81",
    ),
    (
        "/opt/owasp-crs-4.31.0/rules/REQUEST-944-APPLICATION-ATTACK-JAVA.conf",
        "0f67032fe0fca656f8156b426ad3ee77a7510030736ffa19b9206a80bc0c7e8a",
    ),
    (
        "/opt/owasp-crs-4.31.0/rules/REQUEST-949-BLOCKING-EVALUATION.conf",
        "3af7905dae958b35d395092efddeac37e64b9749b819c44f8fa8dfaf64d39706",
    ),
    (
        "/opt/owasp-crs-4.31.0/rules/REQUEST-999-COMMON-EXCEPTIONS-AFTER.conf",
        "88faa3d3fe781f7e4b6e55f01efb5c3267fd066c4f79bc5a382cd8853bb35372",
    ),
    (
        "/opt/owasp-crs-4.31.0/rules/RESPONSE-950-DATA-LEAKAGES.conf",
        "d2895eb47ea27db6ed89d29247be097cc3350c01ffcbd33fe6d179acef41a3b5",
    ),
    (
        "/opt/owasp-crs-4.31.0/rules/RESPONSE-951-DATA-LEAKAGES-SQL.conf",
        "d20f19c9ae877f7807c35dcb69b4a1f4ba1d2e3e2deab5e40b208eed1d98dfdf",
    ),
    (
        "/opt/owasp-crs-4.31.0/rules/RESPONSE-952-DATA-LEAKAGES-JAVA.conf",
        "b0338ec25708ead2979ed2005802d9987e9372c7b15fa6f6594119068249ea34",
    ),
    (
        "/opt/owasp-crs-4.31.0/rules/RESPONSE-953-DATA-LEAKAGES-PHP.conf",
        "9fb2c0a1c7073f46e4ec736e3e8dd675d4fac5a38070a604f8144cbe86e05365",
    ),
    (
        "/opt/owasp-crs-4.31.0/rules/RESPONSE-954-DATA-LEAKAGES-IIS.conf",
        "4ee18ee144677b13c1ef3083827650f00b7f93476bee846fc20248815e40c00d",
    ),
    (
        "/opt/owasp-crs-4.31.0/rules/RESPONSE-955-WEB-SHELLS.conf",
        "08800522108e1f6ba2c5f0a8f2aff8de060def5babf37495c1059b5b2949ef35",
    ),
    (
        "/opt/owasp-crs-4.31.0/rules/RESPONSE-956-DATA-LEAKAGES-RUBY.conf",
        "318c4b6f217648008b052292f0b7c2b4fced03b39879fcdfeff68dd4174816ec",
    ),
    (
        "/opt/owasp-crs-4.31.0/rules/RESPONSE-959-BLOCKING-EVALUATION.conf",
        "2c094884d34b88fcbb287409626e786872697677a2840fea9e46c765d14d553a",
    ),
    (
        "/opt/owasp-crs-4.31.0/rules/RESPONSE-980-CORRELATION.conf",
        "76138c83f196cc346f377f79fcf84f905321c5890c84f996f71cdeed54be854a",
    ),
];

#[derive(Clone)]
struct Expected {
    path: PathBuf,
    digest: String,
}

fn fixed_expected() -> Result<Vec<Expected>, &'static str> {
    let root = std::env::current_dir()
        .map_err(|_| "fixed_root_unavailable")?
        .join(ROOT);
    let mut expected = vec![Expected {
        path: root,
        digest: ROOT_SHA.to_owned(),
    }];
    expected.extend(SOURCES.iter().map(|(path, digest)| Expected {
        path: PathBuf::from(path),
        digest: (*digest).to_owned(),
    }));
    Ok(expected)
}

fn preflight(expected: &[Expected]) -> Result<(), &'static str> {
    for (index, source) in expected.iter().enumerate() {
        let metadata = std::fs::symlink_metadata(&source.path).map_err(|_| "source_unavailable")?;
        if !metadata.file_type().is_file()
            || source
                .path
                .canonicalize()
                .map_err(|_| "source_unavailable")?
                != source.path
        {
            return Err("source_path_mismatch");
        }
        let bytes = std::fs::read(&source.path).map_err(|_| "source_unavailable")?;
        if digest(&bytes) != source.digest || (index == 0 && bytes.len() != 2165) {
            return Err("source_identity_mismatch");
        }
    }
    Ok(())
}

fn checked_hashes(
    reads: &[SourceRead],
    expected: &[Expected],
) -> Result<Vec<String>, &'static str> {
    if reads.len() != expected.len() || expected.is_empty() {
        return Err("receipt_count_mismatch");
    }
    reads
        .iter()
        .zip(expected)
        .enumerate()
        .map(|(index, (read, source))| {
            let ancestry: &[PathBuf] = if index == 0 {
                &[]
            } else {
                std::slice::from_ref(&expected[0].path)
            };
            let hash = digest(&read.bytes);
            if read.requested_path != source.path
                || read.resolved_path != source.path
                || read.ancestry != ancestry
                || hash != source.digest
            {
                return Err("receipt_identity_or_order_mismatch");
            }
            Ok(hash)
        })
        .collect()
}

fn record(hashes: &[String]) -> String {
    let ordered = hashes
        .iter()
        .enumerate()
        .map(|(index, hash)| format!("{index}:{hash}"))
        .collect::<Vec<_>>()
        .join(",");
    // Hash exact ASCII index:sha256 LF records, retaining every occurrence.
    let canonical = hashes
        .iter()
        .enumerate()
        .map(|(index, hash)| format!("{index}:{hash}\n"))
        .collect::<String>();
    format!(
        "schema=rust-fixed-source-receipts-v1 count={} ordered={} ordered_sha256={} native_read_receipts=unavailable",
        hashes.len(),
        ordered,
        digest(canonical.as_bytes())
    )
}

/// Load only the pinned profile after checking all fixed source identities.
/// Emit ordinal/digest evidence from successful actual source reads.
/// No paths, source text, rule identities, transactions or native execution are emitted.
/// Failure returns an anonymous reason, never partial evidence. Trusted local
/// files must remain unchanged throughout; this is not an atomic filesystem snapshot.
pub fn load_fixed_crs_source_receipts() -> Result<String, &'static str> {
    let expected = fixed_expected()?;
    preflight(&expected)?;
    let (_rules, _summary, reads) =
        super::load_fixed_crs_with_source_receipts().map_err(|_| "public_load_failed")?;
    let hashes = checked_hashes(&reads, &expected)?;
    preflight(&expected)?;
    Ok(record(&hashes))
}

/// Validate a complete canonical receipt record against the pinned profile's
/// ordered hashes, contiguous zero-based indices, count and sequence digest.
/// Accepts an optional final LF only. This checks framing/identity, not provenance:
/// a matching supplied string alone does not prove that a load occurred.
pub fn validate_fixed_crs_source_receipts(report: &str) -> Result<(), &'static str> {
    let hashes = std::iter::once(ROOT_SHA)
        .chain(SOURCES.iter().map(|(_, hash)| *hash))
        .map(str::to_owned)
        .collect::<Vec<_>>();
    if report.strip_suffix('\n').unwrap_or(report) != record(&hashes) {
        return Err("receipt_report_mismatch");
    }
    Ok(())
}

// SHA-256, FIPS 180-4. Local hashing has no process, hook or output channel.
fn digest(input: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut state: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let mut padded = input.to_vec();
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&(input.len() as u64).wrapping_mul(8).to_be_bytes());
    for block in padded.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for (word, bytes) in w.iter_mut().zip(block.as_chunks::<4>().0) {
            *word = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = state;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let t1 = h
                .wrapping_add(s1)
                .wrapping_add((e & f) ^ (!e & g))
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let t2 = s0.wrapping_add((a & b) ^ (a & c) ^ (b & c));
            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (s, value) in state.iter_mut().zip([a, b, c, d, e, f, g, h]) {
            *s = s.wrapping_add(value);
        }
    }
    state.iter().map(|word| format!("{word:08x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use modsec::Engine;
    use std::path::Path;

    #[test]
    fn sha256_known_answers_and_padding_boundaries() {
        for (input, hash) in [
            (
                "",
                "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
            ),
            (
                "abc",
                "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
            ),
            (
                "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq",
                "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
            ),
        ] {
            assert_eq!(digest(input.as_bytes()), hash);
        }
        assert_eq!(
            digest(&vec![b'a'; 1_000_000]),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
    }

    fn expected() -> Vec<Expected> {
        ["root.conf", "first.conf", "second.conf"]
            .iter()
            .map(|name| Expected {
                path: Path::new("/synthetic-fixed-receipts").join(name),
                digest: digest(b"# inert\n"),
            })
            .collect()
    }

    fn snapshots(expected: &[Expected]) -> Vec<SourceRead> {
        expected
            .iter()
            .enumerate()
            .map(|(index, item)| SourceRead {
                requested_path: item.path.clone(),
                resolved_path: item.path.clone(),
                ancestry: if index == 0 {
                    vec![]
                } else {
                    vec![expected[0].path.clone()]
                },
                bytes: b"# inert\n".to_vec(),
            })
            .collect()
    }

    #[test]
    fn actual_snapshot_order_count_paths_ancestry_and_bytes() {
        let expected = expected();
        let reads = snapshots(&expected);
        assert_eq!(checked_hashes(&reads, &expected).unwrap().len(), 3);
        for count in [0, 1, 2] {
            assert!(checked_hashes(&reads[..count], &expected).is_err());
        }
        let mut extra = reads.clone();
        extra.push(reads[1].clone());
        assert!(checked_hashes(&extra, &expected).is_err());
        let mut changed = reads.clone();
        changed.swap(1, 2);
        assert!(checked_hashes(&changed, &expected).is_err());
        let mut changed = reads.clone();
        changed[1].requested_path = PathBuf::from("/synthetic-fixed-receipts/other.conf");
        assert!(checked_hashes(&changed, &expected).is_err());
        let mut changed = reads.clone();
        changed[1].resolved_path = changed[2].resolved_path.clone();
        assert!(checked_hashes(&changed, &expected).is_err());
        let mut changed = reads.clone();
        changed[1].ancestry.clear();
        assert!(checked_hashes(&changed, &expected).is_err());
        let mut changed = reads.clone();
        changed[0].ancestry.push(expected[0].path.clone());
        assert!(checked_hashes(&changed, &expected).is_err());
        let mut changed = reads.clone();
        changed[2].bytes.push(b' ');
        assert!(checked_hashes(&changed, &expected).is_err());
    }

    #[test]
    fn strict_report_pins_ordinals_digests_count_and_framing() {
        let hashes = std::iter::once(ROOT_SHA)
            .chain(SOURCES.iter().map(|(_, hash)| *hash))
            .map(str::to_owned)
            .collect::<Vec<_>>();
        let good = record(&hashes);
        // Independently calculated from the pinned declaration using Python hashlib.
        assert!(good.contains(
            "ordered_sha256=ec0e1c838ab1fe6fe6bd6c717fdb48e85ce6c1c4b49e94200e00474234fa79fe"
        ));
        assert!(validate_fixed_crs_source_receipts(&good).is_ok());
        assert!(validate_fixed_crs_source_receipts(&(good.clone() + "\n")).is_ok());
        for bad in [
            good.replace("count=29", "count=28"),
            good.replace("0:", "1:"),
            good.replace(ROOT_SHA, &"0".repeat(64)),
            good.clone() + " count=29",
            good.clone() + "\n\n",
            good.replace("unavailable", "available"),
            good.replace("ordered_sha256=", "other="),
        ] {
            assert!(validate_fixed_crs_source_receipts(&bad).is_err());
        }
        let mut reversed = hashes.clone();
        reversed.swap(1, 2);
        assert!(validate_fixed_crs_source_receipts(&record(&reversed)).is_err());
        assert_ne!(record(&hashes), record(&reversed));
    }

    #[test]
    fn preflight_identity_missing_and_symlink_controls() {
        let dir = std::env::temp_dir().join(format!("enrollment-preflight-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let dir = dir.canonicalize().unwrap();
        let root = dir.join("root.conf");
        let child = dir.join("child.conf");
        let bytes = vec![b'#'; 2165];
        std::fs::write(&root, &bytes).unwrap();
        std::fs::write(&child, b"# inert\n").unwrap();
        let expected = vec![
            Expected {
                path: root.clone(),
                digest: digest(&bytes),
            },
            Expected {
                path: child.clone(),
                digest: digest(b"# inert\n"),
            },
        ];
        assert!(preflight(&expected).is_ok());
        std::fs::write(&child, b"# changed\n").unwrap();
        assert_eq!(preflight(&expected), Err("source_identity_mismatch"));
        std::fs::remove_file(&child).unwrap();
        assert_eq!(preflight(&expected), Err("source_unavailable"));
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&root, &child).unwrap();
            assert_eq!(preflight(&expected), Err("source_path_mismatch"));
            std::fs::remove_file(&child).unwrap();
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn public_inert_loader_receipts_are_snapshots_not_later_reads() {
        let dir =
            std::env::temp_dir().join(format!("enrollment-fixed-receipts-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let dir = dir.canonicalize().unwrap();
        let root = dir.join("root.conf");
        let first = dir.join("first.conf");
        let second = dir.join("second.conf");
        let text = format!(
            "Include {}\nInclude {}\n",
            first.display(),
            second.display()
        );
        std::fs::write(&root, &text).unwrap();
        std::fs::write(&first, b"# apple\n").unwrap();
        std::fs::write(&second, b"").unwrap();
        let expected = vec![
            Expected {
                path: root.clone(),
                digest: digest(text.as_bytes()),
            },
            Expected {
                path: first.clone(),
                digest: digest(b"# apple\n"),
            },
            Expected {
                path: second.clone(),
                digest: digest(b""),
            },
        ];
        let (_, reads) = Engine.load_file_with_receipt(&root).unwrap();
        assert_eq!(
            checked_hashes(&reads, &expected).unwrap(),
            expected
                .iter()
                .map(|item| item.digest.clone())
                .collect::<Vec<_>>()
        );
        std::fs::write(&first, b"# later\n").unwrap();
        assert!(checked_hashes(&reads, &expected).is_ok());
        std::fs::remove_file(&second).unwrap();
        assert!(Engine.load_file_with_receipt(&root).is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
