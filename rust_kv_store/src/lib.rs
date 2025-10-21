// src/lib.rs
use std::collections::HashMap;
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};
use std::panic;

/// 用于表示不同的错误状态。
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub enum Status {
    Ok = 0,
    NullArg = -1,
    InvalidUtf8 = -2,
    GetErrorNotFound = -3,
    Panic = -100,
}

static mut LAST_ERROR_CODE: Status = Status::Ok;

#[unsafe(no_mangle)]
pub extern "C" fn get_last_error() -> Status {
    unsafe { LAST_ERROR_CODE }
}

fn set_last_error(status: Status) {
    unsafe {
        LAST_ERROR_CODE = status;
    }
}

pub struct KeyValueStore {
    map: HashMap<String, String>,
}

#[link(name = "c")]
unsafe extern "C" {
    fn printf(format: *const c_char, ...) -> c_int;
}

fn log_to_c(message: &str) {
    let c_format = CString::new("[Rust KV_Store] %s\n").unwrap();
    let c_message = CString::new(message).unwrap();
    unsafe {
        printf(c_format.as_ptr(), c_message.as_ptr());
    }
}

pub fn test() {
    unsafe {
        printf(
            b"[Rust KV_Store] %s\n\0".as_ptr() as *const c_char,
            b"Hello, world!\0".as_ptr() as *const c_char,
        );
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn kv_store_create() -> *mut KeyValueStore {
    log_to_c("Calling kv_store_create");
    let store = KeyValueStore {
        map: HashMap::new(),
    };
    Box::into_raw(Box::new(store))
}

#[unsafe(no_mangle)]
pub extern "C" fn kv_store_destroy(store_ptr: *mut KeyValueStore) {
    panic::catch_unwind(|| {
        log_to_c("Calling kv_store_destroy");
        if store_ptr.is_null() {
            set_last_error(Status::NullArg);
            return;
        }
        set_last_error(Status::Ok);
    })
    .unwrap();
    unsafe {
        let _ = Box::from_raw(store_ptr);
    }
    log_to_c("Store destroyed");
}

unsafe fn ptr_to_store_mut<'a>(store_ptr: *mut KeyValueStore) -> Option<&'a mut KeyValueStore> {
    if store_ptr.is_null() {
        set_last_error(Status::NullArg);
        return None;
    }
    unsafe { Some(&mut *store_ptr) }
}

unsafe fn c_char_to_str<'a>(s_ptr: *const c_char) -> Option<&'a str> {
    if s_ptr.is_null() {
        set_last_error(Status::NullArg);
        return None;
    }
    unsafe {
        let c_str = CStr::from_ptr(s_ptr);
        match c_str.to_str() {
            Ok(str_slice) => Some(str_slice),
            Err(_) => {
                set_last_error(Status::InvalidUtf8);
                None
            }
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn kv_store_put(
    store_ptr: *mut KeyValueStore,
    key_ptr: *const c_char,
    value_ptr: *const c_char,
) -> Status {
    let result = panic::catch_unwind(|| {
        unsafe {
            let store = match ptr_to_store_mut(store_ptr) {
                Some(s) => s,
                None => return Status::NullArg, // 错误码已在辅助函数中设置
            };

            let key = match c_char_to_str(key_ptr) {
                Some(s) => s,
                None => return Status::NullArg, // 错误码已设置
            };

            let value = match c_char_to_str(value_ptr) {
                Some(s) => s,
                None => return Status::NullArg, // 错误码已设置
            };

            store.map.insert(key.to_string(), value.to_string());

            log_to_c("kv_store_put() successful");
            Status::Ok
        }
    });

    let final_status = match result {
        Ok(status) => status, // 内部逻辑返回的 Status
        Err(_) => {
            log_to_c("FATAL: Panic occurred during kv_store_put");
            Status::Panic // 发生了 Panic
        }
    };

    // 8. 设置全局错误码并返回
    set_last_error(final_status);
    final_status
}

#[unsafe(no_mangle)]
pub extern "C" fn kv_store_get(
    store_ptr: *mut KeyValueStore,
    key_ptr: *const c_char,
) -> *mut c_char {
    let result = panic::catch_unwind(|| {
        unsafe {
            let store = match ptr_to_store_mut(store_ptr) {
                Some(s) => s,
                None => return std::ptr::null_mut(), // 返回 NULL
            };

            let key = match c_char_to_str(key_ptr) {
                Some(s) => s,
                None => return std::ptr::null_mut(),
            };

            match store.map.get(key) {
                Some(value_str) => {
                    let c_string = match CString::new(value_str.as_str()) {
                        Ok(s) => s,
                        Err(_) => {
                            set_last_error(Status::InvalidUtf8);
                            return std::ptr::null_mut();
                        }
                    };

                    c_string.into_raw()
                }
                None => {
                    // 未找到
                    set_last_error(Status::GetErrorNotFound);
                    std::ptr::null_mut()
                }
            }
        }
    });

    match result {
        Ok(ptr) => ptr, // 返回 `*mut c_char` 或 `NULL`
        Err(_) => {
            log_to_c("FATAL: Panic occurred during kv_store_get");
            set_last_error(Status::Panic);
            std::ptr::null_mut()
        }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn kv_store_free_string(s_ptr: *mut c_char) {
    let result = panic::catch_unwind(|| {
        if s_ptr.is_null() {
            return;
        }

        unsafe {
            let _ = CString::from_raw(s_ptr);
        }
    });

    if result.is_err() {
        log_to_c("FATAL: Panic occurred during kv_store_free_string");
    }
}
