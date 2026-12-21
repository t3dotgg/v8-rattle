// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/shared_coverage.cc, experimental/redline/engine/shared_coverage.h

use crate::experimental::redline::base::log::string_printf;
use crate::experimental::redline::copies::lib::mutex::scoped_lock;
use crate::lib::atomic::{MEMORY_ORDER_ACQ_REL, MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::lib::memory::{UniquePtrArrayUsize, allocator, make_unique_with_n_2};
use crate::lib::mutex::mutex;
use crate::lib::string::string;
use crate::lib::unordered_map::UnorderedMapI32U32;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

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
    pub found_edges: atomic<u32, __atomic_base<u32>>,
    pub flaky_mutex: mutex,
    pub flaky_counts: UnorderedMapI32U32,
    pub suppressed: atomic<usize, __atomic_base<usize>>,
}

impl SharedCoverage {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.flaky_counts.destroy_2();
        self.crash_virgin.destroy();
        self.virgin.destroy();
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
            found_edges: atomic::from_value(0),
            flaky_mutex: mutex::new(),
            flaky_counts: UnorderedMapI32U32::new(),
            suppressed: atomic::from_value(0),
        }
    }

    #[inline]
    pub unsafe fn num_edges(&self) -> u32 { self.num_edges }

    #[inline]
    pub unsafe fn found_edges(&self) -> u32 { self.found_edges.load(MEMORY_ORDER_RELAXED) }

    /// The number of counted edges (1..counted_edges) that reached the flaky
    /// threshold. Like found_edges(), it does not include the other features.
    #[inline]
    pub unsafe fn suppressed_flaky_edges(&self) -> usize { self.suppressed.load(MEMORY_ORDER_RELAXED) }
}

impl rt::Destroy for SharedCoverage {
    #[inline(always)]
    unsafe fn destroy(this: *mut SharedCoverage) { SharedCoverage::destroy(&*this) }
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
        &self,
        num_edges: u32,
        bitmap_size: u32,
        error: Ptr<string>,
        mut counted_edges: u32,
        mut real_edges: u32,
    ) -> bool {
        if counted_edges == 0 || counted_edges > num_edges {
            counted_edges = num_edges;
        }
        if real_edges == 0 || real_edges > num_edges {
            real_edges = num_edges;
        }
        rt::object!(lock = scoped_lock::construct(self.flaky_mutex.p()));
        if self.words != 0 {
            if num_edges != self.num_edges || bitmap_size != self.words.wrapping_mul(8) {
                {
                    rt::object!(string, t = string_printf(c"target reports %u edges but the session was started with %u; are all workers running the same d8?".p(), rt::va!(num_edges, self.num_edges)));
                    error.assign_move(t);
                }
                return false;
            }
            return true;
        }
        if num_edges == 0 || bitmap_size == 0 || bitmap_size % 8 != 0 {
            error.assign_str_2(c"invalid coverage bitmap geometry".p());
            return false;
        }
        self.m().num_edges = num_edges;
        self.m().counted_edges = counted_edges;
        let words = bitmap_size / 8;
        // The words that hold the edges 0..real_edges.
        self.m().edge_words = words.min(real_edges / 64 + 1);
        self.virgin.assign_move(Ptr::to(
            &mut rt::scoped(make_unique_with_n_2::<atomic<usize, __atomic_base<usize>>>(words as usize)).0,
        ));
        self.crash_virgin.assign_move(Ptr::to(
            &mut rt::scoped(make_unique_with_n_2::<atomic<usize, __atomic_base<usize>>>(words as usize)).0,
        ));
        for i in 0..words {
            self.virgin.index(i as usize).store(!0, MEMORY_ORDER_RELAXED);
            self.crash_virgin.index(i as usize).store(!0, MEMORY_ORDER_RELAXED);
        }
        // Edge 0 is never reported; bits beyond num_edges never get set.
        self.virgin.index(0).fetch_and(!1, MEMORY_ORDER_RELAXED);
        self.crash_virgin.index(0).fetch_and(!1, MEMORY_ORDER_RELAXED);
        let tail_bits = num_edges.wrapping_add(1) % 64;
        if tail_bits != 0 {
            let tail_mask: usize = (1usize << tail_bits).wrapping_sub(1);
            self.virgin.index(words.wrapping_sub(1) as usize).fetch_and(tail_mask, MEMORY_ORDER_RELAXED);
            self.crash_virgin.index(words.wrapping_sub(1) as usize).fetch_and(tail_mask, MEMORY_ORDER_RELAXED);
        }
        // Crash deduplication counts only the edges. In the counters layout, the
        // first bucket features are in the last word of the edges.
        let crash_tail_bits = real_edges.wrapping_add(1) % 64;
        if crash_tail_bits != 0 {
            self.crash_virgin
                .index(self.edge_words.wrapping_sub(1) as usize)
                .fetch_and((1usize << crash_tail_bits).wrapping_sub(1), MEMORY_ORDER_RELAXED);
        }
        self.m().words = words; // publishes the state (last)
        true
    }

    /// (found_edges() - suppressed_flaky_edges()) / (counted_edges + 1): the
    /// ratio Fuzzilli reports, without the suppressed flaky edges.
    pub unsafe fn coverage_fraction(&self) -> f64 {
        if self.num_edges == 0 {
            return 0.0;
        }
        // Suppressed flaky edges were claimed but never reached deterministically;
        // they are not coverage.
        let mut found = self.found_edges() as usize;
        let suppressed = self.suppressed_flaky_edges();
        found = if found > suppressed { found.wrapping_sub(suppressed) } else { 0 };
        found as f64 / self.counted_edges.wrapping_add(1) as f64
    }

    /// Claims every edge set in `bitmap` that nobody claimed before and
    /// returns them (strictly increasing). The caller is now responsible for
    /// these edges: it must either add a program for them or Release() them.
    pub unsafe fn claim_new_edges(&self, ret: Ptr<vector<u32, allocator<u32>>>, bitmap: Ptr<u8>) {
        *ret.m() = vector::new();
        let _claimed = rt::guard(ret);
        let mut count: u32 = 0;
        let mut w: u32 = 0;
        while w < self.words {
            'next: {
                let current: usize = bitmap.add(w as usize * 8).cast::<usize>().read_unaligned();
                if current == 0 {
                    break 'next;
                }
                let fresh = current & self.virgin.index(w as usize).load(MEMORY_ORDER_RELAXED);
                if fresh == 0 {
                    break 'next;
                }
                // Clear the bits; whatever was still set in the old value is ours.
                let old = self.virgin.index(w as usize).fetch_and(!fresh, MEMORY_ORDER_ACQ_REL);
                let mut mine = old & fresh;
                while mine != 0 {
                    let bit = rt::ctzll(mine as u64) as u32;
                    let index = w.wrapping_mul(64).wrapping_add(bit);
                    ret.push_back_copy(index);
                    mine &= mine.wrapping_sub(1);
                    if index <= self.counted_edges {
                        count = count.wrapping_add(1);
                    }
                }
            }
            w += 1;
        }
        if count != 0 {
            self.found_edges.fetch_add(count, MEMORY_ORDER_RELAXED);
        }
        core::mem::forget(_claimed);
    }

    /// Whether `bitmap` has unclaimed edges, without claiming them.
    pub unsafe fn has_new_edges(&self, bitmap: Ptr<u8>) -> bool {
        let mut w: u32 = 0;
        while w < self.words {
            'next: {
                let current: usize = bitmap.add(w as usize * 8).cast::<usize>().read_unaligned();
                if current == 0 {
                    break 'next;
                }
                if (current & self.virgin.index(w as usize).load(MEMORY_ORDER_RELAXED)) != 0 {
                    return true;
                }
            }
            w += 1;
        }
        false
    }

    /// Gives claimed edges back (the program reaching them was not kept).
    pub unsafe fn release(&self, edges: Ptr<vector<u32, allocator<u32>>>) {
        let mut count: u32 = 0;
        for edge in rt::values(edges.begin().__i, edges.end().__i) {
            if edge == 0 || edge > self.num_edges {
                continue;
            }
            let bit: usize = 1 << (edge % 64);
            let old = self.virgin.index((edge / 64) as usize).fetch_or(bit, MEMORY_ORDER_ACQ_REL);
            if (old & bit) == 0 && edge <= self.counted_edges {
                count = count.wrapping_add(1);
            }
        }
        if count != 0 {
            self.found_edges.fetch_sub(count, MEMORY_ORDER_RELAXED);
        }
    }

    /// Marks edges as claimed without a program (state import, flaky edges).
    pub unsafe fn mark_seen(&self, edges: Ptr<vector<u32, allocator<u32>>>) {
        let mut count: u32 = 0;
        for edge in rt::values(edges.begin().__i, edges.end().__i) {
            if edge == 0 || edge > self.num_edges {
                continue;
            }
            let bit: usize = 1 << (edge % 64);
            let old = self.virgin.index((edge / 64) as usize).fetch_and(!bit, MEMORY_ORDER_ACQ_REL);
            if (old & bit) != 0 && edge <= self.counted_edges {
                count = count.wrapping_add(1);
            }
        }
        if count != 0 {
            self.found_edges.fetch_add(count, MEMORY_ORDER_RELAXED);
        }
    }

    /// Whether `edge` is currently claimed.
    pub unsafe fn is_seen(&self, edge: u32) -> bool {
        if edge == 0 || edge > self.num_edges {
            return true;
        }
        let bit: usize = 1 << (edge % 64);
        (self.virgin.index((edge / 64) as usize).load(MEMORY_ORDER_RELAXED) & bit) == 0
    }

    /// Number of seen features in [first, last], for the statistics. It scans
    /// the virgin bits.
    pub unsafe fn count_seen(&self, mut first: u32, mut last: u32) -> u32 {
        let mut count: u32 = 0;
        if first == 0 {
            first = 1;
        }
        if last > self.num_edges {
            last = self.num_edges;
        }
        let mut index = first;
        while index <= last {
            let w = index / 64;
            let seen = !self.virgin.index(w as usize).load(MEMORY_ORDER_RELAXED);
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
    pub unsafe fn claim_new_crash_edges(&self, bitmap: Ptr<u8>) -> bool {
        let mut any = false;
        let mut w: u32 = 0;
        while w < self.edge_words {
            'next: {
                let current: usize = bitmap.add(w as usize * 8).cast::<usize>().read_unaligned();
                if current == 0 {
                    break 'next;
                }
                let fresh = current & self.crash_virgin.index(w as usize).load(MEMORY_ORDER_RELAXED);
                if fresh == 0 {
                    break 'next;
                }
                let old = self.crash_virgin.index(w as usize).fetch_and(!fresh, MEMORY_ORDER_ACQ_REL);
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
    pub unsafe fn record_flaky(&self, edge: u32, threshold: i32) -> bool {
        rt::object!(lock = scoped_lock::construct(self.flaky_mutex.p()));
        let p = self.flaky_counts.index_copy_2(edge.p());
        *p.m() = (*p).wrapping_add(1);
        let count = *p;
        // found_edges() counts only the counted edges. Thus only a counted edge can
        // make coverage_fraction() smaller.
        if count == threshold && edge <= self.counted_edges {
            self.suppressed.fetch_add(1, MEMORY_ORDER_RELAXED);
        }
        count >= threshold
    }
}
