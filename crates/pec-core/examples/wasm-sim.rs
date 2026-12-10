mod shared;

use std::sync::OnceLock;

fn simulation() -> &'static str {
    static CSV: OnceLock<String> = OnceLock::new();
    CSV.get_or_init(shared::simulate)
}

#[no_mangle]
pub extern "C" fn simulation_ptr() -> *const u8 {
    simulation().as_ptr()
}

#[no_mangle]
pub extern "C" fn simulation_len() -> usize {
    simulation().len()
}
