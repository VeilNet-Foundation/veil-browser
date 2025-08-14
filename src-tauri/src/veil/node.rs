use std::ffi::{CString, CStr};
use std::os::raw::c_char;

#[link(name = "veil")]
extern "C" {
    fn StartVeilNode();
    fn ResolveVeilAddress(domain: *const c_char) -> *mut c_char;
}

pub fn start_node() {
    unsafe {
        StartVeilNode();
    }
}

pub fn resolve(domain: &str) -> Option<String> {
    let c_domain = CString::new(domain).unwrap();
    let c_result = unsafe { ResolveVeilAddress(c_domain.as_ptr()) };
    if c_result.is_null() {
        None
    } else {
        let rust_string = unsafe { CStr::from_ptr(c_result) }.to_str().ok().map(|s| s.to_owned());
        libc::free(c_result as *mut libc::c_void); // освобождаем память
        rust_string
    }
}