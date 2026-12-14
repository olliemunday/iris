//! Flat physical address decode table for the WebAssembly build.
//!
//! Same interface as `devmap.rs` (see there for what the table is for), minus the host-MMU
//! tricks: wasm has no sparse reservations or fault handler, so the table is one 32-bit
//! space of 4 KB slots (16 MB) allocated up front and filled by `set_default`. Addresses above
//! 4 GB wrap into it, which is right for the Indy and Indigo2 (everything they decode is below
//! 4 GB) and wrong for the 40-bit machines, which this build does not offer.
//!
//! Entries are 16-byte fat pointers written in place, not swapped in whole as in `devmap.rs`:
//! a remap (MEMCFG) that races a DMA thread's lookup could in theory tear one. The remaps
//! happen on the CPU thread at boot.

use crate::traits::BusDevice;
use std::cell::UnsafeCell;
use std::io;
use std::mem::MaybeUninit;

pub type Entry = *const dyn BusDevice;

pub const PHYS_BITS: u32 = 32;
pub const PHYS_MASK: u64 = (1 << PHYS_BITS) - 1;
pub const SLOT_SHIFT: u32 = 12;
pub const SLOTS: u64 = 1 << (PHYS_BITS - SLOT_SHIFT);

#[inline]
fn same(a: Entry, b: Entry) -> bool {
    // SAFETY: a fat pointer is two words; comparing both compares data and vtable.
    unsafe { std::mem::transmute::<Entry, [usize; 2]>(a) == std::mem::transmute::<Entry, [usize; 2]>(b) }
}

pub fn entry_eq(a: Entry, b: Entry) -> bool {
    same(a, b)
}

#[derive(Clone, Copy, Debug)]
pub struct Run {
    pub start: u64,
    pub end: u64,
    pub dev: Option<Entry>,
}

#[derive(Clone, Debug, Default)]
pub struct MapStats {
    pub page_bytes: usize,
    pub pages: usize,
    pub unmapped: usize,
    pub shared: usize,
    pub lazy: usize,
    pub private: usize,
    pub const_pages: usize,
    pub pool_pages: usize,
    pub pool_free: usize,
    pub faults: u64,
    pub first_faults: Vec<u64>,
}

impl MapStats {
    pub fn in_use_bytes(&self) -> usize {
        self.pages * self.page_bytes
    }
}

pub struct SparseDeviceMap {
    table: UnsafeCell<Box<[MaybeUninit<Entry>]>>,
    ready: std::sync::atomic::AtomicBool,
}

unsafe impl Send for SparseDeviceMap {}
unsafe impl Sync for SparseDeviceMap {}

impl SparseDeviceMap {
    pub fn new() -> io::Result<Self> {
        let mut v: Vec<MaybeUninit<Entry>> = Vec::new();
        v.try_reserve_exact(SLOTS as usize).map_err(|e| io::Error::new(io::ErrorKind::OutOfMemory, e))?;
        // SAFETY: MaybeUninit needs no initialisation; `set_default` fills every slot before use.
        unsafe { v.set_len(SLOTS as usize) };
        Ok(Self {
            table: UnsafeCell::new(v.into_boxed_slice()),
            ready: std::sync::atomic::AtomicBool::new(false),
        })
    }

    #[inline]
    pub fn base(&self) -> *const Entry {
        unsafe { (*self.table.get()).as_ptr() as *const Entry }
    }

    pub fn page_slots(&self) -> u64 {
        4096
    }

    fn slot_ptr(&self, i: u64) -> *mut Entry {
        unsafe { ((*self.table.get()).as_mut_ptr() as *mut Entry).add(i as usize) }
    }

    pub fn set_default(&self, dev: Entry) -> io::Result<()> {
        if !self.ready.swap(true, std::sync::atomic::Ordering::AcqRel) {
            // First call: every slot has to hold something readable.
            for i in 0..SLOTS {
                unsafe { self.slot_ptr(i).write(dev) };
            }
        }
        Ok(())
    }

    pub fn fill(&self, first: u64, count: u64, dev: Entry) -> io::Result<()> {
        let end = first.saturating_add(count).min(SLOTS);
        let mut s = first;
        while s < end {
            unsafe { self.slot_ptr(s).write(dev) };
            s += 1;
        }
        Ok(())
    }

    pub fn fill_bytes(&self, start: u64, end: u64, dev: Entry) -> io::Result<()> {
        assert!(end > start, "devmap: empty range {start:#x}..{end:#x}");
        let first = start >> SLOT_SHIFT;
        let last = (end - 1) >> SLOT_SHIFT;
        self.fill(first, last - first + 1, dev)
    }

    pub fn is_mapped(&self, slot: u64) -> bool {
        self.ready.load(std::sync::atomic::Ordering::Acquire) && slot < SLOTS
    }

    pub fn get(&self, slot: u64) -> Option<Entry> {
        if self.is_mapped(slot) { Some(unsafe { *self.slot_ptr(slot) }) } else { None }
    }

    pub fn all_are(&self, first: u64, count: u64, dev: Entry) -> bool {
        let end = first.saturating_add(count);
        if end > SLOTS || !self.ready.load(std::sync::atomic::Ordering::Acquire) {
            return false;
        }
        (first..end).all(|s| same(unsafe { *self.slot_ptr(s) }, dev))
    }

    pub fn runs(&self) -> Vec<Run> {
        let mut out: Vec<Run> = Vec::new();
        if !self.ready.load(std::sync::atomic::Ordering::Acquire) {
            return out;
        }
        let mut start = 0u64;
        let mut cur = unsafe { *self.slot_ptr(0) };
        for s in 1..SLOTS {
            let e = unsafe { *self.slot_ptr(s) };
            if !same(e, cur) {
                out.push(Run { start, end: s, dev: Some(cur) });
                start = s;
                cur = e;
            }
        }
        out.push(Run { start, end: SLOTS, dev: Some(cur) });
        out
    }

    pub fn stats(&self) -> MapStats {
        MapStats { page_bytes: 4096 * std::mem::size_of::<Entry>(), pages: (SLOTS / 4096) as usize, ..Default::default() }
    }
}
