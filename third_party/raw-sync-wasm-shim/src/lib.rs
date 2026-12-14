//! Wasm stand-in for `raw_sync`: only what the Ultra64 dev board names. Nothing constructs an
//! `Event` (the shared-memory region it lives in cannot be created), so these never run.

pub enum Timeout {
    Infinite,
    Val(std::time::Duration),
}

pub mod events {
    use super::Timeout;
    use std::error::Error;

    #[derive(Clone, Copy)]
    pub enum EventState {
        Clear,
        Signaled,
    }

    pub trait EventImpl {
        fn wait(&self, timeout: Timeout) -> Result<(), Box<dyn Error>>;
        fn set(&self, state: EventState) -> Result<(), Box<dyn Error>>;
    }

    pub trait EventInit {
        /// # Safety
        /// As `raw_sync`.
        unsafe fn new(mem: *mut u8, auto_reset: bool) -> Result<(Box<dyn EventImpl>, usize), Box<dyn Error>>;
    }

    pub struct Event;

    impl EventInit for Event {
        unsafe fn new(_mem: *mut u8, _auto_reset: bool) -> Result<(Box<dyn EventImpl>, usize), Box<dyn Error>> {
            Err("events are not available in the wasm build".into())
        }
    }
}
