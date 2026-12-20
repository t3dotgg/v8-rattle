//! Blocks of up to 8 KB, for heap.rs: where all threads get them, and where they give them back.
//!
//! Blocks of one size lie in a slab of 64 KB. A thread takes and gives them by the handful and keeps a few of each size (heap.rs), so most calls of `malloc` and `free` don't come here. Nobody
//! has to know which thread a block is from. The heap of Rattle's library has slabs that belong to a thread, and only that one takes back what others have freed. V8's compiler threads allocate
//! what the main thread frees, and then they sleep: programs that compile much had 15 MB in use and 90 MB that waited for some thread.
//!
//! A place that was a slab for one size is never one for another size, and nothing else ever lies there. Only its memory goes back to the kernel. So who still has the address of a freed object
//! finds one of the same size there, as with PartitionAlloc. Only when the kernel has no more memory at all, segments without blocks go back as a whole.

use core::sync::atomic::{AtomicU64, Ordering};

use crate::runs::{self, Lock, PAGE, SEGMENT};
use crate::{Global, c_void, errno, libc, trap};

/// What every block is aligned to, and the largest one.
pub const ALIGN: usize = 16;
pub const SMALL: usize = 8192;

/// The sizes are 16 bytes apart up to this one, and then there are four to each doubling.
const DENSE: usize = 1024;
pub const BINS: usize = 77;

#[inline(always)]
pub fn bin_of(size: usize) -> usize {
    if size <= DENSE {
        return size.wrapping_add(ALIGN - 1) / ALIGN;
    }
    let last = size.wrapping_sub(1);
    let power = 63 - last.leading_zeros();
    last.wrapping_shr(power.wrapping_sub(2)).wrapping_add((power as usize).wrapping_mul(4)).wrapping_add(21)
}

pub const fn size_of_bin(bin: usize) -> usize {
    if bin <= DENSE / ALIGN {
        return bin * ALIGN;
    }
    let step = bin - DENSE / ALIGN - 1;
    (5 + step % 4) * (256 << (step / 4))
}

const SLAB: usize = 64 << 10;
/// Slabs have segments with nothing else in them. The first place has the header.
pub const SLABS: usize = SEGMENT / SLAB;
/// How many places a slab has for a block.
const PLACES: usize = SLAB / ALIGN;

/// What `free` has to know of the blocks in a slab, in one word: from the lowest bit on the limit of `is_start` (16 bits), their bin (7), their size in steps of `ALIGN`, less one (9), and the
/// number of `is_start`. 0: there is no block of a slab here.
#[derive(Clone, Copy)]
pub struct Kind(u64);

static KINDS: [Kind; BINS] = {
    let mut kinds = [Kind(0); BINS];
    let mut bin = 1;
    while bin < BINS {
        let steps = size_of_bin(bin) / ALIGN;
        let limit = PLACES / steps * (u32::MAX as usize % steps + 1);
        kinds[bin] = Kind(((u32::MAX / steps as u32).wrapping_neg() as u64) << 32 | (steps - 1 << 23 | bin << 16 | limit) as u64);
        bin += 1;
    }
    kinds
};

impl Kind {
    /// Of the slab with this block. Any address in a segment is right, also one with runs.
    #[inline(always)]
    pub unsafe fn of(block: *const u8) -> Kind {
        Kind(word_of(block).load(Ordering::Relaxed))
    }

    #[inline(always)]
    pub fn is_none(self) -> bool {
        self.0 == 0
    }

    #[inline(always)]
    pub fn size(self) -> usize {
        ((self.0 >> 23 & 511) as usize + 1) * ALIGN
    }

    #[inline(always)]
    pub fn bin(self) -> usize {
        (self.0 >> 16 & 127) as usize
    }

    /// Whether one of the slab's blocks begins there, without a division. For a size of `n` steps the number is 2^32 less the quotient of 2^32 - 1 and `n`. In 32 bits, `k * n` times that is
    /// `k` times the rest and one. The limit is that for the place behind the last block, at most `PLACES`. What isn't a multiple of `n` gives more than 2^32 / `n` - 1.
    #[inline(always)]
    pub fn is_start(self, block: *const u8) -> bool {
        // The four bits that have to be 0 come to the front, so one comparison sees them.
        let at = (block as usize & (SLAB - 1)).rotate_right(ALIGN.trailing_zeros());
        at < PLACES && (at as u32).wrapping_mul((self.0 >> 32) as u32) < (self.0 & 0xffff) as u32
    }
}

/// A segment with runs has only the first part, which is 0 there.
#[repr(C)]
struct Header {
    /// Each `free` reads this, so nothing that changes often lies beside it.
    kinds: [u64; SLABS],
    slabs: [Slab; SLABS],
    /// How many of its slabs have blocks, or are on their way to the kernel.
    used: usize,
    /// The segment that came before it.
    before: *mut Header,
}
const _: () = assert!(size_of::<Header>() <= PAGE);

#[inline(always)]
fn header_of(inside: *const u8) -> *mut Header {
    (inside as usize & !(SEGMENT - 1)).wrapping_add(runs::HEADER) as *mut Header
}

#[inline(always)]
unsafe fn word_of(inside: *const u8) -> &'static AtomicU64 {
    &*header_of(inside).cast::<AtomicU64>().add(inside as usize % SEGMENT / SLAB)
}

#[inline(always)]
unsafe fn slab_of(inside: *const u8) -> *mut Slab {
    (&raw mut (*header_of(inside)).slabs).cast::<Slab>().add(inside as usize % SEGMENT / SLAB)
}

// ------------------------------------------------------------------------------------------------- free blocks

/// A free block. It has the address of the next one twice, the second time mixed with its own. So a write into a freed block is seen before anybody gets a wrong address, and a block that is
/// freed twice is known.
#[repr(C)]
pub struct Free {
    next: *mut Free,
    check: usize,
}

#[inline(always)]
pub unsafe fn link(block: *mut Free, next: *mut Free) {
    (*block).next = next;
    (*block).check = !(block as usize ^ next as usize);
}

#[inline(always)]
pub unsafe fn is_free(block: *mut Free) -> bool {
    (*block).next as usize ^ (*block).check == !(block as usize)
}

/// The next one. The block isn't free any more.
#[inline(always)]
pub unsafe fn take_off(block: *mut Free) -> *mut Free {
    if !is_free(block) {
        trap();
    }
    (*block).check = 0;
    (*block).next
}

/// The next one of a block that stays free.
#[inline(always)]
pub unsafe fn next(block: *mut Free) -> *mut Free {
    if !is_free(block) {
        trap();
    }
    (*block).next
}

// ------------------------------------------------------------------------------------------------- slabs

#[repr(C)]
struct Slab {
    /// Those that were in use before. The others haven't been cut off yet, so nobody has touched them.
    free: *mut Free,
    used: u16,
    /// How many blocks have been cut off, and how many there are in all.
    cut: u16,
    most: u16,
    /// How many of its pages may be resident since it was empty the last time.
    pages: u16,
    size: u32,
    bin: u32,
    /// In a list of its bin: the open ones, or the empty ones (`Empty`).
    previous: *mut Slab,
    next: *mut Slab,
    start: *mut u8,
    /// If it is empty: in the list of all that may be resident.
    older: *mut Slab,
    newer: *mut Slab,
}
const _: () = assert!(size_of::<Slab>() == 64);

#[repr(C, align(64))]
struct Bin {
    lock: Lock,
    /// The slabs that have a free block. The first one is the last that had none, so it is the fullest: the others get empty meanwhile.
    open: *mut Slab,
}
static ALL: Global<[Bin; BINS]> = Global::zeroed();

#[inline(always)]
unsafe fn bin(at: usize) -> *mut Bin {
    crate::Pointer::address(ALL.p()).cast::<Bin>().add(at)
}

/// A child of `fork` finds everything in order, as nobody is at work here.
pub fn lock_all() {
    for at in 0..BINS {
        unsafe { (*bin(at)).lock.lock() };
    }
    unsafe { (*empty()).lock.lock() };
}

pub fn unlock_all() {
    unsafe { (*empty()).lock.unlock() };
    for at in 0..BINS {
        unsafe { (*bin(at)).lock.unlock() };
    }
}

#[inline(always)]
unsafe fn is_open(slab: *mut Slab) -> bool {
    !(*slab).free.is_null() || (*slab).cut < (*slab).most
}

unsafe fn put(it: *mut Bin, slab: *mut Slab) {
    let next = (*it).open;
    (*slab).previous = core::ptr::null_mut();
    (*slab).next = next;
    if !next.is_null() {
        (*next).previous = slab;
    }
    (*it).open = slab;
}

unsafe fn put_away(it: *mut Bin, slab: *mut Slab) {
    let (previous, next) = ((*slab).previous, (*slab).next);
    if previous.is_null() {
        (*it).open = next;
    } else {
        (*previous).next = next;
    }
    if !next.is_null() {
        (*next).previous = previous;
    }
}

/// A slab with nothing in it, or null.
unsafe fn begin(at: usize) -> *mut Slab {
    let slab = take_empty(at);
    if !slab.is_null() {
        let size = size_of_bin(at);
        (*slab).free = core::ptr::null_mut();
        (*slab).used = 0;
        (*slab).cut = 0;
        (*slab).most = (SLAB / size) as u16;
        (*slab).size = size as u32;
        (*slab).bin = at as u32;
        word_of((*slab).start).store(KINDS[at].0, Ordering::Relaxed);
    }
    slab
}

/// This isn't a free block. A signal's handler may want one, so nobody has the lock when the program ends.
#[cold]
#[inline(never)]
unsafe fn end(it: *mut Bin) -> ! {
    (*it).lock.unlock();
    trap()
}

/// Up to `most` blocks, linked to each other, and how many. Null if there is no memory.
#[inline(never)]
pub unsafe fn take(at: usize, most: u32) -> (*mut Free, u32) {
    let it = bin(at);
    (*it).lock.lock();
    let mut slab = (*it).open;
    if slab.is_null() {
        slab = begin(at);
        if slab.is_null() {
            (*it).lock.unlock();
            return (core::ptr::null_mut(), 0);
        }
        put(it, slab);
    }
    let mut first = (*slab).free;
    let mut count = 1;
    if !first.is_null() {
        let mut last = first;
        loop {
            if !is_free(last) {
                end(it);
            }
            let next = (*last).next;
            if count == most || next.is_null() {
                (*slab).free = next;
                break;
            }
            last = next;
            count += 1;
        }
        link(last, core::ptr::null_mut());
    } else {
        let left = ((*slab).most - (*slab).cut) as u32;
        count = if left < most { left } else { most };
        let size = (*slab).size as usize;
        let mut block = (*slab).start.add((*slab).cut as usize * size);
        (*slab).cut += count as u16;
        first = block.cast();
        for _ in 1..count {
            let next = block.add(size);
            link(block.cast(), next.cast());
            block = next;
        }
        link(block.cast(), core::ptr::null_mut());
    }
    (*slab).used += count as u16;
    if !is_open(slab) {
        put_away(it, slab);
    }
    (*it).lock.unlock();
    (first, count)
}

/// These blocks, which are linked to each other, are free for all threads.
#[inline(never)]
pub unsafe fn give(at: usize, first: *mut Free) {
    let it = bin(at);
    let mut without: *mut Slab = core::ptr::null_mut();
    let mut block = first;
    (*it).lock.lock();
    while !block.is_null() {
        if !is_free(block) {
            end(it);
        }
        let next = (*block).next;
        let slab = slab_of(block.cast());
        // Nobody has made this one yet.
        if block as usize % SLAB >= (*slab).cut as usize * (*slab).size as usize {
            end(it);
        }
        if !is_open(slab) {
            put(it, slab);
        }
        link(block, (*slab).free);
        (*slab).free = block;
        (*slab).used -= 1;
        if (*slab).used == 0 {
            put_away(it, slab);
            word_of((*slab).start).store(0, Ordering::Relaxed);
            (*slab).next = without;
            without = slab;
        }
        block = next;
    }
    (*it).lock.unlock();
    while !without.is_null() {
        let slab = without;
        without = (*slab).next;
        give_empty(slab);
    }
}

// ------------------------------------------------------------------------------------------------- empty slabs

/// The slabs with no block in use.
#[repr(C)]
struct Empty {
    lock: Lock,
    /// How many slabs have blocks, and how many pages of the others may be resident.
    used: usize,
    idle: usize,
    /// So many may be idle in any case, since the kernel didn't take what we gave it.
    stuck: usize,
    /// Those that may be resident, by how long they have been empty.
    oldest: *mut Slab,
    newest: *mut Slab,
    /// The newest segment, and how many of its places never were a slab. These are its last ones.
    last: *mut Header,
    left: usize,
    /// For each bin those that may be resident, the newest one first, and those that aren't.
    warm: [*mut Slab; BINS],
    cold: [*mut Slab; BINS],
}
static EMPTY: Global<Empty> = Global::zeroed();

#[inline(always)]
fn empty() -> *mut Empty {
    crate::Pointer::address(EMPTY.p())
}

#[inline(always)]
unsafe fn warm(at: usize) -> *mut *mut Slab {
    (&raw mut (*empty()).warm).cast::<*mut Slab>().add(at)
}

#[inline(always)]
unsafe fn cold(at: usize) -> *mut *mut Slab {
    (&raw mut (*empty()).cold).cast::<*mut Slab>().add(at)
}

/// How many pages may be idle: 4 MB, and an eighth of what slabs with blocks have.
unsafe fn most_idle() -> usize {
    let most = 1024 + ((*empty()).used * (SLAB / PAGE) >> 3);
    if most < (*empty()).stuck { (*empty()).stuck } else { most }
}

unsafe fn make_warm(slab: *mut Slab) {
    let all = empty();
    let first = warm((*slab).bin as usize);
    (*slab).previous = core::ptr::null_mut();
    (*slab).next = *first;
    if !(*first).is_null() {
        (**first).previous = slab;
    }
    *first = slab;
    let newest = (*all).newest;
    (*slab).older = newest;
    (*slab).newer = core::ptr::null_mut();
    if newest.is_null() {
        (*all).oldest = slab;
    } else {
        (*newest).newer = slab;
    }
    (*all).newest = slab;
    (*all).idle += (*slab).pages as usize;
}

unsafe fn end_warm(slab: *mut Slab) {
    let all = empty();
    let (previous, next, older, newer) = ((*slab).previous, (*slab).next, (*slab).older, (*slab).newer);
    if previous.is_null() {
        *warm((*slab).bin as usize) = next;
    } else {
        (*previous).next = next;
    }
    if !next.is_null() {
        (*next).previous = previous;
    }
    if older.is_null() {
        (*all).oldest = newer;
    } else {
        (*older).newer = newer;
    }
    if newer.is_null() {
        (*all).newest = older;
    } else {
        (*newer).older = older;
    }
    (*all).idle -= (*slab).pages as usize;
}

/// One for this bin, or null.
unsafe fn take_empty(at: usize) -> *mut Slab {
    let all = empty();
    (*all).lock.lock();
    let mut slab = *warm(at);
    if !slab.is_null() {
        end_warm(slab);
    } else {
        slab = *cold(at);
        if !slab.is_null() {
            *cold(at) = (*slab).next;
        } else {
            slab = first_time();
        }
    }
    if !slab.is_null() {
        (*all).used += 1;
        (*header_of(slab.cast())).used += 1;
    }
    (*all).lock.unlock();
    slab
}

/// A place that never was a slab. The lock is open for a while if there has to be a new segment.
#[cold]
#[inline(never)]
unsafe fn first_time() -> *mut Slab {
    let all = empty();
    if (*all).left == 0 {
        (*all).lock.unlock();
        let segment = runs::map_segment();
        (*all).lock.lock();
        if (*all).left != 0 {
            // Another thread was here, too.
            if !segment.is_null() {
                runs::unmap(segment, SEGMENT);
            }
        } else if segment.is_null() {
            return core::ptr::null_mut();
        } else {
            let header = header_of(segment);
            (*header).before = (*all).last;
            (*all).last = header;
            (*all).left = SLABS - 1;
        }
    }
    let start = ((*all).last as usize & !(SEGMENT - 1)) as *mut u8;
    let start = start.add((SLABS - (*all).left) * SLAB);
    (*all).left -= 1;
    let slab = slab_of(start);
    (*slab).start = start;
    slab
}

unsafe fn give_empty(slab: *mut Slab) {
    let all = empty();
    let pages = ((*slab).cut as usize * (*slab).size as usize + PAGE - 1) / PAGE;
    (*all).lock.lock();
    if ((*slab).pages as usize) < pages {
        (*slab).pages = pages as u16;
    }
    (*all).used -= 1;
    (*header_of(slab.cast())).used -= 1;
    make_warm(slab);
    let most = most_idle();
    if (*all).idle <= most {
        return (*all).lock.unlock();
    }
    shrink_to(most - most / 4);
}

/// How many slabs go back to the kernel at a time.
const MOST_GIVEN: usize = 64;

/// The memory of slabs goes back, first of the one that has been empty for the longest time, until no more than `left` pages are idle. Opens the lock, since the kernel takes a microsecond for
/// each. Says whether that did anything: the kernel doesn't take what the program has locked (`mlockall`).
#[cold]
#[inline(never)]
unsafe fn shrink_to(left: usize) -> bool {
    let all = empty();
    let mut given = core::mem::MaybeUninit::<[*mut Slab; MOST_GIVEN]>::uninit();
    let given = given.as_mut_ptr().cast::<*mut Slab>();
    let mut count = 0;
    while count < MOST_GIVEN && (*all).idle > left && !(*all).oldest.is_null() {
        let slab = (*all).oldest;
        end_warm(slab);
        (*header_of(slab.cast())).used += 1;
        *given.add(count) = slab;
        count += 1;
    }
    (*all).lock.unlock();
    let before = *errno();
    for i in 0..count {
        let slab = *given.add(i);
        if libc::madvise((*slab).start.cast(), (*slab).pages as usize * PAGE, libc::MADV_DONTNEED) == 0 {
            (*slab).pages = 0;
        }
    }
    *errno() = before;
    let mut is_stuck = false;
    (*all).lock.lock();
    for i in 0..count {
        let slab = *given.add(i);
        (*header_of(slab.cast())).used -= 1;
        if (*slab).pages != 0 {
            is_stuck = true;
            make_warm(slab);
        } else {
            let first = cold((*slab).bin as usize);
            (*slab).next = *first;
            *first = slab;
        }
    }
    if is_stuck {
        // Not the same again with each slab.
        (*all).stuck = (*all).idle * 2;
    }
    (*all).lock.unlock();
    count != 0 && !is_stuck
}

/// The kernel has no more memory. So that of all empty slabs goes back, and segments that have no others go back as a whole.
#[cold]
#[inline(never)]
pub unsafe fn trim() {
    let all = empty();
    loop {
        (*all).lock.lock();
        if (*all).idle == 0 {
            break;
        }
        if !shrink_to(0) {
            return;
        }
    }
    for at in 0..BINS {
        let mut place = cold(at);
        while !(*place).is_null() {
            let slab = *place;
            if (*header_of(slab.cast())).used == 0 {
                *place = (*slab).next;
            } else {
                place = &raw mut (*slab).next;
            }
        }
    }
    let mut place = &raw mut (*all).last;
    while !(*place).is_null() {
        let header = *place;
        if (*header).used != 0 {
            place = &raw mut (*header).before;
            continue;
        }
        *place = (*header).before;
        if place == &raw mut (*all).last {
            (*all).left = 0;
        }
        runs::unmap((header as usize & !(SEGMENT - 1)) as *mut u8, SEGMENT);
    }
    (*all).lock.unlock();
}
