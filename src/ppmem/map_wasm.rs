//! WebAssembly backend for ppmem's virtual-memory primitives.
//!
//! A wasm module has one linear memory and no `mmap`, so there is no way to alias a
//! page at two addresses or to reserve address space. What survives:
//!
//! - `SharedMem` is a plain zeroed heap block.
//! - `AddrSpace::reserve` only succeeds for small sizes, and a reservation owns nothing
//!   until one `map(0, len, mem, 0)` of a whole `SharedMem`, which makes the reservation
//!   point at that block (this is all `PpMemory` needs for its own direct pointer).
//! - The 4 GB window, the cached views and everything else that needs real aliasing
//!   fail to reserve. `Physical` then runs on the bus path only, which it supports.

use super::Prot;
use std::alloc::{alloc_zeroed, dealloc, Layout};
use std::io;
use std::sync::atomic::{AtomicPtr, Ordering};

const ALIGN: usize = 4096;

pub struct SharedMem {
    ptr: *mut u8,
    len: usize,
}

unsafe impl Send for SharedMem {}
unsafe impl Sync for SharedMem {}

impl SharedMem {
    pub fn new(len: usize) -> io::Result<Self> {
        assert!(len > 0, "ppmem: SharedMem::new with zero length");
        let layout = Layout::from_size_align(len, ALIGN).map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
        let ptr = unsafe { alloc_zeroed(layout) };
        if ptr.is_null() {
            return Err(io::Error::new(io::ErrorKind::OutOfMemory, format!("ppmem: cannot allocate {len} bytes")));
        }
        Ok(Self { ptr, len })
    }

    pub fn len(&self) -> usize {
        self.len
    }

    /// No hole punching in wasm: the caller writes zeroes.
    pub fn discard(&self) -> bool {
        false
    }

    pub(super) fn host_ptr(&self) -> *mut u8 {
        self.ptr
    }
}

impl Drop for SharedMem {
    fn drop(&mut self) {
        unsafe { dealloc(self.ptr, Layout::from_size_align_unchecked(self.len, ALIGN)) };
    }
}

/// Largest reservation granted: anything bigger is a window the module cannot have.
const MAX_RESERVE: usize = 1 << 30;

pub struct AddrSpace {
    base: AtomicPtr<u8>,
    size: usize,
}

unsafe impl Send for AddrSpace {}
unsafe impl Sync for AddrSpace {}

fn unsupported(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::Unsupported, format!("ppmem: {what}: not available in the wasm build"))
}

impl AddrSpace {
    pub fn reserve(size: usize) -> io::Result<Self> {
        if size > MAX_RESERVE {
            return Err(unsupported("address-space reservation"));
        }
        Ok(Self { base: AtomicPtr::new(std::ptr::null_mut()), size })
    }

    pub fn base(&self) -> *mut u8 {
        self.base.load(Ordering::Acquire)
    }

    pub fn size(&self) -> usize {
        self.size
    }

    /// Only the whole-object identity mapping is supported.
    ///
    /// # Safety
    /// As the Unix backend.
    pub unsafe fn map(&self, at: usize, len: usize, mem: &SharedMem, offset: u64, _prot: Prot) -> io::Result<()> {
        if at == 0 && offset == 0 && len == mem.len() && self.base().is_null() {
            self.base.store(mem.host_ptr(), Ordering::Release);
            Ok(())
        } else {
            Err(unsupported("aliased mapping"))
        }
    }

    pub unsafe fn unmap(&self, _at: usize, _len: usize) -> io::Result<()> {
        Err(unsupported("unmap"))
    }

    pub unsafe fn scrub(&self, _at: usize, _len: usize) -> io::Result<()> {
        Err(unsupported("scrub"))
    }
}

pub fn granularity() -> usize {
    ALIGN
}
