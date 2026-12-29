//! One isolated WebAssembly instance per analysis. No filesystem or network imports.
#[path = "../src/analysis/mod.rs"]
mod analysis;

use std::cell::RefCell;
thread_local! {
    // Keep the input aligned for JS Float32Array views. Wasm is little endian.
    static PCM: RefCell<Vec<f32>> = const {RefCell::new(Vec::new())};
    static OUTPUT: RefCell<Vec<u8>> = const {RefCell::new(Vec::new())};
}

#[no_mangle]
pub extern "C" fn reserve(frames: usize) -> *mut f32 {
    if !(3 * analysis::RATE..=analysis::MAX_SECONDS * analysis::RATE).contains(&frames) {
        return std::ptr::null_mut();
    }
    PCM.with_borrow_mut(|buf| {
        buf.resize(frames * 2, 0.);
        buf.as_mut_ptr()
    })
}

fn chart_for(input: &[f32]) -> anyhow::Result<Vec<u8>> {
    // All initialized f32 bit patterns are valid bytes. The slice is borrowed
    // only for this synchronous call, before control returns to the worker.
    let raw = unsafe {
        std::slice::from_raw_parts(input.as_ptr().cast::<u8>(), std::mem::size_of_val(input))
    };
    #[cfg(target_arch = "wasm32")]
    extern "C" {
        fn progress(percent: usize);
    }
    #[cfg(not(target_arch = "wasm32"))]
    unsafe fn progress(_: usize) {}
    // The worker supplies a synchronous callback that only posts a number.
    let chart = analysis::analyze_with_progress(raw, |v| unsafe { progress(v) })?;
    let (clip, preview) = analysis::preview(&chart, None)?;
    Ok(serde_json::to_vec(&(chart, clip, preview))?)
}

#[no_mangle]
pub extern "C" fn analyze() -> *const u8 {
    let result = PCM.with_borrow_mut(|p| chart_for(&std::mem::take(p)));
    OUTPUT.with_borrow_mut(|out| {
        *out = result.unwrap_or_else(|e| serde_json::to_vec(&e.to_string()).unwrap());
        out.as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn result_len() -> usize {
    OUTPUT.with_borrow(Vec::len)
}
