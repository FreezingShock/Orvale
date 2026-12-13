//! A test fault, for checking the crash reporter on a real machine. `TERRANE_TEST_PANIC` is read once, and the fault
//! fires once, when the window first settles after the world loads.
//!
//! - `TERRANE_TEST_PANIC=1` (or `panic`): panics on the main thread.
//! - `TERRANE_TEST_PANIC=device_lost`: destroys the GPU device, then makes a call on it. The call takes the path a real
//!   GPU loss takes: wgpu reports the error through its error handler, which panics, and the panic hook records it.
//!
//! Unset (the default) does nothing.

/// Fire the fault named by `TERRANE_TEST_PANIC`, if any.
pub fn fire(device: &wgpu::Device) {
    let Ok(kind) = std::env::var("TERRANE_TEST_PANIC") else {
        return;
    };
    match kind.as_str() {
        "device_lost" => {
            device.destroy();
            let _ = device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("test fault"),
                size: 16,
                usage: wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            // Give a deferred error report time to arrive, then fall back to a plain panic that says what happened.
            std::thread::sleep(std::time::Duration::from_millis(500));
            panic!("TERRANE_TEST_PANIC=device_lost: the device was destroyed but wgpu reported no error");
        }
        "" | "0" => {}
        _ => panic!("TERRANE_TEST_PANIC: test panic after the world loaded"),
    }
}
