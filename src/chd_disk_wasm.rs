//! CHD support is native-only: `libchdman-rs` is a prebuilt C++ library. The browser build
//! keeps the same names so `block_node` and `scsi` compile, and every CHD open fails.

use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn unsupported() -> io::Error {
    io::Error::new(io::ErrorKind::Unsupported, "CHD images are not supported in the wasm build; use a raw image")
}

pub struct ChdFile;

impl ChdFile {
    pub fn sync(&self, _all: bool) -> io::Result<()> { Ok(()) }
    pub fn holds_map_entries(&self) -> bool { false }
}

pub struct ChdHd;

impl ChdHd {
    pub fn open(_path: &str, _cow: bool) -> io::Result<Self> { Err(unsupported()) }
    pub fn file(&self) -> Arc<ChdFile> { Arc::new(ChdFile) }
    pub fn pending_sync(&self) -> Option<(PathBuf, PathBuf)> { None }
    pub fn base_path(&self) -> &Path { Path::new("") }
    pub fn is_cow(&self) -> bool { false }
    pub fn overlay_paths(&self) -> Option<(PathBuf, PathBuf)> { None }
    pub fn diff_dirty(&self) -> bool { false }
    pub fn size(&self) -> u64 { 0 }
    pub fn sector_size(&self) -> u32 { 512 }
    pub fn read_blocks(&mut self, _lba: u64, _count: usize, _block_size: u64) -> io::Result<Vec<u8>> { Err(unsupported()) }
    pub fn write_sectors(&mut self, _lba: u64, _data: &[u8]) -> io::Result<()> { Err(unsupported()) }
}

pub struct ChdCd;

impl ChdCd {
    pub fn open(_path: &str) -> io::Result<Self> { Err(unsupported()) }
    pub fn size(&self) -> u64 { 0 }
    pub fn read_blocks(&mut self, _lba: u64, _count: usize, _block_size: u64) -> io::Result<Vec<u8>> { Err(unsupported()) }
    pub fn read_at(&mut self, _offset: u64, _buf: &mut [u8]) -> io::Result<()> { Err(unsupported()) }
}

pub fn flatten_diff(
    _base: &Path,
    _diff: &Path,
    _progress: &mut dyn FnMut(f32),
    _cancel: &dyn Fn() -> bool,
) -> io::Result<()> {
    Err(unsupported())
}

pub fn diff_path_for(parent: &Path) -> PathBuf {
    let mut s = parent.as_os_str().to_owned();
    s.push(".diff.chd");
    PathBuf::from(s)
}

pub fn is_chd(path: &str) -> bool {
    Path::new(path).extension().and_then(|e| e.to_str()).map(|e| e.eq_ignore_ascii_case("chd")).unwrap_or(false)
}

pub(crate) fn read_at(f: &File, buf: &mut [u8], offset: u64) -> io::Result<usize> {
    std::os::wasi::fs::FileExt::read_at(f, buf, offset)
}

pub(crate) fn write_all_at(f: &File, mut buf: &[u8], mut offset: u64) -> io::Result<()> {
    while !buf.is_empty() {
        let n = std::os::wasi::fs::FileExt::write_at(f, buf, offset)?;
        if n == 0 {
            return Err(io::ErrorKind::WriteZero.into());
        }
        buf = &buf[n..];
        offset += n as u64;
    }
    Ok(())
}

pub(crate) fn fsync_dir(_dir: Option<&Path>) -> io::Result<()> { Ok(()) }
