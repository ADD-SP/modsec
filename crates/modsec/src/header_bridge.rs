//! Generated, synchronous bridge for the host's C++17 header-name index
//! projection. Inputs are borrowed only during the call. Rust initializes and
//! owns the output allocation before transferring it; the result owns indices
//! only. Native exceptions are contained as an explicit unavailable status.
#[cxx::bridge]
pub(crate) mod ffi {
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum HeaderOrderStatus {
        Ready,
        Unavailable,
    }

    struct HeaderOrder {
        status: HeaderOrderStatus,
        indices: Vec<usize>,
    }

    unsafe extern "C++" {
        include!("header_index_order.h");

        // SAFETY: CXX-generated declaration uses borrowed slices for the
        // synchronous call; native code retains neither slice and returns the
        // Rust-owned initialized vector by value.
        fn header_indices(bytes: &[u8], offsets: &[usize], indices: Vec<usize>) -> HeaderOrder;
    }
}

/// Decode an owned bridge result, keeping a valid empty projection distinct
/// from unavailable native projection. The boundary validates result length
/// and the uniqueness of each physical index before consumers use it.
pub(crate) fn decode_order(result: ffi::HeaderOrder, count: usize) -> Option<Vec<usize>> {
    if result.status != ffi::HeaderOrderStatus::Ready || result.indices.len() != count {
        return None;
    }
    let mut seen = vec![false; count];
    for &index in &result.indices {
        let slot = seen.get_mut(index)?;
        if *slot {
            return None;
        }
        *slot = true;
    }
    Some(result.indices)
}

#[cfg(test)]
mod tests {
    use super::ffi::{HeaderOrder, HeaderOrderStatus};

    #[test]
    fn decodes_owned_ready_empty_and_unavailable_results() {
        assert_eq!(
            super::decode_order(
                HeaderOrder {
                    status: HeaderOrderStatus::Ready,
                    indices: vec![]
                },
                0
            ),
            Some(vec![])
        );
        assert_eq!(
            super::decode_order(
                HeaderOrder {
                    status: HeaderOrderStatus::Unavailable,
                    indices: vec![]
                },
                0
            ),
            None
        );
        assert_eq!(
            super::decode_order(
                HeaderOrder {
                    status: HeaderOrderStatus::Ready,
                    indices: vec![1, 0]
                },
                2
            ),
            Some(vec![1, 0])
        );
    }
}
