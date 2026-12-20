//! Blocks of 8 KB to 2 MB for heap.rs, from one store for all threads.
//!
//! A block is a run of pages in a segment of 2 MB: the first one that is long enough, so that the last segments get empty. PERF: V8 fills such a block before it asks for the
//! next one, so one lock is enough. What is free stays resident up to a limit, since a page from the kernel costs more than half a microsecond. What is above it goes back.
//!
//! The words that say this lie in front of the blocks of a segment. A `free` of what isn't a block ends the program, also a second one of the same block.

use core::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

use crate::slabs;
use crate::{Global, c_void, direct, errno, libc, pause, trap};

pub const PAGE: usize = 4096;
const PAGES: usize = 512;
pub const SEGMENT: usize = PAGES * PAGE;
/// Where a segment has its header, also one with slabs (slabs.rs): in the second page. Nobody can read or write the pages before and behind it, so no block lies beside the heap's own data.
/// Nothing begins in the first page or right behind it, as in those of blocks that have a mapping of their own (`is_other` in heap.rs).
pub const HEADER: usize = PAGE;
const FIRST: usize = 3;
/// The largest block.
pub const MOST: usize = (PAGES - FIRST) * PAGE;

type Bits = [u64; PAGES / 64];

/// The header of a segment.
#[repr(C)]
struct Segment {
    /// 0 for each, since these aren't slabs (`Kind` in slabs.rs).
    kinds: [u64; slabs::SLABS],
    /// Its place in `ENTRIES`.
    index: usize,
    /// The pages that aren't free.
    used: Bits,
    /// Those that may be resident, and so may have something else than zeros.
    touched: Bits,
    /// How many pages the block has that begins here, or 0.
    lengths: [u16; PAGES],
}
const _: () = assert!(size_of::<Segment>() <= PAGE);

#[repr(C)]
#[derive(Clone, Copy)]
struct Entry {
    segment: *mut Segment,
    /// No run of free pages is longer.
    longest: usize,
    /// How many pages aren't free.
    used: usize,
}

/// For 128 GB of blocks. After that each gets a mapping of its own.
const MOST_SEGMENTS: usize = 1 << 16;
static ENTRIES: Global<[Entry; MOST_SEGMENTS]> = Global::zeroed();

/// tools/heap_at_peak.py reads this too, and the headers of segments.
#[repr(C)]
struct Store {
    /// The entries behind these are empty.
    count: usize,
    /// How many pages blocks have, and how many are free and may be resident.
    used: usize,
    idle: usize,
    /// So many may be idle in any case, since the kernel didn't take what we gave it.
    stuck: usize,
    /// For each power of two: no segment before this one has so many free pages in a row.
    starts: [usize; 9],
}
static STORE: Global<Store> = Global::zeroed();

#[inline(always)]
fn store() -> *mut Store {
    crate::Pointer::address(STORE.p())
}

/// How many pages may be idle: 8 MB, and an eighth of what blocks have.
const LEAST_IDLE: usize = 2048;
const IDLE_SHIFT: usize = 3;

#[inline(always)]
unsafe fn entry(index: usize) -> *mut Entry {
    crate::Pointer::address(ENTRIES.p()).cast::<Entry>().add(index)
}

// ------------------------------------------------------------------------------------------------- the lock

/// A lock that is held for less than a microsecond. 1 if a thread has it, 2 if another may wait for it.
#[repr(transparent)]
pub struct Lock(AtomicU32);

impl Lock {
    #[inline]
    pub fn lock(&self) {
        if self.0.compare_exchange(0, 1, Ordering::Acquire, Ordering::Relaxed).is_err() {
            self.wait();
        }
    }

    #[cold]
    #[inline(never)]
    fn wait(&self) {
        for _ in 0..100 {
            if self.0.load(Ordering::Relaxed) == 0 && self.0.compare_exchange(0, 1, Ordering::Acquire, Ordering::Relaxed).is_ok() {
                return;
            }
            pause();
        }
        unsafe {
            let before = *errno();
            while self.0.swap(2, Ordering::Acquire) != 0 {
                libc::futex(self.0.as_ptr(), libc::FUTEX_WAIT_PRIVATE, 2);
            }
            *errno() = before;
        }
    }

    #[inline]
    pub fn unlock(&self) {
        if self.0.swap(0, Ordering::Release) == 2 {
            self.wake();
        }
    }

    #[cold]
    #[inline(never)]
    fn wake(&self) {
        unsafe { libc::futex(self.0.as_ptr(), libc::FUTEX_WAKE_PRIVATE, 1) };
    }
}

static LOCK: Lock = Lock(AtomicU32::new(0));

#[inline(always)]
fn lock() {
    LOCK.lock();
}

#[inline(always)]
fn unlock() {
    LOCK.unlock();
}

/// A `fork` waits until no thread is at work here, so that the child, which has only one, finds everything in order.
pub fn prepare() {
    unsafe extern "C" fn before() {
        slabs::lock_all();
        lock();
    }
    unsafe extern "C" fn after() {
        unlock();
        slabs::unlock_all();
    }
    unsafe { libc::pthread_atfork(Some(before), Some(after), Some(after)) };
}

// ------------------------------------------------------------------------------------------------- bits

/// The first page from `from` on whose bit is 1, or 0 if `flip` is all ones, or `PAGES`.
#[inline]
unsafe fn next(bits: *const u64, flip: u64, from: usize) -> usize {
    let mut word = from / 64;
    if word == PAGES / 64 {
        return PAGES;
    }
    let mut here = (*bits.add(word) ^ flip) & (u64::MAX << (from % 64));
    while here == 0 {
        word += 1;
        if word == PAGES / 64 {
            return PAGES;
        }
        here = *bits.add(word) ^ flip;
    }
    word * 64 + here.trailing_zeros() as usize
}

/// The page behind the last one before `from` whose bit is 1. There is one, as nobody frees the first page.
#[inline]
unsafe fn behind_last(bits: *const u64, from: usize) -> usize {
    let mut word = from / 64;
    let mut here = if from % 64 == 0 { 0 } else { *bits.add(word) & !(u64::MAX << (from % 64)) };
    while here == 0 {
        word -= 1;
        here = *bits.add(word);
    }
    word * 64 + 64 - here.leading_zeros() as usize
}

/// Calls `f` with each word of a run, and with the run's bits there.
#[inline(always)]
unsafe fn each_word(first: usize, count: usize, mut f: impl FnMut(usize, u64)) {
    let end = first + count;
    let mut at = first;
    while at < end {
        let word = at / 64;
        let stop = if end < word * 64 + 64 { end } else { word * 64 + 64 };
        f(word, (u64::MAX >> (64 - (stop - at))) << (at % 64));
        at = stop;
    }
}

#[inline]
unsafe fn set(bits: *mut u64, first: usize, count: usize) {
    each_word(first, count, |word, mask| *bits.add(word) |= mask);
}

#[inline]
unsafe fn clear(bits: *mut u64, first: usize, count: usize) {
    each_word(first, count, |word, mask| *bits.add(word) &= !mask);
}

#[inline]
unsafe fn count_of(bits: *const u64, first: usize, count: usize) -> usize {
    let mut found = 0;
    each_word(first, count, |word, mask| found += (*bits.add(word) & mask).count_ones() as usize);
    found
}

#[inline(always)]
unsafe fn used(segment: *mut Segment) -> *mut u64 {
    (&raw mut (*segment).used).cast()
}

#[inline(always)]
unsafe fn touched(segment: *mut Segment) -> *mut u64 {
    (&raw mut (*segment).touched).cast()
}

#[inline(always)]
unsafe fn length(segment: *mut Segment, first: usize) -> *mut u16 {
    (&raw mut (*segment).lengths).cast::<u16>().add(first)
}

// ------------------------------------------------------------------------------------------------- taking (each function has the lock, if it doesn't say something else)

/// Where a run of free pages begins, at a multiple of `step`, or 0.
unsafe fn find(segment: *mut Segment, pages: usize, step: usize) -> usize {
    let used = used(segment);
    let mut at = FIRST;
    loop {
        at = (next(used, u64::MAX, at) + step - 1) & !(step - 1);
        if at >= PAGES {
            return 0;
        }
        let end = next(used, 0, at);
        if end - at >= pages {
            return at;
        }
        if end == PAGES {
            return 0;
        }
        at = end;
    }
}

/// These free pages aren't free any more. Says whether all of them are still zeros.
unsafe fn take(segment: *mut Segment, first: usize, pages: usize) -> bool {
    let idle = count_of(touched(segment), first, pages);
    set(used(segment), first, pages);
    set(touched(segment), first, pages);
    (*entry((*segment).index)).used += pages;
    let store = store();
    (*store).used += pages;
    (*store).idle -= idle;
    idle == 0
}

/// A block of at least `size` bytes, from 1 to `MOST`, or null. `align` is a power of two. The caller doesn't have the lock.
pub unsafe fn allocate(size: usize, align: usize, is_zeroed: bool) -> *mut c_void {
    let pages = (size + PAGE - 1) / PAGE;
    let step = if align <= PAGE { 1 } else { align / PAGE };
    let power = pages.ilog2() as usize;
    lock();
    let start = &raw mut (*store()).starts[power];
    let (mut index, mut is_start) = (*start, true);
    loop {
        if index >= (*store()).count {
            unlock();
            let start = map_segment();
            if start.is_null() {
                return start.cast();
            }
            let segment = segment_of(start.cast());
            set(used(segment), 0, FIRST);
            lock();
            is_start = false; // another thread may have freed something before it
            if !add(segment) {
                unlock();
                unmap(start, SEGMENT);
                return core::ptr::null_mut();
            }
            index = (*segment).index;
        }
        let it = entry(index);
        if is_start && (*it).longest >> power != 0 {
            *start = index;
            is_start = false;
        }
        if (*it).longest >= pages {
            let segment = (*it).segment;
            let first = find(segment, pages, step);
            if first != 0 {
                let is_new = take(segment, first, pages);
                *length(segment, first) = pages as u16;
                unlock();
                let block = page_of(segment, first);
                if is_zeroed && !is_new {
                    direct::memset(block, 0, size);
                }
                return block;
            }
            if step == 1 {
                (*it).longest = pages - 1;
            } else if (*it).used == FIRST {
                // Not even an empty segment has such a place.
                unlock();
                return core::ptr::null_mut();
            }
        }
        index += 1;
    }
}

/// A new segment, full of zeros, or null. Without the lock.
#[cold]
#[inline(never)]
pub unsafe fn map_segment() -> *mut u8 {
    let start = map_aligned(SEGMENT, 0, SEGMENT);
    if !start.is_null() {
        // A huge page would be resident from the first byte on that somebody writes.
        libc::madvise(start.cast(), SEGMENT, libc::MADV_NOHUGEPAGE);
        close(start);
        close(start.add(HEADER + PAGE));
    }
    start
}

/// How many segments and larger blocks there are.
static MAPPED: AtomicUsize = AtomicUsize::new(0);
/// If there are more, new ones get no closed pages. Each such page makes two mappings more, and the kernel gives a process 65,530. So many segments have 16 GB, all that PartitionAlloc could
/// have.
const MOST_CLOSED: usize = 8192;

/// Nobody can read or write this page any more. If the kernel has no room to remember that, it stays as it is.
pub unsafe fn close(page: *mut u8) {
    if MAPPED.load(Ordering::Relaxed) > MOST_CLOSED {
        return;
    }
    let before = *errno();
    libc::mprotect(page.cast(), PAGE, libc::PROT_NONE);
    *errno() = before;
}

/// New memory of `size` bytes, a multiple of `PAGE`, whose page at `offset` is at a multiple of `align`, or null. It goes back by `unmap`.
pub unsafe fn map_aligned(size: usize, offset: usize, align: usize) -> *mut u8 {
    let whole = size + align;
    let start = libc::mmap(core::ptr::null_mut(), whole, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_PRIVATE | libc::MAP_ANONYMOUS | libc::MAP_NORESERVE, -1, 0);
    if start == libc::MAP_FAILED {
        return core::ptr::null_mut();
    }
    let address = start as usize;
    let before = ((address + offset + align - 1) & !(align - 1)) - offset - address;
    if before != 0 {
        libc::munmap(start, before);
    }
    if before != align {
        libc::munmap(start.add(before + size), align - before);
    }
    MAPPED.fetch_add(1, Ordering::Relaxed);
    start.add(before).cast()
}

/// All that is still there of one piece of `map_aligned`.
pub unsafe fn unmap(start: *mut u8, size: usize) {
    MAPPED.fetch_sub(1, Ordering::Relaxed);
    libc::munmap(start.cast(), size);
}

/// Whether there was room for one more.
unsafe fn add(segment: *mut Segment) -> bool {
    let store = store();
    let mut index = 0;
    while index < (*store).count && !(*entry(index)).segment.is_null() {
        index += 1;
    }
    if index == MOST_SEGMENTS {
        return false;
    }
    if index == (*store).count {
        (*store).count += 1;
    }
    (*segment).index = index;
    *entry(index) = Entry { segment, longest: 0, used: FIRST };
    has_run(index, PAGES - FIRST);
    true
}

/// This segment has so many free pages in a row now.
#[inline]
unsafe fn has_run(index: usize, pages: usize) {
    let longest = &raw mut (*entry(index)).longest;
    if pages <= *longest {
        return;
    }
    *longest = pages;
    let starts = (&raw mut (*store()).starts).cast::<usize>();
    for power in 0..pages.ilog2() as usize + 1 {
        if *starts.add(power) > index {
            *starts.add(power) = index;
        }
    }
}

// ------------------------------------------------------------------------------------------------- giving back

/// How many runs go back to the kernel at a time.
const MOST_GIVEN: usize = 64;

#[derive(Clone, Copy)]
struct Given {
    segment: *mut Segment,
    first: usize,
    /// 0: all of the segment.
    pages: usize,
    is_stuck: bool,
}

/// These pages are free from now on. Whether they are idle is up to the caller.
unsafe fn release(segment: *mut Segment, first: usize, pages: usize) {
    let used = used(segment);
    clear(used, first, pages);
    (*entry((*segment).index)).used -= pages;
    has_run((*segment).index, next(used, 0, first + pages) - behind_last(used, first));
}

unsafe fn most_idle() -> usize {
    let most = LEAST_IDLE + ((*store()).used >> IDLE_SHIFT);
    if most < (*store()).stuck { (*store()).stuck } else { most }
}

/// Takes idle pages until no more than `left` are left, as if they were used, beginning at the last segments. Says how many runs these are.
unsafe fn choose(given: *mut Given, left: usize) -> usize {
    let store = store();
    let mut count = 0;
    let mut index = (*store).count;
    while index > 0 && count < MOST_GIVEN && (*store).idle > left {
        index -= 1;
        let it = entry(index);
        let segment = (*it).segment;
        if segment.is_null() {
            continue;
        }
        if (*it).used == FIRST {
            (*store).idle -= count_of(touched(segment), FIRST, PAGES - FIRST);
            *it = Entry { segment: core::ptr::null_mut(), longest: 0, used: 0 };
            while (*store).count > 0 && (*entry((*store).count - 1)).segment.is_null() {
                (*store).count -= 1;
            }
            *given.add(count) = Given { segment, first: 0, pages: 0, is_stuck: false };
            count += 1;
            continue;
        }
        let mut at = FIRST;
        while count < MOST_GIVEN && (*store).idle > left {
            // The next page that is free, and touched.
            at = next(used(segment), u64::MAX, at);
            if at == PAGES {
                break;
            }
            let end = next(used(segment), 0, at);
            let first = next(touched(segment), 0, at);
            if first >= end {
                at = end;
                continue;
            }
            let behind = next(touched(segment), u64::MAX, first);
            let end = if behind < end { behind } else { end };
            set(used(segment), first, end - first);
            clear(touched(segment), first, end - first);
            (*it).used += end - first;
            (*store).idle -= end - first;
            *given.add(count) = Given { segment, first, pages: end - first, is_stuck: false };
            count += 1;
            at = end;
        }
    }
    count
}

/// Without the lock, since the kernel takes some microseconds for it. Says whether it has taken all: it doesn't take what the program has locked (`mlockall`).
#[cold]
#[inline(never)]
unsafe fn give(given: *mut Given, count: usize) -> bool {
    let before = *errno();
    for i in 0..count {
        let it = given.add(i);
        if (*it).pages == 0 {
            unmap(page_of((*it).segment, 0).cast(), SEGMENT);
        } else {
            (*it).is_stuck = libc::madvise(page_of((*it).segment, (*it).first), (*it).pages * PAGE, libc::MADV_DONTNEED) != 0;
        }
    }
    *errno() = before;
    lock();
    let store = store();
    let mut is_stuck = false;
    for i in 0..count {
        let it = *given.add(i);
        if it.pages == 0 {
            continue;
        }
        if it.is_stuck {
            is_stuck = true;
            set(touched(it.segment), it.first, it.pages);
            (*store).idle += it.pages;
        }
        release(it.segment, it.first, it.pages);
    }
    if is_stuck {
        // Not the same again with each `free`.
        (*store).stuck = (*store).idle * 2;
    }
    unlock();
    !is_stuck
}

/// Gives back idle pages until no more than `left` are left. Says whether that did anything.
#[inline(always)]
unsafe fn shrink_to(left: usize) -> bool {
    let mut given = core::mem::MaybeUninit::<[Given; MOST_GIVEN]>::uninit();
    let given = given.as_mut_ptr().cast::<Given>();
    let count = choose(given, left);
    unlock();
    count != 0 && give(given, count)
}

/// Everything that is free goes back to the kernel.
#[cold]
#[inline(never)]
pub unsafe fn trim() {
    loop {
        lock();
        if (*store()).idle == 0 {
            return unlock();
        }
        if !shrink_to(0) {
            return;
        }
    }
}

#[inline(always)]
fn segment_of(inside: *const c_void) -> *mut Segment {
    (inside as usize & !(SEGMENT - 1)).wrapping_add(HEADER) as *mut Segment
}

#[inline(always)]
unsafe fn page_of(segment: *mut Segment, page: usize) -> *mut c_void {
    segment.cast::<c_void>().sub(HEADER).add(page * PAGE)
}

/// This isn't a block. A signal's handler may want one, so nobody has the lock when the program ends.
#[cold]
#[inline(never)]
fn end() -> ! {
    unlock();
    trap()
}

/// Ends the program if this isn't one of our segments.
#[inline(always)]
unsafe fn look_at(segment: *mut Segment) {
    if (*segment).index >= (*store()).count || (*entry((*segment).index)).segment != segment {
        end();
    }
}

/// Ends the program if this isn't a block.
#[inline(never)]
pub unsafe fn free(block: *mut c_void) {
    let (segment, first) = (segment_of(block), block as usize % SEGMENT / PAGE);
    lock();
    look_at(segment);
    let pages = *length(segment, first) as usize;
    if pages == 0 || block as usize % PAGE != 0 {
        end();
    }
    *length(segment, first) = 0;
    release(segment, first, pages);
    let store = store();
    (*store).used -= pages;
    (*store).idle += pages;
    let most = most_idle();
    if (*store).idle <= most {
        return unlock();
    }
    shrink_to(most - most / 4);
}

/// How many bytes the block has.
pub unsafe fn room_of(block: *const c_void) -> usize {
    *length(segment_of(block), block as usize % SEGMENT / PAGE) as usize * PAGE
}

/// Whether the block has room for `size` bytes now, and not much more, where it is.
pub unsafe fn resize(block: *mut c_void, size: usize) -> bool {
    let (segment, first) = (segment_of(block), block as usize % SEGMENT / PAGE);
    let pages = (size + PAGE - 1) / PAGE;
    lock();
    look_at(segment);
    let old = *length(segment, first) as usize;
    if old == 0 || block as usize % PAGE != 0 {
        end();
    }
    if pages < old {
        release(segment, first + pages, old - pages);
        (*store()).used -= old - pages;
        (*store()).idle += old - pages;
    } else if pages > old {
        if next(used(segment), 0, first + old) - first < pages {
            unlock();
            return false;
        }
        take(segment, first + old, pages - old);
    }
    *length(segment, first) = pages as u16;
    unlock();
    true
}
