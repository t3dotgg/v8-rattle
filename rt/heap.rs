//! `malloc`, `free`, `new` and `delete` in place of those that a C++ program brings along (V8 has PartitionAlloc).
//! The program's C and C++ libraries use them too, through native/heap, so either side can free what the other made.
//!
//! A block of up to 8 KB is from the heap that Rattle's own programs have (library/heap), one of up to 2 MB from runs.rs, and a larger one has a mapping of its own.
//!
//! PERF: a small block takes 25 instructions and 30 when it is freed. PartitionAlloc's take 150 and 165, which was 3% of the time of V8's first runs. Each thread has a
//! heap of its own, and the machine code is in the program, where the optimizer sees it.
//!
//! That heap asks for a block's size when it is freed, which C doesn't say. The header of the block's page has it (`Page` and `Segment` in library/heap/src). So such a
//! block has nothing in front of it.

use ::heap;
use core::alloc::Layout;
use std::alloc;

use crate::{Global, c_void, direct, errno, fn_address, libc, runs, trap};

/// What every block is aligned to.
const ALIGN: usize = 16;
/// The largest block of the thread's heap. This is `MAX_SMALL` there: for a larger size a heap has pages of 512 KB and more, which it keeps for itself.
const SMALL: usize = 8192;
/// Blocks of a page whose size is a multiple of this or of a part of it are aligned to that.
const NATURAL: usize = 256;

/// The heap's pages lie in segments of this size, each aligned to it.
const SEGMENT: usize = 2 << 20;
/// A segment has its header first, so no block of a page or of runs.rs is this near to its start.
const BEFORE: usize = 4096;
/// The places of `Segment::page_shift` and `Segment::pages`, the size of a `Page`, and the places of its `start` and its `block_size`.
const PAGE_SHIFT: usize = 24;
const PAGES: usize = 128;
const PAGE: usize = 128;
const START: usize = 80;
const BLOCK_SIZE: usize = 88;

/// What a block with its own mapping has in front of it. Such a block begins up to `BEFORE` bytes behind the start of a segment. If `align` is 0 it is one of heap.c's from
/// before the program began, which stay.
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
    /// native/thread.c. Threads that C starts get their thread locals as those that we start do, and this has to have been called before.
    fn rt_look_at_runtime(begin: extern "C" fn() -> usize);
}

#[inline(always)]
fn layout(size: usize, align: usize) -> Layout {
    unsafe { Layout::from_size_align_unchecked(size, align) }
}

/// Where the header of a block's page is.
#[inline(always)]
unsafe fn page_of(block: *const c_void) -> usize {
    let address = block as usize;
    let segment = address & !(SEGMENT - 1);
    let page = (address & (SEGMENT - 1)).wrapping_shr(*((segment | PAGE_SHIFT) as *const u32));
    segment.wrapping_add(page.wrapping_mul(PAGE)).wrapping_add(PAGES)
}

/// Of a block that a page has. One of runs.rs has a size here that is larger than `SMALL`, and isn't its own.
#[inline(always)]
unsafe fn size_of_block(block: *const c_void) -> usize {
    *((page_of(block) + BLOCK_SIZE) as *const usize)
}

/// A page of small blocks, and how many places it has for them.
const IN_PAGE: usize = 0x10000;
const PLACES: usize = IN_PAGE / ALIGN;

/// For `is_start`: for a size of `n` steps of `ALIGN`, 2^32 less the quotient of 2^32 - 1 and `n`. In 32 bits, `k * n` times that is `k` times the rest and one, which is at most `k * n`, so
/// less than `PLACES` if that is. Any other number below `PLACES` gives a larger one.
static PARTS: [u32; (SMALL + ALIGN) / ALIGN] = {
    let mut parts = [0; (SMALL + ALIGN) / ALIGN];
    let mut n = 1;
    while n < parts.len() {
        parts[n] = (u32::MAX / n as u32).wrapping_neg();
        n += 1;
    }
    parts
};

/// Whether a block of this size begins there, without a division.
#[inline(always)]
unsafe fn is_start(page: usize, size: usize, block: *const c_void) -> bool {
    // The four bits that have to be 0 come to the front, so one comparison sees these and what is too far away.
    let at = (block as usize).wrapping_sub(*((page + START) as *const usize)).rotate_right(ALIGN.trailing_zeros());
    at < PLACES && (at as u32).wrapping_mul(*PARTS.get_unchecked(size / ALIGN)) < PLACES as u32
}

/// What the library gives. The first word of a free block is the address of the next one, or 0, and the library's `pop` leaves it there. If somebody has written to it since
/// `free`, the program ends before that address is given out.
#[inline(always)]
unsafe fn given(block: *mut c_void) -> *mut c_void {
    let next = *block.cast::<usize>();
    if (next ^ block as usize) & !(IN_PAGE - ALIGN) != 0 && next != 0 {
        return given_before(block, next);
    }
    *mark_of(block) = 0;
    block
}

/// The next one isn't in the same page. So it is where this thread keeps a few blocks that it has freed of other threads' pages and of full ones.
#[inline(never)]
unsafe fn given_before(block: *mut c_void, next: usize) -> *mut c_void {
    let next = next as *mut c_void;
    let page = page_of(next);
    let size = *((page + BLOCK_SIZE) as *const usize);
    if is_other(next) || size.wrapping_sub(1) >= SMALL || !is_start(page, size, next) {
        trap();
    }
    *mark_of(block) = 0;
    block
}

/// Whether it is null or a block with a mapping of its own.
#[inline(always)]
fn is_other(block: *const c_void) -> bool {
    block as usize & (SEGMENT - 1) <= BEFORE
}

/// A page's header is where we look for it. If the library changes, this ends each program at its start.
unsafe fn check() {
    for size in [1, 16, 24, 256, 1024, 1025, 3000, SMALL] {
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
            runs::prepare();
            rt_look_at_runtime(crate::begin_thread);
        }
    }
}

crate::thread_local! {
    /// The largest size that this thread takes from its heap: 0 before its first block, and again once the heap has ended.
    static LIMIT: usize;
    static HAS_ENDED: bool;
}

/// The thread's heap ends with it, and `library/heap` doesn't take another request from the thread then. C can still have some, and frees.
struct End;

impl Drop for End {
    fn drop(&mut self) {
        unsafe {
            *HAS_ENDED.p() = true;
            *LIMIT.p() = 0;
        }
    }
}

std::thread_local! {
    static END: End = const { End };
}

/// Null if there is no room.
#[inline(never)]
pub unsafe fn malloc(size: usize) -> *mut c_void {
    let size = if size == 0 { 1 } else { size };
    if size > *LIMIT.p() {
        return other(size, ALIGN, false);
    }
    let block = heap::allocate(size, ALIGN);
    if block.is_null() {
        return refused(size, false);
    }
    given(block.cast())
}

/// The second word of a small block, where `free` leaves something that no program has there, until `malloc` gives the block out again. So a second `free` of the same
/// block ends the program, as with PartitionAlloc. (The library has the address of the next free block in the first word.)
#[inline(always)]
fn mark_of(block: *mut c_void) -> *mut usize {
    block.cast::<usize>().wrapping_add(1)
}

pub use {malloc as new, malloc as new_nothrow, free as delete, free as delete_aligned};

/// A block that isn't one of the thread's heap, or its first one. `size` isn't 0, and `align` is at least `ALIGN`.
#[cold]
#[inline(never)]
unsafe fn other(size: usize, align: usize, is_zeroed: bool) -> *mut c_void {
    if *LIMIT.p() == 0 && !*HAS_ENDED.p() {
        END.with(|_| ());
        *LIMIT.p() = SMALL;
        if size <= SMALL && align <= NATURAL {
            return if is_zeroed { calloc(1, size) } else { malloc(size) };
        }
    }
    let block = anywhere(size, align, is_zeroed);
    if !block.is_null() {
        return block;
    }
    trim();
    let block = anywhere(size, align, is_zeroed);
    if block.is_null() {
        *errno() = libc::ENOMEM;
    }
    block
}

unsafe fn anywhere(size: usize, align: usize, is_zeroed: bool) -> *mut c_void {
    if size <= runs::MOST {
        let block = runs::allocate(size, align, is_zeroed);
        if !block.is_null() {
            return block;
        }
    }
    large(size, align)
}

/// The kernel has no memory for the thread's heap.
#[cold]
#[inline(never)]
unsafe fn refused(size: usize, is_zeroed: bool) -> *mut c_void {
    trim();
    let layout = layout(size, ALIGN);
    let block = if is_zeroed { alloc::alloc_zeroed(layout) } else { alloc::alloc(layout) };
    if block.is_null() {
        *errno() = libc::ENOMEM;
        return core::ptr::null_mut();
    }
    *mark_of(block.cast()) = 0;
    block.cast()
}

/// Gives back what is free.
unsafe fn trim() {
    runs::trim();
    heap::trim();
}

#[inline(never)]
pub unsafe fn free(block: *mut c_void) {
    if is_other(block) {
        return free_other(block);
    }
    let page = page_of(block);
    let size = *((page + BLOCK_SIZE) as *const usize);
    // Most of what isn't a block at all has 0 there.
    if size.wrapping_sub(1) >= SMALL {
        return runs::free(block);
    }
    let mark = mark_of(block);
    if *mark == !(block as usize) || !is_start(page, size, block) {
        trap();
    }
    *mark = !(block as usize);
    heap::deallocate(block.cast(), size, ALIGN);
}

#[cold]
#[inline(never)]
unsafe fn free_other(block: *mut c_void) {
    if !block.is_null() {
        let it = *block.cast::<Large>().sub(1);
        if it.align != 0 {
            let before = *errno();
            libc::munmap(it.start.cast(), it.whole);
            *errno() = before;
        }
    }
}

#[inline(never)]
pub unsafe fn calloc(count: usize, size: usize) -> *mut c_void {
    let Some(size) = count.checked_mul(size) else {
        *errno() = libc::ENOMEM;
        return core::ptr::null_mut();
    };
    let size = if size == 0 { 1 } else { size };
    if size > *LIMIT.p() {
        return other(size, ALIGN, true);
    }
    let block = alloc::alloc_zeroed(layout(size, ALIGN));
    if block.is_null() {
        return refused(size, true);
    }
    // It has no address of another block any more, or only the end of one if it is shorter than that.
    *mark_of(block.cast()) = 0;
    block.cast()
}

/// How much fits there, which may be more than somebody asked for.
#[inline]
pub unsafe fn malloc_usable_size(block: *mut c_void) -> usize {
    if is_other(block) {
        return size_of_other(block);
    }
    let size = size_of_block(block);
    if size > SMALL { runs::room_of(block) } else { size }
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
    if is_other(block) {
        if size > runs::MOST {
            return resize(block, size);
        }
    } else if old > SMALL && size > SMALL && size <= runs::MOST && runs::resize(block, size) {
        return block;
    }
    // One that grows by small steps is copied for each eighth, and not for each step.
    let new = malloc(if size > old && size > SMALL { size.saturating_add(size / 8) } else { size });
    if !new.is_null() {
        direct::memcpy(new, block, if old < size { old } else { size });
        free(block);
    }
    new
}

/// `size` bytes at a multiple of `align`, a power of two.
#[inline(never)]
pub unsafe fn aligned(size: usize, align: usize) -> *mut c_void {
    let size = if size == 0 { 1 } else { size };
    if align <= ALIGN {
        return malloc(size);
    }
    if align <= NATURAL && size <= SMALL {
        return malloc((size + align - 1) & !(align - 1));
    }
    other(size, align, false)
}

pub use {aligned as new_aligned, aligned as new_aligned_nothrow};

/// How far behind the start of its mapping a large block begins, and at a multiple of what: near the start of a segment, by which `is_other` knows it, or right there
/// if it has to be aligned to more than that.
fn place(align: usize) -> (usize, usize) {
    if align > BEFORE {
        (HOST_PAGE, if align < SEGMENT { SEGMENT } else { align })
    } else {
        (if align < 64 { 64 } else { align }, SEGMENT)
    }
}

/// The size of a mapping, or 0 if there can't be one.
fn whole(size: usize, before: usize) -> usize {
    if size >> 47 != 0 { 0 } else { (size + before + HOST_PAGE - 1) & !(HOST_PAGE - 1) }
}

/// The kernel's.
const HOST_PAGE: usize = 4096;

/// A block with a mapping of its own.
#[cold]
#[inline(never)]
unsafe fn large(size: usize, align: usize) -> *mut c_void {
    let (before, multiple) = place(align);
    let whole = whole(size, before);
    if whole == 0 || multiple >> 47 != 0 {
        return core::ptr::null_mut();
    }
    let start = runs::map_aligned(whole, if align > BEFORE { before } else { 0 }, multiple);
    if start.is_null() {
        return start.cast();
    }
    begin(start, whole, align)
}

unsafe fn begin(start: *mut u8, whole: usize, align: usize) -> *mut c_void {
    let (before, _) = place(align);
    let block = start.add(before);
    *block.cast::<Large>().sub(1) = Large { start, whole, align, size: whole - before };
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
    let (before, multiple) = place(it.align);
    let whole = whole(size, before);
    let mut start = libc::MAP_FAILED;
    if whole != 0 {
        start = libc::mremap(it.start.cast(), it.whole, whole, 0, core::ptr::null_mut());
        if start == libc::MAP_FAILED {
            // Its pages move, and not the bytes in them.
            let to = runs::map_aligned(whole, if it.align > BEFORE { before } else { 0 }, multiple);
            if !to.is_null() {
                start = libc::mremap(it.start.cast(), it.whole, whole, libc::MREMAP_MAYMOVE | libc::MREMAP_FIXED, to.cast());
                if start == libc::MAP_FAILED {
                    libc::munmap(to.cast(), whole);
                }
            }
        }
    }
    if start == libc::MAP_FAILED {
        *errno() = libc::ENOMEM;
        return core::ptr::null_mut();
    }
    begin(start.cast(), whole, it.align)
}
