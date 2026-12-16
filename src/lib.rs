//! Raw FFI bindings for GNU gettext's `libgettextpo`.
//!
//! The raw functions follow the ownership, lifetime, and callback rules in
//! `gettext-po.h`. For reading and updating individual header fields without
//! managing native allocations, use the safe [`header`] module.

// Bindgen preserves the C callback signatures and system-header aliases,
// including malloc's ABI-compatible c_ulong size on some targets.
#[allow(unknown_lints)]
#[allow(
    non_upper_case_globals,
    non_camel_case_types,
    non_snake_case,
    suspicious_runtime_symbol_definitions,
    clippy::type_complexity
)]
mod raw {
    include!(concat!(env!("OUT_DIR"), "/bindings.rs"));
}
pub use raw::*;

pub use po_file_read_v3 as po_file_read;
pub use po_file_write_v2 as po_file_write;
pub use po_message_check_format_v2 as po_message_check_format;

pub mod header;
