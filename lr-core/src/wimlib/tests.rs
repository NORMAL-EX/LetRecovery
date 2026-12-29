use super::*;

#[test]
fn apply_progress_callback_aborts_when_cancelled_even_without_progress_info() {
    let cancel = Arc::new(AtomicBool::new(true));
    let mut context = ProgressCtx {
        tx: None,
        last: 255,
        status_prefix: "test",
        cancel: Some(cancel),
    };
    let status = unsafe {
        progress_callback(
            progress_msg::EXTRACT_STREAMS,
            std::ptr::null(),
            &mut context as *mut ProgressCtx as *mut c_void,
        )
    };
    assert_eq!(status, WIMLIB_PROGRESS_STATUS_ABORT);
}

#[test]
fn verify_progress_callback_aborts_when_cancelled_even_without_progress_info() {
    let cancel = Arc::new(AtomicBool::new(true));
    let mut context = VerifyProgressCtx {
        cancel: Some(cancel),
    };
    let status = unsafe {
        verify_progress_callback(
            progress_msg::VERIFY_STREAMS,
            std::ptr::null(),
            &mut context as *mut VerifyProgressCtx as *mut c_void,
        )
    };
    assert_eq!(status, WIMLIB_PROGRESS_STATUS_ABORT);
}

#[test]
fn parallel_memory_budget_uses_quarter_of_current_availability() {
    assert_eq!(parallel_memory_budget_from_available(4 * 1024), 1024);
}

#[test]
fn parallel_memory_budget_never_reenables_library_auto_mode() {
    assert_eq!(parallel_memory_budget_from_available(0), 1);
}

#[test]
fn parallel_memory_budget_is_capped_at_two_gibibytes() {
    assert_eq!(
        parallel_memory_budget_from_available(128 * 1024 * 1024 * 1024),
        PARALLEL_MEMORY_LIMIT
    );
}

#[test]
fn constrained_memory_selects_the_documented_serial_path() {
    assert_eq!(
        parallel_decompression_policy_from_available(24, PARALLEL_MIN_AVAILABLE_MEMORY - 1),
        (1, (PARALLEL_MIN_AVAILABLE_MEMORY - 1) / 4)
    );
}

#[test]
fn sufficient_memory_keeps_the_detected_worker_count() {
    assert_eq!(
        parallel_decompression_policy_from_available(24, 8 * 1024 * 1024 * 1024),
        (24, PARALLEL_MEMORY_LIMIT)
    );
}

#[test]
fn native_paths_preserve_non_scalar_utf16_distinct_from_replacement_character() {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt};
    let units = [0x43, 0x3a, 0x5c, 0xd800, 0x5c, 0xfffd, 0x41];
    let path = OsString::from_wide(&units);
    assert_eq!(
        path_to_wide(Path::new(&path)),
        [units.as_slice(), &[0]].concat()
    );
}
