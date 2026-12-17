#[cxx::bridge]
pub(crate) mod ffi {
    unsafe extern "C++" {
        include!("header_index_order.h");

        fn header_indices(bytes: &[u8], offsets: &[usize]) -> Result<Vec<usize>>;
    }
}
