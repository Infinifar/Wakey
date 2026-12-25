//! In-process interface for Swift. No extra daemon, IPC socket or shell.
mod engine;
#[cfg(test)]
mod tests;

use engine::Engine;
use serde_json::json;
use std::{
    cell::RefCell,
    ffi::{CStr, CString, c_char},
    sync::{LazyLock, Mutex},
};

static APP: LazyLock<Mutex<Engine>> = LazyLock::new(Default::default);
thread_local! {
    static REPLY: RefCell<CString> = RefCell::default();
}

fn dispatch(request: &CStr) -> anyhow::Result<serde_json::Value> {
    let command = serde_json::from_slice(request.to_bytes())?;
    APP.lock()
        .map_err(|_| anyhow::anyhow!("Restart Wakey"))?
        .handle(command)
}

/// # Safety
/// `input` must point to a valid NUL-terminated string for this call.
/// The result is borrowed until the thread exits or its next call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wakey_request(input: *const c_char) -> *const c_char {
    std::panic::catch_unwind(|| {
        // SAFETY: the only caller passes a Swift String.withCString buffer.
        let result = dispatch(unsafe { CStr::from_ptr(input) })
            .unwrap_or_else(|error| json!({"error": format!("{error:#}")}));
        REPLY.with(|slot| {
            let mut slot = slot.borrow_mut();
            *slot = CString::new(result.to_string()).expect("JSON escapes NULs");
            slot.as_ptr()
        })
    })
    .unwrap_or(c"{\"error\":\"Restart Wakey\"}".as_ptr())
}
