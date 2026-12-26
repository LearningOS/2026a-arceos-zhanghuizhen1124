
#![no_std]

use allocator::{AllocError, AllocResult, BaseAllocator, ByteAllocator, PageAllocator};
use core::{alloc::Layout, ptr::NonNull};

/// A double-ended allocator for early boot. Byte allocations grow upward and
/// page allocations grow downward. The byte region is reset when all its
/// allocations have been released.
pub struct EarlyAllocator<const SIZE: usize> {
    start: usize,
    end: usize,
    bytes: usize,
    pages: usize,
    byte_count: usize,
}

impl<const SIZE: usize> EarlyAllocator<SIZE> {
    pub const fn new() -> Self {
        Self { start: 0, end: 0, bytes: 0, pages: 0, byte_count: 0 }
    }
}

impl<const SIZE: usize> BaseAllocator for EarlyAllocator<SIZE> {
    fn init(&mut self, start: usize, size: usize) {
        let end = start.checked_add(size).expect("allocator range overflow");
        *self = Self { start, end, bytes: start, pages: end, byte_count: 0 };
    }
    fn add_memory(&mut self, _start: usize, _size: usize) -> AllocResult {
        Err(AllocError::NoMemory)
    }
}

impl<const SIZE: usize> ByteAllocator for EarlyAllocator<SIZE> {
    fn alloc(&mut self, layout: Layout) -> AllocResult<NonNull<u8>> {
        let mask = layout.align() - 1;
        let start = self.bytes.checked_add(mask).ok_or(AllocError::NoMemory)? & !mask;
        let end = start.checked_add(layout.size().max(1)).ok_or(AllocError::NoMemory)?;
        if end > self.pages || start == 0 { return Err(AllocError::NoMemory); }
        self.bytes = end;
        self.byte_count += 1;
        NonNull::new(start as *mut u8).ok_or(AllocError::NoMemory)
    }
    fn dealloc(&mut self, _pos: NonNull<u8>, _layout: Layout) {
        assert!(self.byte_count > 0);
        self.byte_count -= 1;
        if self.byte_count == 0 { self.bytes = self.start; }
    }
    fn total_bytes(&self) -> usize { self.pages - self.start }
    fn used_bytes(&self) -> usize { self.bytes - self.start }
    fn available_bytes(&self) -> usize { self.pages - self.bytes }
}

impl<const SIZE: usize> PageAllocator for EarlyAllocator<SIZE> {
    const PAGE_SIZE: usize = SIZE;
    fn alloc_pages(&mut self, count: usize, align: usize) -> AllocResult<usize> {
        if !SIZE.is_power_of_two() || !align.is_power_of_two() || align < SIZE || count == 0 {
            return Err(AllocError::InvalidParam);
        }
        let size = count.checked_mul(SIZE).ok_or(AllocError::NoMemory)?;
        let start = self.pages.checked_sub(size).ok_or(AllocError::NoMemory)? & !(align - 1);
        if start < self.bytes || start == 0 { return Err(AllocError::NoMemory); }
        self.pages = start;
        Ok(start)
    }
    // Early page allocations are permanent.
    fn dealloc_pages(&mut self, _pos: usize, _count: usize) {}
    fn total_pages(&self) -> usize { if SIZE == 0 { 0 } else { (self.end - self.start) / SIZE } }
    fn used_pages(&self) -> usize { if SIZE == 0 { 0 } else { (self.end - self.pages + SIZE - 1) / SIZE } }
    fn available_pages(&self) -> usize { if SIZE == 0 { 0 } else { (self.pages - self.bytes) / SIZE } }
}
