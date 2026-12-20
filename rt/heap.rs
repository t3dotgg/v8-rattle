//! `malloc`, `free`, `new` and `delete` in place of those that a C++ program brings along (V8 has PartitionAlloc).
//! The program's C and C++ libraries use them too, through native/heap, so either side can free what the other made.
//!
//! A block of up to 8 KB is from slabs.rs, one of up to 2 MB from runs.rs, and a larger one has a mapping of its own. What a block is stands near the start of its segment of 2 MB, so it has
//! nothing in front of it.
//!
//! PERF: a thread keeps a few small blocks of each size, and takes and gives most of them without a lock: in 30 instructions and in 40. PartitionAlloc's take 150 and 165, which was 3% of the
//! time of V8's first runs. The machine code is in the program, where the optimizer sees it.

use crate::runs::{self, PAGE, SEGMENT};
use crate::slabs::{self, ALIGN, BINS, Free, Kind, SMALL, bin_of, size_of_bin};
use crate::{Global, c_void, direct, errno, fn_address, libc, trap};

/// No block of a segment is this near to its start.
const BEFORE: usize = PAGE;
/// The largest block that there is: PartitionAlloc's `MaxAllocationSize`, less the 8 bytes that it has behind each. A program that wants more ends, as with that: so C++ that counts bytes in an `int` doesn't go on with a wrong number,
/// and V8 doesn't get to places where nobody has seen it.
const LARGEST: usize = (2 << 30) - SEGMENT - 8;

/// What a block with its own mapping has in front of it. Such a block begins up to `BEFORE` bytes behind the start of a segment, and behind it lies a page that nobody can read or write. If
/// `align` is 0 it is one of heap.c's from before the program began, which stay.
#[repr(C)]
#[derive(Clone, Copy)]
struct Large {
    start: *mut u8,
    whole: usize,
    align: usize,
    size: usize,
}

unsafe extern "C" {
    /// native/heap/heap.c: where the doors for C find the functions below.
    fn rt_heap_functions() -> *mut usize;
}

/// Whether it is null or a block with a mapping of its own.
#[inline(always)]
fn is_other(block: *const c_void) -> bool {
    block as usize & (SEGMENT - 1) <= BEFORE
}

static IS_READY: Global<bool> = Global::new(false);

/// `prepare_thread` calls it, first of all when a program begins.
pub(crate) fn prepare() {
    unsafe {
        if !*IS_READY.p() {
            *IS_READY.p() = true;
            let functions = rt_heap_functions();
            // The word before the place that a pointer to a function points to has the machine code's address.
            let code = |function: usize| *(function as *const usize).sub(1);
            *functions.add(1) = code(fn_address(free as unsafe fn(*mut c_void)));
            *functions.add(2) = code(fn_address(calloc as unsafe fn(usize, usize) -> *mut c_void));
            *functions.add(3) = code(fn_address(realloc as unsafe fn(*mut c_void, usize) -> *mut c_void));
            *functions.add(4) = code(fn_address(aligned as unsafe fn(usize, usize) -> *mut c_void));
            *functions.add(5) = code(fn_address(malloc_usable_size as unsafe fn(*mut c_void) -> usize));
            *functions = code(fn_address(malloc as unsafe fn(usize) -> *mut c_void));
            runs::prepare();
            // Threads that C starts get their thread locals as those that we start do, and this has to have been called before.
            crate::thread::look_at_runtime();
        }
    }
}

/// What a thread keeps of one size, for its next `malloc`.
#[repr(C)]
struct Shelf {
    first: *mut Free,
    /// How many more there is room for, and how many it may hold.
    room: u32,
    most: u32,
}

/// No shelf holds more blocks than this, or more bytes.
const MOST_BLOCKS: usize = 128;
const MOST_BYTES: usize = 8192;
/// Each shelf has room for a block.
const _: () = assert!(MOST_BYTES >= SMALL);
static MOST: [u32; BINS] = {
    let mut most = [1; BINS];
    let mut bin = 1;
    while bin < BINS {
        let count = MOST_BYTES / size_of_bin(bin);
        most[bin] = if count > MOST_BLOCKS { MOST_BLOCKS } else { count } as u32;
        bin += 1;
    }
    most
};
/// What a new shelf may hold. It doubles each time that the shelf is empty or full.
const FEW: u32 = 4;

crate::thread_local! {
    /// Null before the thread's first block, and again at its end.
    static SHELVES: *mut Shelf;
    static HAS_ENDED: bool;
}

/// A thread's shelves go away with it. C can have some requests after that, and frees, which go to slabs.rs.
struct End;

impl Drop for End {
    fn drop(&mut self) {
        unsafe {
            *HAS_ENDED.p() = true;
            let shelves = *SHELVES.p();
            *SHELVES.p() = core::ptr::null_mut();
            if !shelves.is_null() {
                clear(shelves);
                give_one(bin_of(size_of::<[Shelf; BINS]>()), shelves.cast());
            }
        }
    }
}

std::thread_local! {
    static END: End = const { End };
}

#[cold]
#[inline(never)]
unsafe fn begin_shelves() {
    END.with(|_| ());
    let (block, _) = slabs::take(bin_of(size_of::<[Shelf; BINS]>()), 1);
    if block.is_null() {
        return;
    }
    slabs::take_off(block);
    let shelves = block.cast::<Shelf>();
    for bin in 0..BINS {
        let most = if MOST[bin] < FEW { MOST[bin] } else { FEW };
        *shelves.add(bin) = Shelf { first: core::ptr::null_mut(), room: most, most };
    }
    *SHELVES.p() = shelves;
}

unsafe fn clear(shelves: *mut Shelf) {
    for bin in 0..BINS {
        let shelf = shelves.add(bin);
        let first = (*shelf).first;
        if !first.is_null() {
            (*shelf).first = core::ptr::null_mut();
            (*shelf).room = (*shelf).most;
            slabs::give(bin, first);
        }
    }
}

/// Whether the shelf may hold more now.
unsafe fn grow(shelf: *mut Shelf, bin: usize) -> bool {
    let most = (*shelf).most;
    let more = if most * 2 < MOST[bin] { most * 2 } else { MOST[bin] };
    (*shelf).room = (*shelf).room.wrapping_add(more - most);
    (*shelf).most = more;
    more != most
}

/// The shelf is empty. Takes half of what it may hold, and gives one of these, or null.
#[cold]
#[inline(never)]
unsafe fn fill(shelf: *mut Shelf, bin: usize) -> *mut c_void {
    grow(shelf, bin);
    let (first, count) = slabs::take(bin, ((*shelf).most + 1) / 2);
    if first.is_null() {
        return refused(bin);
    }
    (*shelf).room -= count - 1;
    (*shelf).first = slabs::take_off(first);
    first.cast()
}

/// The shelf has one block too many. It keeps the half that came last.
#[cold]
#[inline(never)]
unsafe fn spill(shelf: *mut Shelf, bin: usize) {
    if grow(shelf, bin) {
        return;
    }
    let left = (*shelf).most / 2;
    let mut rest = (*shelf).first;
    if left == 0 {
        (*shelf).first = core::ptr::null_mut();
    } else {
        let mut last = rest;
        for _ in 1..left {
            last = slabs::next(last);
        }
        rest = slabs::next(last);
        slabs::link(last, core::ptr::null_mut());
    }
    (*shelf).room = (*shelf).most - left;
    slabs::give(bin, rest);
}

/// For a thread without shelves.
#[cold]
#[inline(never)]
unsafe fn give_one(bin: usize, block: *mut c_void) {
    slabs::link(block.cast(), core::ptr::null_mut());
    slabs::give(bin, block.cast());
}

/// A block that lies ready, or null. No shelf has any of 0 bytes.
#[inline(always)]
unsafe fn ready(size: usize) -> *mut c_void {
    let shelves = *SHELVES.p();
    if size > SMALL || shelves.is_null() {
        return core::ptr::null_mut();
    }
    let shelf = shelves.add(bin_of(size));
    let block = (*shelf).first;
    if block.is_null() {
        return block.cast();
    }
    (*shelf).first = slabs::take_off(block);
    (*shelf).room = (*shelf).room.wrapping_add(1);
    block.cast()
}

/// Null if there is no room.
#[inline(never)]
pub unsafe fn malloc(size: usize) -> *mut c_void {
    let block = ready(size);
    if block.is_null() { get(size) } else { block }
}

/// Ends the program if there is no room.
#[inline(never)]
pub unsafe fn new(size: usize) -> *mut c_void {
    let block = ready(size);
    if block.is_null() { get_or_end(size) } else { block }
}

#[cold]
#[inline(never)]
unsafe fn get(size: usize) -> *mut c_void {
    if size == 0 {
        return malloc(1);
    }
    let shelves = *SHELVES.p();
    if size > SMALL || shelves.is_null() {
        return other(size, ALIGN, false);
    }
    let bin = bin_of(size);
    fill(shelves.add(bin), bin)
}

#[cold]
#[inline(never)]
unsafe fn get_or_end(size: usize) -> *mut c_void {
    let block = get(size);
    if block.is_null() {
        trap();
    }
    block
}

pub use free as delete;

#[inline(always)]
pub unsafe fn delete_aligned(block: *mut c_void, _align: usize) {
    free(block);
}

/// With `std::nothrow`, for which a size that no block may have isn't the program's end either.
#[inline]
pub unsafe fn new_nothrow(size: usize) -> *mut c_void {
    if size > LARGEST { core::ptr::null_mut() } else { malloc(size) }
}

#[inline]
pub unsafe fn new_aligned_nothrow(size: usize, align: usize) -> *mut c_void {
    if size > LARGEST { core::ptr::null_mut() } else { aligned(size, align) }
}

/// A larger block, or one for a thread without shelves. `size` isn't 0, and `align` is at least `ALIGN`.
#[cold]
#[inline(never)]
unsafe fn other(size: usize, align: usize, is_zeroed: bool) -> *mut c_void {
    if size <= SMALL && align <= ALIGN {
        if !*HAS_ENDED.p() {
            begin_shelves();
            if !(*SHELVES.p()).is_null() {
                return malloc(size);
            }
        }
        return one(bin_of(size));
    }
    if size > LARGEST {
        trap();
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

/// Without shelves.
unsafe fn one(bin: usize) -> *mut c_void {
    let (block, _) = slabs::take(bin, 1);
    if block.is_null() {
        return refused(bin);
    }
    slabs::take_off(block);
    block.cast()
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

/// The kernel has no memory for more slabs.
#[cold]
#[inline(never)]
unsafe fn refused(bin: usize) -> *mut c_void {
    trim();
    let (block, _) = slabs::take(bin, 1);
    if !block.is_null() {
        slabs::take_off(block);
        return block.cast();
    }
    // Among the larger blocks there may be a free page. A slab's places of `SMALL` bytes are at multiples of it, and `aligned` counts on that. A page does for all others.
    let size = size_of_bin(bin);
    let block = runs::allocate(size, if size < SMALL { ALIGN } else { SMALL }, false);
    if block.is_null() {
        *errno() = libc::ENOMEM;
    }
    block
}

/// Gives back what is free.
unsafe fn trim() {
    let shelves = *SHELVES.p();
    if !shelves.is_null() {
        clear(shelves);
    }
    slabs::trim();
    runs::trim();
}

#[inline(never)]
pub unsafe fn free(block: *mut c_void) {
    if is_other(block) {
        return free_other(block);
    }
    let kind = Kind::of(block.cast());
    if kind.is_none() {
        return runs::free(block);
    }
    if !kind.is_start(block.cast()) || slabs::is_free(block.cast()) {
        trap();
    }
    let shelves = *SHELVES.p();
    if shelves.is_null() {
        return give_one(kind.bin(), block);
    }
    let shelf = shelves.add(kind.bin());
    slabs::link(block.cast(), (*shelf).first);
    (*shelf).first = block.cast();
    let room = (*shelf).room;
    (*shelf).room = room.wrapping_sub(1);
    if room == 0 {
        spill(shelf, kind.bin());
    }
}

#[cold]
#[inline(never)]
unsafe fn free_other(block: *mut c_void) {
    if !block.is_null() {
        let it = large_of(block);
        if it.align != 0 {
            let before = *errno();
            runs::unmap(it.start, it.whole);
            *errno() = before;
        }
    }
}

#[inline(never)]
pub unsafe fn calloc(count: usize, size: usize) -> *mut c_void {
    let Some(size) = count.checked_mul(size) else {
        trap();
    };
    if size > SMALL {
        return other(size, ALIGN, true);
    }
    let block = malloc(size);
    if !block.is_null() {
        direct::memset(block, 0, size);
    }
    block
}

/// How much fits there, which may be more than somebody asked for.
#[inline]
pub unsafe fn malloc_usable_size(block: *mut c_void) -> usize {
    if is_other(block) {
        return size_of_other(block);
    }
    let kind = Kind::of(block.cast());
    if kind.is_none() { runs::room_of(block) } else { kind.size() }
}

#[cold]
#[inline(never)]
unsafe fn size_of_other(block: *const c_void) -> usize {
    if block.is_null() { 0 } else { large_of(block).size }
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
    if size > LARGEST {
        trap();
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
    let new = malloc(if size > old && size > SMALL && size < LARGEST / 9 * 8 { size + size / 8 } else { size });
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
    // A block whose size is a multiple of `align` has a place that is one, too.
    if align <= SMALL && size <= SMALL {
        return malloc((size + align - 1) & !(align - 1));
    }
    other(size, align, false)
}

pub use aligned as new_aligned;

/// How far behind the start of its mapping a large block begins, and at a multiple of what: near the start of a segment, by which `is_other` knows it, or right there
/// if it has to be aligned to more than that.
fn place(align: usize) -> (usize, usize) {
    if align > BEFORE {
        (PAGE, if align < SEGMENT { SEGMENT } else { align })
    } else {
        (if align < 64 { 64 } else { align }, SEGMENT)
    }
}

/// How much memory it takes, with the page behind it.
fn whole(size: usize, before: usize) -> usize {
    ((size + before + PAGE - 1) & !(PAGE - 1)) + PAGE
}

/// A block with a mapping of its own.
#[cold]
#[inline(never)]
unsafe fn large(size: usize, align: usize) -> *mut c_void {
    let (before, multiple) = place(align);
    // The kernel has no larger addresses.
    if multiple >> 47 != 0 {
        return core::ptr::null_mut();
    }
    let whole = whole(size, before);
    let start = runs::map_aligned(whole, if align > BEFORE { before } else { 0 }, multiple);
    if start.is_null() {
        return start.cast();
    }
    begin(start, whole, align)
}

unsafe fn begin(start: *mut u8, whole: usize, align: usize) -> *mut c_void {
    runs::close(start.add(whole - PAGE));
    let (before, _) = place(align);
    let block = start.add(before);
    *block.cast::<Large>().sub(1) = Large { start, whole, align, size: whole - PAGE - before };
    block.cast()
}

/// Ends the program if somebody wrote in front of the block.
unsafe fn large_of(block: *const c_void) -> Large {
    let it = *block.cast::<Large>().sub(1);
    if it.align != 0 {
        let (before, _) = place(it.align);
        if it.start.wrapping_add(before).cast_const().cast() != block || it.size.wrapping_add(before + PAGE) != it.whole {
            trap();
        }
    }
    it
}

/// A large block becomes another large one.
#[cold]
#[inline(never)]
unsafe fn resize(block: *mut c_void, size: usize) -> *mut c_void {
    let it = large_of(block);
    let whole = whole(size, place(it.align).0);
    if it.align != 0 && whole <= it.whole {
        if whole == it.whole {
            return block;
        }
        libc::munmap(it.start.add(whole).cast(), it.whole - whole);
        return begin(it.start, whole, it.align);
    }
    let mut new = if it.align == 0 { malloc(size) } else { large(size, it.align) };
    if new.is_null() {
        *errno() = libc::ENOMEM;
        return new;
    }
    if it.align != 0 {
        // The old pages move, and not the bytes in them.
        let to = large_of(new);
        if libc::mremap(it.start.cast(), it.whole - PAGE, to.whole - PAGE, libc::MREMAP_MAYMOVE | libc::MREMAP_FIXED, to.start.cast()) != libc::MAP_FAILED {
            runs::unmap(it.start.add(it.whole - PAGE), PAGE);
            *new.cast::<Large>().sub(1) = to;
            return new;
        }
        // The kernel may have taken the new place away by now, so somebody else may be there.
        new = large(size, it.align);
        if new.is_null() {
            *errno() = libc::ENOMEM;
            return new;
        }
    }
    direct::memcpy(new, block, if it.size < size { it.size } else { size });
    if it.align != 0 {
        runs::unmap(it.start, it.whole);
    }
    new
}
