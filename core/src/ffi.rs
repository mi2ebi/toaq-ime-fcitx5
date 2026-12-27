use std::ffi::{CString, c_char};

use crate::composer::Composer;

#[unsafe(no_mangle)]
pub extern "C" fn toaq_new() -> *mut Composer { Box::into_raw(Box::default()) }

/// # Safety
/// `ptr` must come from `toaq_new` and not have been freed already.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn toaq_free(ptr: *mut Composer) { drop(unsafe { Box::from_raw(ptr) }); }

/// # Safety
/// `ptr` must come from `toaq_new` and not have been freed already.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn toaq_preedit(ptr: *mut Composer) -> *mut c_char {
    let composer = unsafe { &mut *ptr };
    CString::new(composer.preedit()).unwrap_or_default().into_raw()
}

/// # Safety
/// `ptr` must come from `toaq_new` and not have been freed already.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn toaq_flush(ptr: *mut Composer) -> *mut c_char {
    let composer = unsafe { &mut *ptr };
    CString::new(composer.flush()).unwrap_or_default().into_raw()
}

/// # Safety
/// `ptr` must come from `toaq_preedit` or `toaq_flush` and not have been freed
/// already.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn toaq_string_free(ptr: *mut c_char) {
    drop(unsafe { CString::from_raw(ptr) });
}

#[repr(C)]
pub struct ToaqFeed {
    pub consumed: bool,
    pub committed: *mut c_char,
}

/// # Safety
/// `ptr` must come from `toaq_new` and not have been freed already.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn toaq_backspace(ptr: *mut Composer) -> bool {
    unsafe { &mut *ptr }.backspace()
}

/// # Safety
/// `ptr` must come from `toaq_new` and not have been freed already.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn toaq_feed(ptr: *mut Composer, key: u32) -> ToaqFeed {
    let Some(c) = char::from_u32(key) else {
        return ToaqFeed { consumed: false, committed: CString::default().into_raw() };
    };
    let (consumed, committed) = unsafe { &mut *ptr }.feed(c);
    ToaqFeed { consumed, committed: CString::new(committed).unwrap_or_default().into_raw() }
}
