//! Wasm stand-in for `shared_memory`: there is no cross-process shared memory in a browser,
//! so creating a region always fails (the Ultra64 dev board needs it and is unavailable).

#[derive(Debug)]
pub struct ShmemError;

impl std::fmt::Display for ShmemError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "shared memory is not available in the wasm build")
    }
}
impl std::error::Error for ShmemError {}

#[derive(Default)]
pub struct ShmemConf;

impl ShmemConf {
    pub fn new() -> Self { Self }
    pub fn os_id(self, _id: &str) -> Self { self }
    pub fn size(self, _size: usize) -> Self { self }
    pub fn create(self) -> Result<Shmem, ShmemError> { Err(ShmemError) }
}

pub struct Shmem;

impl Shmem {
    pub fn as_ptr(&self) -> *mut u8 { std::ptr::null_mut() }
}
