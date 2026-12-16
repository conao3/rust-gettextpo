//! Read and update fields in the decoded `msgstr` text of a PO header.
//!
//! These helpers take and return C strings rather than assuming the catalog
//! uses UTF-8. The returned value is owned by Rust and does not borrow either
//! input.
//!
//! ```
//! use gettextpo::header::{field, set_field};
//!
//! let header = c"Language: fr\nContent-Type: text/plain; charset=UTF-8\n";
//! let updated = set_field(header, c"Language", c"es");
//! assert_eq!(field(&updated, c"Language").as_deref(), Some(c"es"));
//! ```

use std::{
    ffi::{c_char, CStr, CString},
    ptr::NonNull,
};

/// Return a copy of a field's value, or `None` if it is absent.
///
/// Pass the field name without its trailing colon. An existing, empty
/// field returns an empty C string, not `None`.
pub fn field(header: &CStr, name: &CStr) -> Option<CString> {
    // SAFETY: Both arguments are live, NUL-terminated strings. The function
    // returns null or transfers a freshly allocated string to the caller.
    NonNull::new(unsafe { crate::po_header_field(header.as_ptr(), name.as_ptr()) })
        .map(|ptr| NativeString(ptr).to_owned())
}

/// Return a copy of the header with the named field added or replaced.
///
/// Pass the field name without its trailing colon. This does not validate
/// PO header semantics or change the original header.
///
/// # Panics
///
/// Panics if libgettextpo violates its contract by returning a null pointer.
pub fn set_field(header: &CStr, name: &CStr, value: &CStr) -> CString {
    // SAFETY: All three arguments are live, NUL-terminated strings. The
    // function transfers a freshly allocated string to the caller.
    let ptr = unsafe { crate::po_header_set_field(header.as_ptr(), name.as_ptr(), value.as_ptr()) };
    NativeString(NonNull::new(ptr).expect("libgettextpo returned a null header")).to_owned()
}

// Owns a fresh, malloc-allocated, NUL-terminated result from libgettextpo.
struct NativeString(NonNull<c_char>);

impl NativeString {
    fn to_owned(&self) -> CString {
        // SAFETY: The allocation is a live C string until this owner drops.
        unsafe { CStr::from_ptr(self.0.as_ptr()) }.to_owned()
    }
}

impl Drop for NativeString {
    fn drop(&mut self) {
        // SAFETY: The native function transferred this allocation to us.
        unsafe { libc::free(self.0.as_ptr().cast()) };
    }
}
