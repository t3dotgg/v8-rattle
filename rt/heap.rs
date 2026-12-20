//! `malloc`, `free`, `new` and `delete` from the heap that Rattle's own programs have, in place of the one that a C++ program brings along (V8 has PartitionAlloc).
//! The program's C and C++ libraries use it too, through native/heap, so either side can free what the other made.
//!
//! PERF: a small block takes 25 instructions and 30 when it is freed. PartitionAlloc's take 150 and 165, which was 3% of the time of V8's first runs. Each thread has a
//! heap of its own, and the machine code is in the program, where the optimizer sees it.
//!
//! That heap asks for a block's size when it is freed, which C doesn't say. For a block of a page, the page's own header has it (`Page` and `Segment` in
//! library/heap/src). So such a block has nothing in front of it: with 16 bytes more, V8's zones, which ask for 8 or 16 KB, would each take a block of the next size.
//! A larger block has a mapping of its own, and says there what it is.

use ::heap;
use core::alloc::Layout;
use std::alloc;

use crate::{Global, c_void, direct, fn_address, trap};

/// What every block is aligned to.
const ALIGN: usize = 16;
/// The largest block of a page (`MAX_BLOCK`).
const MOST: usize = 258048;
/// Blocks of a page whose size is a multiple of this or of a part of it are aligned to that.
const NATURAL: usize = 256;

/// The heap's pages lie in segments of this size, each aligned to it.
const SEGMENT: usize = 2 << 20;
/// A segment has its header first, so no block of a page is this near to its start.
const BEFORE: usize = 4096;
/// The places of `Segment::page_shift` and `Segment::pages`, the size of a `Page`, and the place of its `block_size`.
const PAGE_SHIFT: usize = 24;
const PAGES: usize = 128;
const PAGE: usize = 128;
const BLOCK_SIZE: usize = 88;

/// What a block with its own mapping has in front of it. It begins up to `BEFORE` bytes behind the start of a segment. If `align` is 0 it is one of heap.c's from before the
/// program began, which stay.
#[repr(C)]
#[derive(Clone, Copy)]
struct Large {
    start: *mut u8,
    whole: usize,
    align: usize,
    size: usize,
}

unsafe extern "C" {
    /// native/heap/heap.c: where the doors for C find the functions below. `begin` gives a thread that C started its thread locals.
    fn rt_heap_functions(begin: extern "C" fn() -> usize) -> *mut usize;
}

#[inline(always)]
fn layout(size: usize, align: usize) -> Layout {
    unsafe { Layout::from_size_align_unchecked(size, align) }
}

/// Of a block that a page has.
#[inline(always)]
unsafe fn size_of_block(block: *const c_void) -> usize {
    let address = block as usize;
    let segment = address & !(SEGMENT - 1);
    let page = (address & (SEGMENT - 1)).wrapping_shr(*((segment | PAGE_SHIFT) as *const u32));
    *(segment.wrapping_add(page.wrapping_mul(PAGE)).wrapping_add(PAGES + BLOCK_SIZE) as *const usize)
}

/// Not a block of a page, but null or a large one.
#[inline(always)]
fn is_other(block: *const c_void) -> bool {
    block as usize & (SEGMENT - 1) <= BEFORE
}

/// A page's header is where we look for it. If the library changes, this ends each program at its start.
unsafe fn check() {
    for size in [1, 16, 24, 1024, 1025, 8192, 16384, 32768, 65536, MOST] {
        let block = malloc(size);
        if is_other(block) || size_of_block(block) < size || size_of_block(block) > size + size / 4 + ALIGN {
            trap();
        }
        free(block);
    }
}

static IS_READY: Global<bool> = Global::new(false);

/// `prepare_thread` calls it, first of all when a program begins.
pub(crate) fn prepare() {
    unsafe {
        if !*IS_READY.p() {
            *IS_READY.p() = true;
            check();
            let functions = rt_heap_functions(crate::begin_thread);
            // The word before the place that a pointer to a function points to has the machine code's address.
            let code = |function: usize| *(function as *const usize).sub(1);
            *functions.add(1) = code(fn_address(free as unsafe fn(*mut c_void)));
            *functions.add(2) = code(fn_address(calloc as unsafe fn(usize, usize) -> *mut c_void));
            *functions.add(3) = code(fn_address(realloc as unsafe fn(*mut c_void, usize) -> *mut c_void));
            *functions.add(4) = code(fn_address(aligned as unsafe fn(usize, usize) -> *mut c_void));
            *functions.add(5) = code(fn_address(malloc_usable_size as unsafe fn(*mut c_void) -> usize));
            *functions = code(fn_address(malloc as unsafe fn(usize) -> *mut c_void));
        }
    }
}

/// Null if there is no room.
#[inline(never)]
pub unsafe fn malloc(size: usize) -> *mut c_void {
    if size > MOST {
        return large(size, ALIGN, false);
    }
    let size = if size == 0 { 1 } else { size };
    let block = heap::allocate(size, ALIGN);
    if block.is_null() {
        return alloc::alloc(layout(size, ALIGN)).cast();  // the library gives back what it has kept, and tries again
    }
    block.cast()
}

pub use {malloc as new, malloc as new_nothrow, free as delete, free as delete_aligned};

#[inline(never)]
pub unsafe fn free(block: *mut c_void) {
    if is_other(block) {
        return free_other(block);
    }
    heap::deallocate(block.cast(), size_of_block(block), ALIGN);
}

#[cold]
#[inline(never)]
unsafe fn free_other(block: *mut c_void) {
    if !block.is_null() {
        let it = *block.cast::<Large>().sub(1);
        if it.align != 0 {
            alloc::dealloc(it.start, layout(it.whole, it.align));
        }
    }
}

#[inline(never)]
pub unsafe fn calloc(count: usize, size: usize) -> *mut c_void {
    let Some(size) = count.checked_mul(size) else { return core::ptr::null_mut() };
    if size > MOST {
        return large(size, ALIGN, true);
    }
    alloc::alloc_zeroed(layout(if size == 0 { 1 } else { size }, ALIGN)).cast()
}

/// How much fits there, which may be more than somebody asked for.
#[inline]
pub unsafe fn malloc_usable_size(block: *mut c_void) -> usize {
    if is_other(block) { size_of_other(block) } else { size_of_block(block) }
}

#[cold]
#[inline(never)]
unsafe fn size_of_other(block: *const c_void) -> usize {
    if block.is_null() { 0 } else { (*block.cast::<Large>().sub(1)).size }
}

#[inline(never)]
pub unsafe fn realloc(block: *mut c_void, size: usize) -> *mut c_void {
    if block.is_null() {
        return malloc(size);
    }
    if size == 0 {
        free(block);
        return core::ptr::null_mut();
    }
    let old = malloc_usable_size(block);
    if size <= old && size >= old / 2 {
        return block;
    }
    if is_other(block) && size > MOST {
        return resize(block, size);
    }
    let new = malloc(size);
    if !new.is_null() {
        direct::memcpy(new, block, if old < size { old } else { size });
        free(block);
    }
    new
}

/// `size` bytes at a multiple of `align`, a power of two.
#[inline(never)]
pub unsafe fn aligned(size: usize, align: usize) -> *mut c_void {
    let align = if align < ALIGN { ALIGN } else { align };
    let rounded = size.wrapping_add(align - 1) & !(align - 1);
    if align <= NATURAL && size <= MOST - NATURAL {
        return alloc::alloc(layout(if rounded == 0 { align } else { rounded }, ALIGN)).cast();
    }
    large(size, align, false)
}

pub use {aligned as new_aligned, aligned as new_aligned_nothrow};

/// A block with a mapping of its own. It begins a little behind the start of a segment, by which `is_other` knows it, or right there if it has to be aligned to more than
/// the header is long.
#[cold]
#[inline(never)]
unsafe fn large(size: usize, align: usize, is_zeroed: bool) -> *mut c_void {
    let before = if align <= 64 {
        64
    } else if align <= BEFORE {
        align
    } else if align <= SEGMENT {
        SEGMENT
    } else {
        align
    };
    let (whole, align) = (before.wrapping_add(size), if align < SEGMENT { SEGMENT } else { align });
    if whole < size || whole >> 47 != 0 {
        return core::ptr::null_mut();
    }
    let start = if is_zeroed { alloc::alloc_zeroed(layout(whole, align)) } else { alloc::alloc(layout(whole, align)) };
    if start.is_null() {
        return start.cast();
    }
    let block = start.add(before);
    *block.cast::<Large>().sub(1) = Large { start, whole, align, size };
    block.cast()
}

/// A large block becomes another large one.
#[cold]
#[inline(never)]
unsafe fn resize(block: *mut c_void, size: usize) -> *mut c_void {
    let it = *block.cast::<Large>().sub(1);
    if it.align == 0 {
        let new = malloc(size);
        if !new.is_null() {
            direct::memcpy(new, block, if it.size < size { it.size } else { size });
        }
        return new;
    }
    let before = block as usize - it.start as usize;
    let whole = before.wrapping_add(size);
    if whole < size || whole >> 47 != 0 {
        return core::ptr::null_mut();
    }
    let start = alloc::realloc(it.start, layout(it.whole, it.align), whole);
    if start.is_null() {
        return start.cast();
    }
    let block = start.add(before);
    *block.cast::<Large>().sub(1) = Large { start, whole, align: it.align, size };
    block.cast()
}
