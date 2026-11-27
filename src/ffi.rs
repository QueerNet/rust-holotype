use std::ffi::{CStr, CString};
use std::os::raw::c_char;

use crate::external::greet::greet;

#[unsafe(no_mangle)]
pub extern "C" fn holotype_greet(name: *const c_char) -> *mut c_char {
    CString::new(greet(unsafe { CStr::from_ptr(name) }.to_str().unwrap()))
        .unwrap()
        .into_raw()
}
