//! Generated, synchronous bridge for the host's C++17 header-name index
//! projection. Inputs are borrowed only for the duration of one call; the
//! result owns only physical indices. CXX generates and checks the transport.
#[cxx::bridge]
pub(crate) mod ffi {
    unsafe extern "C++" {
        include!("header_index_order.h");

        fn header_indices(bytes: &[u8], offsets: &[usize]) -> Result<Vec<usize>>;
    }
}
