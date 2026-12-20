// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/shared_coverage.cc, experimental/redline/engine/shared_coverage.h

use crate::experimental::redline::base::log::string_printf;
use crate::experimental::redline::copies::lib::mutex::scoped_lock;
use crate::lib::atomic::{
    AtomicBaseTrue, MEMORY_ORDER_ACQ_REL, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, atomic,
};
use crate::lib::memory::{UniquePtrArrayUsize, allocator, make_unique_with_n_2};
use crate::lib::mutex::mutex;
use crate::lib::string::string;
use crate::lib::unordered_map::UnorderedMapI32U32;
use crate::lib::vector::vector;

/// Coverage bookkeeping shared by all workers of a fuzzing session: which
/// edges some corpus program already reaches ("virgin bits", one bit per
/// edge, set while unseen), which edges some crash already reached, and how
/// often each edge failed a determinism check.
///
/// Every worker owns a target process with its own bitmap (CoverageMap); the
/// bitmaps are scanned against this shared state. Claiming is atomic per
/// 64-bit word, so two workers that reach the same new edge at the same time
/// never both consider it new.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedCoverage {
    pub num_edges: u32,
    pub counted_edges: u32,
    pub words: u32,
    pub edge_words: u32,
    pub virgin: UniquePtrArrayUsize,
    pub crash_virgin: UniquePtrArrayUsize,
    pub found_edges: atomic<u32, AtomicBaseTrue<u32>>,
    pub flaky_mutex: mutex,
    pub flaky_counts: UnorderedMapI32U32,
    pub suppressed: atomic<usize, AtomicBaseTrue<usize>>,
}

impl SharedCoverage {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedMapI32U32::destroy(&raw mut (*this).flaky_counts);
        UniquePtrArrayUsize::destroy(&raw mut (*this).crash_virgin);
        UniquePtrArrayUsize::destroy(&raw mut (*this).virgin);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            num_edges: 0,
            counted_edges: 0,
            words: 0,
            edge_words: 0,
            virgin: UniquePtrArrayUsize::new(),
            crash_virgin: UniquePtrArrayUsize::new(),
            found_edges: atomic::<u32, AtomicBaseTrue<u32>>::from_d(0),
            flaky_mutex: mutex::new(),
            flaky_counts: UnorderedMapI32U32::new(),
            suppressed: atomic::<usize, AtomicBaseTrue<usize>>::from_d(0),
        }
    }

    #[inline]
    pub unsafe fn num_edges(this: *const Self) -> u32 { (*this).num_edges }

    #[inline]
    pub unsafe fn found_edges(this: *const Self) -> u32 {
        __atomic_base::<u32, __cxx_atomic_base_impl<u32>>::load(
            &raw const (*this).found_edges.base.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    /// The number of counted edges (1..counted_edges) that reached the flaky
    /// threshold. Like found_edges(), it does not include the other features.
    #[inline]
    pub unsafe fn suppressed_flaky_edges(this: *const Self) -> usize {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*this).suppressed.base.base,
            MEMORY_ORDER_RELAXED,
        )
    }
}

impl rt::Destroy for SharedCoverage {
    #[inline(always)]
    unsafe fn destroy(this: *mut SharedCoverage) { SharedCoverage::destroy(this) }
}

impl SharedCoverage {
    /// Called by every worker after its target started. The first call sizes
    /// the state; later calls only check that the target is the same binary.
    /// `num_edges` is the size of the feature index space (CoverageMap::
    /// num_edges()). Only features 1..counted_edges count for found_edges() and
    /// coverage_fraction(). Crash deduplication reads only the edges
    /// 1..real_edges (CoverageMap::real_edges()), not the bucket features. Zero
    /// means num_edges.
    pub unsafe fn initialize(
        this: *mut Self,
        num_edges: u32,
        bitmap_size: u32,
        error: *mut string,
        mut counted_edges: u32,
        mut real_edges: u32,
    ) -> bool {
        if counted_edges == 0 || counted_edges > num_edges {
            counted_edges = num_edges;
        }
        if real_edges == 0 || real_edges > num_edges {
            real_edges = num_edges;
        }
        rt::object!(lock = scoped_lock::construct(&raw mut (*this).flaky_mutex));
        if (*this).words != 0 {
            if num_edges != (*this).num_edges || bitmap_size != (*this).words.wrapping_mul(8) {
                {
                    rt::temp!(t, string);
                    string_printf(t.p(), c"target reports %u edges but the session was started with %u; are all workers running the same d8?".as_ptr(), rt::va!(num_edges, (*this).num_edges));
                    string::assign_move(error, t.live());
                }
                return false;
            }
            return true;
        }
        if num_edges == 0 || bitmap_size == 0 || bitmap_size % 8 != 0 {
            string::assign_str_2(error, c"invalid coverage bitmap geometry".as_ptr());
            return false;
        }
        (*this).num_edges = num_edges;
        (*this).counted_edges = counted_edges;
        let words = bitmap_size / 8;
        // The words that hold the edges 0..real_edges.
        (*this).edge_words = words.min(real_edges / 64 + 1);
        UniquePtrArrayUsize::assign_move(
            &raw mut (*this).virgin,
            &mut rt::scoped(make_unique_with_n_2::<atomic<usize, AtomicBaseTrue<usize>>>(words as usize)).0,
        );
        UniquePtrArrayUsize::assign_move(
            &raw mut (*this).crash_virgin,
            &mut rt::scoped(make_unique_with_n_2::<atomic<usize, AtomicBaseTrue<usize>>>(words as usize)).0,
        );
        for i in 0..words {
            __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::store(
                (*this).virgin.index(i as usize) as *mut __atomic_base<usize, __cxx_atomic_base_impl<usize>>,
                !0,
                MEMORY_ORDER_RELAXED,
            );
            __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::store(
                (*this).crash_virgin.index(i as usize) as *mut __atomic_base<usize, __cxx_atomic_base_impl<usize>>,
                !0,
                MEMORY_ORDER_RELAXED,
            );
        }
        // Edge 0 is never reported; bits beyond num_edges never get set.
        AtomicBaseTrue::<usize>::fetch_and(
            (*this).virgin.index(0) as *mut AtomicBaseTrue<usize>,
            !1,
            MEMORY_ORDER_RELAXED,
        );
        AtomicBaseTrue::<usize>::fetch_and(
            (*this).crash_virgin.index(0) as *mut AtomicBaseTrue<usize>,
            !1,
            MEMORY_ORDER_RELAXED,
        );
        let tail_bits = num_edges.wrapping_add(1) % 64;
        if tail_bits != 0 {
            let tail_mask: usize = (1usize << tail_bits).wrapping_sub(1);
            AtomicBaseTrue::<usize>::fetch_and(
                (*this).virgin.index(words.wrapping_sub(1) as usize) as *mut AtomicBaseTrue<usize>,
                tail_mask,
                MEMORY_ORDER_RELAXED,
            );
            AtomicBaseTrue::<usize>::fetch_and(
                (*this).crash_virgin.index(words.wrapping_sub(1) as usize) as *mut AtomicBaseTrue<usize>,
                tail_mask,
                MEMORY_ORDER_RELAXED,
            );
        }
        // Crash deduplication counts only the edges. In the counters layout, the
        // first bucket features are in the last word of the edges.
        let crash_tail_bits = real_edges.wrapping_add(1) % 64;
        if crash_tail_bits != 0 {
            AtomicBaseTrue::<usize>::fetch_and(
                (*this).crash_virgin.index((*this).edge_words.wrapping_sub(1) as usize) as *mut AtomicBaseTrue<usize>,
                (1usize << crash_tail_bits).wrapping_sub(1),
                MEMORY_ORDER_RELAXED,
            );
        }
        (*this).words = words; // publishes the state (last)
        true
    }

    /// (found_edges() - suppressed_flaky_edges()) / (counted_edges + 1): the
    /// ratio Fuzzilli reports, without the suppressed flaky edges.
    pub unsafe fn coverage_fraction(this: *const Self) -> f64 {
        if (*this).num_edges == 0 {
            return 0.0;
        }
        // Suppressed flaky edges were claimed but never reached deterministically;
        // they are not coverage.
        let mut found = Self::found_edges(this) as usize;
        let suppressed = Self::suppressed_flaky_edges(this);
        found = if found > suppressed { found.wrapping_sub(suppressed) } else { 0 };
        found as f64 / (*this).counted_edges.wrapping_add(1) as f64
    }

    /// Claims every edge set in `bitmap` that nobody claimed before and
    /// returns them (strictly increasing). The caller is now responsible for
    /// these edges: it must either add a program for them or Release() them.
    pub unsafe fn claim_new_edges(ret: *mut vector<u32, allocator<u32>>, this: *mut Self, bitmap: *const u8) {
        *ret = vector::<u32, allocator<u32>>::new();
        let _claimed = rt::guard(ret);
        let mut count: u32 = 0;
        let mut w: u32 = 0;
        while w < (*this).words {
            'next: {
                let current: usize = (bitmap.add(w as usize * 8) as *const usize).read_unaligned();
                if current == 0 {
                    break 'next;
                }
                let fresh = current
                    & __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                        (*this).virgin.index(w as usize) as *const __atomic_base<usize, __cxx_atomic_base_impl<usize>>,
                        MEMORY_ORDER_RELAXED,
                    );
                if fresh == 0 {
                    break 'next;
                }
                // Clear the bits; whatever was still set in the old value is ours.
                let old = AtomicBaseTrue::<usize>::fetch_and(
                    (*this).virgin.index(w as usize) as *mut AtomicBaseTrue<usize>,
                    !fresh,
                    MEMORY_ORDER_ACQ_REL,
                );
                let mut mine = old & fresh;
                while mine != 0 {
                    let bit = rt::ctzll(mine as u64) as u32;
                    let index = w.wrapping_mul(64).wrapping_add(bit);
                    vector::<u32, allocator<u32>>::push_back_copy(ret, index);
                    mine &= mine.wrapping_sub(1);
                    if index <= (*this).counted_edges {
                        count = count.wrapping_add(1);
                    }
                }
            }
            w += 1;
        }
        if count != 0 {
            AtomicBaseTrue::<u32>::fetch_add(&raw mut (*this).found_edges.base, count, MEMORY_ORDER_RELAXED);
        }
        core::mem::forget(_claimed);
    }

    /// Whether `bitmap` has unclaimed edges, without claiming them.
    pub unsafe fn has_new_edges(this: *const Self, bitmap: *const u8) -> bool {
        let mut w: u32 = 0;
        while w < (*this).words {
            'next: {
                let current: usize = (bitmap.add(w as usize * 8) as *const usize).read_unaligned();
                if current == 0 {
                    break 'next;
                }
                if (current
                    & __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                        (*this).virgin.index(w as usize) as *const __atomic_base<usize, __cxx_atomic_base_impl<usize>>,
                        MEMORY_ORDER_RELAXED,
                    ))
                    != 0
                {
                    return true;
                }
            }
            w += 1;
        }
        false
    }

    /// Gives claimed edges back (the program reaching them was not kept).
    pub unsafe fn release(this: *mut Self, edges: *const vector<u32, allocator<u32>>) {
        let mut count: u32 = 0;
        for edge in
            rt::values(vector::<u32, allocator<u32>>::begin(edges).__i, vector::<u32, allocator<u32>>::end(edges).__i)
        {
            if edge == 0 || edge > (*this).num_edges {
                continue;
            }
            let bit: usize = 1 << (edge % 64);
            let old = AtomicBaseTrue::<usize>::fetch_or(
                (*this).virgin.index((edge / 64) as usize) as *mut AtomicBaseTrue<usize>,
                bit,
                MEMORY_ORDER_ACQ_REL,
            );
            if (old & bit) == 0 && edge <= (*this).counted_edges {
                count = count.wrapping_add(1);
            }
        }
        if count != 0 {
            AtomicBaseTrue::<u32>::fetch_sub(&raw mut (*this).found_edges.base, count, MEMORY_ORDER_RELAXED);
        }
    }

    /// Marks edges as claimed without a program (state import, flaky edges).
    pub unsafe fn mark_seen(this: *mut Self, edges: *const vector<u32, allocator<u32>>) {
        let mut count: u32 = 0;
        for edge in
            rt::values(vector::<u32, allocator<u32>>::begin(edges).__i, vector::<u32, allocator<u32>>::end(edges).__i)
        {
            if edge == 0 || edge > (*this).num_edges {
                continue;
            }
            let bit: usize = 1 << (edge % 64);
            let old = AtomicBaseTrue::<usize>::fetch_and(
                (*this).virgin.index((edge / 64) as usize) as *mut AtomicBaseTrue<usize>,
                !bit,
                MEMORY_ORDER_ACQ_REL,
            );
            if (old & bit) != 0 && edge <= (*this).counted_edges {
                count = count.wrapping_add(1);
            }
        }
        if count != 0 {
            AtomicBaseTrue::<u32>::fetch_add(&raw mut (*this).found_edges.base, count, MEMORY_ORDER_RELAXED);
        }
    }

    /// Whether `edge` is currently claimed.
    pub unsafe fn is_seen(this: *const Self, edge: u32) -> bool {
        if edge == 0 || edge > (*this).num_edges {
            return true;
        }
        let bit: usize = 1 << (edge % 64);
        (__atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            (*this).virgin.index((edge / 64) as usize) as *const __atomic_base<usize, __cxx_atomic_base_impl<usize>>,
            MEMORY_ORDER_RELAXED,
        ) & bit)
            == 0
    }

    /// Number of seen features in [first, last], for the statistics. It scans
    /// the virgin bits.
    pub unsafe fn count_seen(this: *const Self, mut first: u32, mut last: u32) -> u32 {
        let mut count: u32 = 0;
        if first == 0 {
            first = 1;
        }
        if last > (*this).num_edges {
            last = (*this).num_edges;
        }
        let mut index = first;
        while index <= last {
            let w = index / 64;
            let seen = !__atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                (*this).virgin.index(w as usize) as *const __atomic_base<usize, __cxx_atomic_base_impl<usize>>,
                MEMORY_ORDER_RELAXED,
            );
            if index % 64 == 0 && last.wrapping_sub(index) >= 63 {
                count = count.wrapping_add(rt::popcountll(seen as u64) as u32);
                index = index.wrapping_add(64);
                continue;
            }
            if ((seen >> (index % 64)) & 1) != 0 {
                count = count.wrapping_add(1);
            }
            index = index.wrapping_add(1);
        }
        count
    }

    /// Like claim_new_edges for the crash bits; returns whether the crash reached
    /// edges no earlier crash reached (i.e. it is probably a new crash).
    pub unsafe fn claim_new_crash_edges(this: *mut Self, bitmap: *const u8) -> bool {
        let mut any = false;
        let mut w: u32 = 0;
        while w < (*this).edge_words {
            'next: {
                let current: usize = (bitmap.add(w as usize * 8) as *const usize).read_unaligned();
                if current == 0 {
                    break 'next;
                }
                let fresh = current
                    & __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                        (*this).crash_virgin.index(w as usize)
                            as *const __atomic_base<usize, __cxx_atomic_base_impl<usize>>,
                        MEMORY_ORDER_RELAXED,
                    );
                if fresh == 0 {
                    break 'next;
                }
                let old = AtomicBaseTrue::<usize>::fetch_and(
                    (*this).crash_virgin.index(w as usize) as *mut AtomicBaseTrue<usize>,
                    !fresh,
                    MEMORY_ORDER_ACQ_REL,
                );
                if (old & fresh) != 0 {
                    any = true;
                }
            }
            w += 1;
        }
        any
    }

    /// Records that `edge` was reached by a program but not reproducibly.
    /// Returns true if the edge has now failed `threshold` times: the caller
    /// should keep it claimed (so that it stops costing determinism re-runs)
    /// instead of releasing it.
    pub unsafe fn record_flaky(this: *mut Self, edge: u32, threshold: i32) -> bool {
        rt::object!(lock = scoped_lock::construct(&raw mut (*this).flaky_mutex));
        let p = UnorderedMapI32U32::index_copy_u32(&raw mut (*this).flaky_counts, &raw const edge);
        *p = (*p).wrapping_add(1);
        let count = *p;
        // found_edges() counts only the counted edges. Thus only a counted edge can
        // make coverage_fraction() smaller.
        if count == threshold && edge <= (*this).counted_edges {
            AtomicBaseTrue::<usize>::fetch_add(&raw mut (*this).suppressed.base, 1, MEMORY_ORDER_RELAXED);
        }
        count >= threshold
    }
}
