//! No camera in the browser build: the capture thread idles until it is told to stop.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use parking_lot::Mutex;

use super::Shared;

pub(super) fn capture_loop(_shared: Arc<Mutex<Shared>>, _frame_w: u32, _frame_h: u32,
                            _camera_index: u32, running: Arc<AtomicBool>) {
    while running.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(100));
    }
}
