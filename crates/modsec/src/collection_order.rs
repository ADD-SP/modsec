//! Safe, byte-oriented model for the project's selected GNU collection-order policy.
//!
//! This is an independently written Rust policy model; it is not a C++ ABI
//! guarantee. The reference policy is GNU libstdc++ 14.2, 64-bit observations.
//! Names are ASCII-folded and indexed without moving the caller's occurrences.
//!
//! Each physical occurrence owns exactly one link pair. `bucket_first` points
//! at the first node in each contiguous bucket run; `equal_first` points at
//! the newest node in each contiguous ASCII-equivalent run. Insertion and
//! rehash preserve those runs, while the maps only locate insertion points and
//! never determine output order. `walk` checks that the final chain is a
//! complete, in-range traversal before it is reversed for the selected policy.
//! With B total key bytes and n occurrences, key/map operations cost
//! O((B + n) log(n + 1)) including key comparisons, and storage is O(B + n).
use std::collections::BTreeMap;

const BUCKETS: &[u64] = &[
    11,
    23,
    47,
    97,
    199,
    409,
    823,
    1741,
    3739,
    7517,
    15173,
    30727,
    62233,
    126271,
    256279,
    520241,
    1056323,
    2144977,
    4355707,
    8844859,
    17961079,
    36473443,
    74066549,
    150406843,
    305431229,
    620239453,
    1259520799,
    2557710269,
    6442450933,
    17179869143,
    34359738337,
    68719476731,
    206158430123,
    412316860387,
    1099511627689,
    2199023255531,
    4398046511093,
    13194139533241,
    26388279066581,
    52776558133177,
    105553116266399,
    211106232532861,
    562949953421231,
    1125899906842597,
    4503599627370449,
    18014398509481951,
    36028797018963913,
    72057594037927931,
    288230376151711717,
    1152921504606846883,
];

#[derive(Clone, Copy, Default)]
struct Link {
    prev: Option<usize>,
    next: Option<usize>,
}

fn folded(key: &[u8]) -> Vec<u8> {
    key.iter()
        .map(|b| if b.is_ascii_uppercase() { b + 32 } else { *b })
        .collect()
}

/// Return a permutation of physical occurrences in the selected dictionary order.
/// Empty input is valid and remains distinct from an unavailable projection.
pub(crate) fn indices(names: &[&[u8]]) -> Option<Vec<usize>> {
    let n = names.len();
    checked_total_length(names.iter().map(|name| name.len()))?;
    let mut links = vec![Link::default(); n];
    let mut hashes = Vec::with_capacity(n);
    let mut bucket_first: BTreeMap<u64, usize> = BTreeMap::new();
    let mut equal_first: BTreeMap<Vec<u8>, usize> = BTreeMap::new();
    let (mut head, mut tail): (Option<usize>, Option<usize>) = (None, None);
    let mut bucket_count = 11u64;
    let mut growth = 0usize;

    for (i, name) in names.iter().enumerate() {
        let key = folded(name);
        let hash = name.iter().fold(0u64, |sum, b| {
            sum.wrapping_add(if b.is_ascii_uppercase() {
                u64::from(b + 32)
            } else {
                u64::from(*b)
            })
        });
        hashes.push(hash);
        if u64::try_from(i).ok()? >= bucket_count {
            growth += 1;
            bucket_count = *BUCKETS.get(growth)?;
            let old: Vec<usize> = walk(head, &links, i)?;
            head = None;
            tail = None;
            bucket_first.clear();
            let mut old_prev: Option<usize> = None;
            for &at in &old {
                let b = bucket(hashes[at], bucket_count)?;
                links[at] = Link::default();
                if let Some(prev) = old_prev.filter(|p| bucket(hashes[*p], bucket_count) == Some(b))
                {
                    let next = links[prev].next;
                    links[at] = Link {
                        prev: Some(prev),
                        next,
                    };
                    links[prev].next = Some(at);
                    if let Some(next) = next {
                        links[next].prev = Some(at);
                    } else {
                        tail = Some(at);
                    }
                } else {
                    let before = bucket_first.get(&b).copied().or(head);
                    insert_before(at, before, &mut head, &mut tail, &mut links);
                    bucket_first.insert(b, at);
                }
                old_prev = Some(at);
            }
        }
        let b = bucket(hash, bucket_count)?;
        let old_bucket_first = bucket_first.get(&b).copied();
        let before = equal_first.get(&key).copied().or(old_bucket_first).or(head);
        insert_before(i, before, &mut head, &mut tail, &mut links);
        if old_bucket_first.is_none() || before == old_bucket_first {
            bucket_first.insert(b, i);
        }
        equal_first.insert(key, i);
    }
    let mut order = walk(head, &links, n)?;
    order.reverse();
    Some(order)
}

fn bucket(hash: u64, count: u64) -> Option<u64> {
    (count != 0).then_some(hash % count)
}

fn checked_total_length(lengths: impl IntoIterator<Item = usize>) -> Option<usize> {
    lengths.into_iter().try_fold(0usize, usize::checked_add)
}

fn insert_before(
    i: usize,
    before: Option<usize>,
    head: &mut Option<usize>,
    tail: &mut Option<usize>,
    links: &mut [Link],
) {
    if let Some(next) = before {
        let prev = links[next].prev;
        links[i] = Link {
            prev,
            next: Some(next),
        };
        links[next].prev = Some(i);
        if let Some(prev) = prev {
            links[prev].next = Some(i);
        } else {
            *head = Some(i);
        }
    } else {
        links[i].prev = *tail;
        if let Some(prev) = *tail {
            links[prev].next = Some(i);
        } else {
            *head = Some(i);
        }
        *tail = Some(i);
    }
}

fn walk(head: Option<usize>, links: &[Link], count: usize) -> Option<Vec<usize>> {
    let mut output = Vec::with_capacity(count);
    let mut next = head;
    while let Some(i) = next {
        if output.len() >= count {
            return None;
        }
        output.push(i);
        next = links.get(i)?.next;
    }
    (output.len() == count).then_some(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn permutation_and_byte_case_are_preserved() {
        let input: [&[u8]; 5] = [b"Fruit", b"pear", b"fruit", b"Pear", b"\xff\0"];
        let out = indices(&input).expect("bounded test input");
        let mut sorted = out.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, [0, 1, 2, 3, 4]);
        assert_eq!(indices(&[]), Some(vec![]));
        assert_eq!(indices(&[b"".as_slice()]), Some(vec![0]));
    }

    #[test]
    fn growth_boundaries_and_additive_hash_collisions_keep_physical_identity() {
        for count in [10, 11, 12, 22, 23, 24, 46, 47, 48] {
            let names: Vec<Vec<u8>> = (0..count)
                .map(|i| format!("label-{i:04}").into_bytes())
                .collect();
            let borrowed: Vec<&[u8]> = names.iter().map(Vec::as_slice).collect();
            let result = indices(&borrowed).expect("supported reference bucket growth");
            let mut sorted = result.clone();
            sorted.sort_unstable();
            assert_eq!(sorted, (0..count).collect::<Vec<_>>());
        }

        // Same additive hash and same bucket, but not equivalent names. Map
        // lookups, rather than collision-chain scans, bound this workload.
        let colliding: Vec<Vec<u8>> = (0..4096)
            .map(|i| format!("a{:04}b", i).into_bytes())
            .collect();
        let borrowed: Vec<&[u8]> = colliding.iter().map(Vec::as_slice).collect();
        let result = indices(&borrowed).expect("large collision fixture");
        assert_eq!(result.len(), colliding.len());
        let mut sorted = result;
        sorted.sort_unstable();
        assert_eq!(sorted, (0..colliding.len()).collect::<Vec<_>>());
    }

    #[test]
    fn insertion_before_bucket_head_updates_the_group_boundary() {
        let interleaved = [b"a".as_slice(), b"l", b"w"];
        assert_eq!(indices(&interleaved), Some(vec![0, 1, 2]));

        let apple = [b"apple".as_slice(), b"paple", b"pleap"];
        assert_eq!(indices(&apple), Some(vec![0, 1, 2]));
    }

    #[test]
    fn duplicate_hash_collisions_preserve_each_physical_occurrence() {
        let cases: &[(&[&[u8]], &[usize])] = &[
            (&[b"apple", b"paple", b"APPLE", b"pleap"], &[0, 2, 1, 3]),
            (&[b"apple", b"paple", b"PAPLE", b"pleap"], &[0, 1, 2, 3]),
            (&[b"a", b"l", b"A", b"w"], &[0, 2, 1, 3]),
            (&[b"a", b"l", b"L", b"w"], &[0, 1, 2, 3]),
        ];
        for (names, expected) in cases {
            assert_eq!(indices(names), Some(expected.to_vec()), "{names:?}");
        }
    }

    #[test]
    fn aggregate_byte_length_overflow_is_unavailable() {
        assert_eq!(checked_total_length([usize::MAX, 1]), None);
        assert_eq!(checked_total_length([usize::MAX, 0]), Some(usize::MAX));
    }
}
