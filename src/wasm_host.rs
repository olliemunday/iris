//! What the wasm build takes from its host page instead of the filesystem: the PROM image
//! (handed in as bytes, never embedded) and SCSI disk images (`host:N` paths), whose
//! reads and writes the page's JavaScript serves through the `iris_host` imports.
//! Compiled only for wasm targets.

use std::io;
use std::sync::Mutex;

use crate::block_node::{BlockNode, BlockStatus};

static PROM: Mutex<Option<Vec<u8>>> = Mutex::new(None);

/// Give the machine the PROM image to run (any form `prom_image::decode` takes).
pub fn set_prom(bytes: Vec<u8>) {
    *PROM.lock().unwrap() = Some(bytes);
}

/// The PROM handed in with [`set_prom`], if any.
pub fn prom() -> Option<Vec<u8>> {
    PROM.lock().unwrap().clone()
}

#[link(wasm_import_module = "iris_host")]
extern "C" {
    /// Capacity of host disk `id` in bytes (0 when there is none).
    fn disk_size(id: u32) -> u64;
    /// Read `len` bytes at `offset` into `ptr`. 0 on success.
    fn disk_read(id: u32, offset: u64, ptr: *mut u8, len: u32) -> i32;
    /// Write `len` bytes at `offset` from `ptr`. 0 on success.
    fn disk_write(id: u32, offset: u64, ptr: *const u8, len: u32) -> i32;
    /// Make written data durable. 0 on success.
    fn disk_flush(id: u32) -> i32;
}

/// The id in a `host:N` image path.
pub fn host_disk_id(path: &str) -> Option<u32> {
    path.strip_prefix("host:")?.parse().ok()
}

/// A disk the page serves.
pub struct HostDisk {
    id: u32,
    size: u64,
}

impl HostDisk {
    pub fn open(id: u32) -> io::Result<Self> {
        let size = unsafe { disk_size(id) };
        if size == 0 {
            return Err(io::Error::new(io::ErrorKind::NotFound, format!("host disk {id} is not attached")));
        }
        Ok(HostDisk { id, size })
    }

    fn check(&self, offset: u64, len: u64) -> io::Result<()> {
        if offset.checked_add(len).is_none_or(|end| end > self.size) {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "host disk access past the end"));
        }
        Ok(())
    }
}

fn status(rc: i32) -> io::Result<()> {
    if rc == 0 { Ok(()) } else { Err(io::Error::other(format!("host disk error {rc}"))) }
}

impl BlockNode for HostDisk {
    fn size(&self) -> u64 {
        self.size
    }

    fn read(&mut self, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        self.check(offset, buf.len() as u64)?;
        status(unsafe { disk_read(self.id, offset, buf.as_mut_ptr(), buf.len() as u32) })
    }

    fn write(&mut self, offset: u64, buf: &[u8]) -> io::Result<()> {
        self.check(offset, buf.len() as u64)?;
        status(unsafe { disk_write(self.id, offset, buf.as_ptr(), buf.len() as u32) })
    }

    fn flush(&mut self) -> io::Result<()> {
        status(unsafe { disk_flush(self.id) })
    }

    fn discard(&mut self, offset: u64, len: u64) -> io::Result<()> {
        self.check(offset, len)?;
        let zeros = vec![0u8; len as usize];
        self.write(offset, &zeros)
    }

    fn block_status(&self, offset: u64, len: u64) -> io::Result<BlockStatus> {
        self.check(offset, len)?;
        Ok(BlockStatus::data(len))
    }

    fn backing(&self) -> Option<&dyn BlockNode> {
        None
    }
}
