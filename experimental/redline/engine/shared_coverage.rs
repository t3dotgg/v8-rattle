// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/shared_coverage.cc, experimental/redline/engine/shared_coverage.h

use crate::experimental::redline::base::log::StringPrintf;
use crate::experimental::redline::copies::lib::__memory::unique_ptr::make_unique_atomic_usize_array_0;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr___atomic_base_b8bb1, atomic_u32, atomic_usize};
use crate::lib::__atomic::memory_order::{memory_order_acq_rel, memory_order_relaxed};
use crate::lib::__memory::unique_ptr::unique_ptr_atomic_usize_array;
use crate::lib::__mutex::mutex::mutex;
use crate::lib::__vector::vector::vector_BigO;
use crate::lib::mutex::scoped_lock_mutex;
use crate::lib::string::basic_string;
use crate::lib::unordered_map::unordered_map_u32_i32;

impl SharedCoverage {
    /// Called by every worker after its target started. The first call sizes
    /// the state; later calls only check that the target is the same binary.
    /// `num_edges` is the size of the feature index space (CoverageMap::
    /// num_edges()). Only features 1..counted_edges count for found_edges() and
    /// coverage_fraction(). Crash deduplication reads only the edges
    /// 1..real_edges (CoverageMap::real_edges()), not the bucket features. Zero
    /// means num_edges.
    pub unsafe fn Initialize(
        this: *mut Self,
        num_edges: u32,
        bitmap_size: u32,
        error: *mut basic_string<i8>,
        mut counted_edges: u32,
        mut real_edges: u32,
    ) -> bool {
        if counted_edges == 0 || counted_edges > num_edges {
            counted_edges = num_edges;
        }
        if real_edges == 0 || real_edges > num_edges {
            real_edges = num_edges;
        }
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*this).flaky_mutex_);
        let _lock = rt::guard(lock);
        if (*this).words_ != 0 {
            if num_edges != (*this).num_edges_ || bitmap_size != (*this).words_.wrapping_mul(8) {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    StringPrintf(t_1.p(), c"target reports %u edges but the session was started with %u; are all workers running the same d8?".as_ptr(), rt::va!(num_edges, (*this).num_edges_));
                    <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
                }
                return false;
            }
            return true;
        }
        if num_edges == 0 || bitmap_size == 0 || bitmap_size % 8 != 0 {
            <basic_string<i8>>::op_assign_i8_ptr(error, c"invalid coverage bitmap geometry".as_ptr());
            return false;
        }
        (*this).num_edges_ = num_edges;
        (*this).counted_edges_ = counted_edges;
        let words = bitmap_size / 8;
        // The words that hold the edges 0..real_edges.
        (*this).edge_words_ = words.min((real_edges / 64).wrapping_add(1));
        unique_ptr_atomic_usize_array::__Cr_op_assign_T_2ad63(
            &raw mut (*this).virgin_,
            &mut rt::scoped(make_unique_atomic_usize_array_0(words as usize)).0,
        );
        unique_ptr_atomic_usize_array::__Cr_op_assign_T_2ad63(
            &raw mut (*this).crash_virgin_,
            &mut rt::scoped(make_unique_atomic_usize_array_0(words as usize)).0,
        );
        for i in 0..words {
            <__Cr___atomic_base_65f19<usize>>::store(
                (*this).virgin_.__Cr_op_index_usize_const_49957(i as usize) as *mut __Cr___atomic_base_65f19<usize>,
                !0,
                memory_order_relaxed,
            );
            <__Cr___atomic_base_65f19<usize>>::store(
                (*this).crash_virgin_.__Cr_op_index_usize_const_49957(i as usize)
                    as *mut __Cr___atomic_base_65f19<usize>,
                !0,
                memory_order_relaxed,
            );
        }
        // Edge 0 is never reported; bits beyond num_edges never get set.
        __Cr___atomic_base_b8bb1::<usize>::fetch_and_usize(
            (*this).virgin_.__Cr_op_index_usize_const_49957(0) as *mut __Cr___atomic_base_b8bb1<usize>,
            !1,
            memory_order_relaxed,
        );
        __Cr___atomic_base_b8bb1::<usize>::fetch_and_usize(
            (*this).crash_virgin_.__Cr_op_index_usize_const_49957(0) as *mut __Cr___atomic_base_b8bb1<usize>,
            !1,
            memory_order_relaxed,
        );
        let tail_bits = num_edges.wrapping_add(1) % 64;
        if tail_bits != 0 {
            let tail_mask: usize = 1usize.wrapping_shl(tail_bits).wrapping_sub(1);
            __Cr___atomic_base_b8bb1::<usize>::fetch_and_usize(
                (*this).virgin_.__Cr_op_index_usize_const_49957(words.wrapping_sub(1) as usize)
                    as *mut __Cr___atomic_base_b8bb1<usize>,
                tail_mask,
                memory_order_relaxed,
            );
            __Cr___atomic_base_b8bb1::<usize>::fetch_and_usize(
                (*this).crash_virgin_.__Cr_op_index_usize_const_49957(words.wrapping_sub(1) as usize)
                    as *mut __Cr___atomic_base_b8bb1<usize>,
                tail_mask,
                memory_order_relaxed,
            );
        }
        // Crash deduplication counts only the edges. In the counters layout, the
        // first bucket features are in the last word of the edges.
        let crash_tail_bits = real_edges.wrapping_add(1) % 64;
        if crash_tail_bits != 0 {
            __Cr___atomic_base_b8bb1::<usize>::fetch_and_usize(
                (*this).crash_virgin_.__Cr_op_index_usize_const_49957((*this).edge_words_.wrapping_sub(1) as usize)
                    as *mut __Cr___atomic_base_b8bb1<usize>,
                1usize.wrapping_shl(crash_tail_bits).wrapping_sub(1),
                memory_order_relaxed,
            );
        }
        (*this).words_ = words; // publishes the state (last)
        true
    }

    /// (found_edges() - suppressed_flaky_edges()) / (counted_edges + 1): the
    /// ratio Fuzzilli reports, without the suppressed flaky edges.
    pub unsafe fn coverage_fraction(this: *const Self) -> f64 {
        if (*this).num_edges_ == 0 {
            return 0.0;
        }
        // Suppressed flaky edges were claimed but never reached deterministically;
        // they are not coverage.
        let mut found = Self::found_edges(this) as usize;
        let suppressed = Self::suppressed_flaky_edges(this);
        found = if found > suppressed { found.wrapping_sub(suppressed) } else { 0 };
        found as f64 / (*this).counted_edges_.wrapping_add(1) as f64
    }

    /// Claims every edge set in `bitmap` that nobody claimed before and
    /// returns them (strictly increasing). The caller is now responsible for
    /// these edges: it must either add a program for them or Release() them.
    pub unsafe fn ClaimNewEdges(ret: *mut vector_BigO, this: *mut Self, bitmap: *const u8) {
        *ret = vector_BigO::new();
        let _claimed = rt::guard(ret);
        let mut count: u32 = 0;
        let mut w: u32 = 0;
        while w < (*this).words_ {
            'next: {
                let current: usize = (bitmap.add((w as usize).wrapping_mul(8)) as *const usize).read_unaligned();
                if current == 0 {
                    break 'next;
                }
                let fresh = current
                    & <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                        (*this).virgin_.__Cr_op_index_usize_const_49957(w as usize)
                            as *const __Cr___atomic_base_65f19<usize>,
                        memory_order_relaxed,
                    );
                if fresh == 0 {
                    break 'next;
                }
                // Clear the bits; whatever was still set in the old value is ours.
                let old = __Cr___atomic_base_b8bb1::<usize>::fetch_and_usize(
                    (*this).virgin_.__Cr_op_index_usize_const_49957(w as usize) as *mut __Cr___atomic_base_b8bb1<usize>,
                    !fresh,
                    memory_order_acq_rel,
                );
                let mut mine = old & fresh;
                while mine != 0 {
                    let bit = rt::ctzll(mine as u64) as u32;
                    let index = w.wrapping_mul(64).wrapping_add(bit);
                    vector_BigO::__Cr_push_back_T_7444b(ret, index);
                    mine &= mine.wrapping_sub(1);
                    if index <= (*this).counted_edges_ {
                        count = count.wrapping_add(1);
                    }
                }
            }
            w = w.wrapping_add(1);
        }
        if count != 0 {
            __Cr___atomic_base_b8bb1::<u32>::fetch_add_u32(
                &raw mut (*this).found_edges_.base,
                count,
                memory_order_relaxed,
            );
        }
        core::mem::forget(_claimed);
    }

    /// Whether `bitmap` has unclaimed edges, without claiming them.
    pub unsafe fn HasNewEdges(this: *const Self, bitmap: *const u8) -> bool {
        let mut w: u32 = 0;
        while w < (*this).words_ {
            'next: {
                let current: usize = (bitmap.add((w as usize).wrapping_mul(8)) as *const usize).read_unaligned();
                if current == 0 {
                    break 'next;
                }
                if (current
                    & <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                        (*this).virgin_.__Cr_op_index_usize_const_49957(w as usize)
                            as *const __Cr___atomic_base_65f19<usize>,
                        memory_order_relaxed,
                    ))
                    != 0
                {
                    return true;
                }
            }
            w = w.wrapping_add(1);
        }
        false
    }

    /// Gives claimed edges back (the program reaching them was not kept).
    pub unsafe fn Release(this: *mut Self, edges: *const vector_BigO) {
        let mut count: u32 = 0;
        for edge in rt::values(vector_BigO::begin_const(edges).__i_, vector_BigO::end_const(edges).__i_) {
            if edge == 0 || edge > (*this).num_edges_ {
                continue;
            }
            let bit: usize = 1usize.wrapping_shl(edge % 64);
            let old = __Cr___atomic_base_b8bb1::<usize>::fetch_or_usize(
                (*this).virgin_.__Cr_op_index_usize_const_49957((edge / 64) as usize)
                    as *mut __Cr___atomic_base_b8bb1<usize>,
                bit,
                memory_order_acq_rel,
            );
            if (old & bit) == 0 && edge <= (*this).counted_edges_ {
                count = count.wrapping_add(1);
            }
        }
        if count != 0 {
            __Cr___atomic_base_b8bb1::<u32>::fetch_sub_u32(
                &raw mut (*this).found_edges_.base,
                count,
                memory_order_relaxed,
            );
        }
    }

    /// Marks edges as claimed without a program (state import, flaky edges).
    pub unsafe fn MarkSeen(this: *mut Self, edges: *const vector_BigO) {
        let mut count: u32 = 0;
        for edge in rt::values(vector_BigO::begin_const(edges).__i_, vector_BigO::end_const(edges).__i_) {
            if edge == 0 || edge > (*this).num_edges_ {
                continue;
            }
            let bit: usize = 1usize.wrapping_shl(edge % 64);
            let old = __Cr___atomic_base_b8bb1::<usize>::fetch_and_usize(
                (*this).virgin_.__Cr_op_index_usize_const_49957((edge / 64) as usize)
                    as *mut __Cr___atomic_base_b8bb1<usize>,
                !bit,
                memory_order_acq_rel,
            );
            if (old & bit) != 0 && edge <= (*this).counted_edges_ {
                count = count.wrapping_add(1);
            }
        }
        if count != 0 {
            __Cr___atomic_base_b8bb1::<u32>::fetch_add_u32(
                &raw mut (*this).found_edges_.base,
                count,
                memory_order_relaxed,
            );
        }
    }

    /// Whether `edge` is currently claimed.
    pub unsafe fn IsSeen(this: *const Self, edge: u32) -> bool {
        if edge == 0 || edge > (*this).num_edges_ {
            return true;
        }
        let bit: usize = 1usize.wrapping_shl(edge % 64);
        (<__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
            (*this).virgin_.__Cr_op_index_usize_const_49957((edge / 64) as usize)
                as *const __Cr___atomic_base_65f19<usize>,
            memory_order_relaxed,
        ) & bit)
            == 0
    }

    /// Number of seen features in [first, last], for the statistics. It scans
    /// the virgin bits.
    pub unsafe fn CountSeen(this: *const Self, mut first: u32, mut last: u32) -> u32 {
        let mut count: u32 = 0;
        if first == 0 {
            first = 1;
        }
        if last > (*this).num_edges_ {
            last = (*this).num_edges_;
        }
        let mut index = first;
        while index <= last {
            let w = index / 64;
            let seen = !<__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                (*this).virgin_.__Cr_op_index_usize_const_49957(w as usize) as *const __Cr___atomic_base_65f19<usize>,
                memory_order_relaxed,
            );
            if index % 64 == 0 && last.wrapping_sub(index) >= 63 {
                count = count.wrapping_add(rt::popcountll(seen as u64) as u32);
                index = index.wrapping_add(64);
                continue;
            }
            if (seen.wrapping_shr(index % 64) & 1) != 0 {
                count = count.wrapping_add(1);
            }
            index = index.wrapping_add(1);
        }
        count
    }

    /// Like ClaimNewEdges for the crash bits; returns whether the crash reached
    /// edges no earlier crash reached (i.e. it is probably a new crash).
    pub unsafe fn ClaimNewCrashEdges(this: *mut Self, bitmap: *const u8) -> bool {
        let mut any = false;
        let mut w: u32 = 0;
        while w < (*this).edge_words_ {
            'next: {
                let current: usize = (bitmap.add((w as usize).wrapping_mul(8)) as *const usize).read_unaligned();
                if current == 0 {
                    break 'next;
                }
                let fresh = current
                    & <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
                        (*this).crash_virgin_.__Cr_op_index_usize_const_49957(w as usize)
                            as *const __Cr___atomic_base_65f19<usize>,
                        memory_order_relaxed,
                    );
                if fresh == 0 {
                    break 'next;
                }
                let old = __Cr___atomic_base_b8bb1::<usize>::fetch_and_usize(
                    (*this).crash_virgin_.__Cr_op_index_usize_const_49957(w as usize)
                        as *mut __Cr___atomic_base_b8bb1<usize>,
                    !fresh,
                    memory_order_acq_rel,
                );
                if (old & fresh) != 0 {
                    any = true;
                }
            }
            w = w.wrapping_add(1);
        }
        any
    }

    /// Records that `edge` was reached by a program but not reproducibly.
    /// Returns true if the edge has now failed `threshold` times: the caller
    /// should keep it claimed (so that it stops costing determinism re-runs)
    /// instead of releasing it.
    pub unsafe fn RecordFlaky(this: *mut Self, edge: u32, threshold: i32) -> bool {
        rt::local!(lock, scoped_lock_mutex);
        scoped_lock_mutex::ctor(lock, &raw mut (*this).flaky_mutex_);
        let _lock = rt::guard(lock);
        let p_1 = unordered_map_u32_i32::__Cr_op_index_u32_ref_02796(&raw mut (*this).flaky_counts_, &raw const edge);
        *p_1 = (*p_1).wrapping_add(1);
        let count = *p_1;
        // found_edges() counts only the counted edges. Thus only a counted edge can
        // make coverage_fraction() smaller.
        if count == threshold && edge <= (*this).counted_edges_ {
            __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
                &raw mut (*this).suppressed_.base,
                1,
                memory_order_relaxed,
            );
        }
        count >= threshold
    }
}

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
    pub num_edges_: u32,
    pub counted_edges_: u32,
    pub words_: u32,
    pub edge_words_: u32,
    pub virgin_: unique_ptr_atomic_usize_array,
    pub crash_virgin_: unique_ptr_atomic_usize_array,
    pub found_edges_: atomic_u32,
    pub flaky_mutex_: mutex,
    pub flaky_counts_: unordered_map_u32_i32,
    pub suppressed_: atomic_usize,
}

impl rt::Destroy for SharedCoverage {
    #[inline(always)]
    unsafe fn destroy(this: *mut SharedCoverage) { SharedCoverage::dtor(this) }
}

impl SharedCoverage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unordered_map_u32_i32::__Cr_dtor_0fbf7(&raw mut (*this).flaky_counts_);
        unique_ptr_atomic_usize_array::__Cr_dtor_1d923(&raw mut (*this).crash_virgin_);
        unique_ptr_atomic_usize_array::__Cr_dtor_1d923(&raw mut (*this).virgin_);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            num_edges_: 0,
            counted_edges_: 0,
            words_: 0,
            edge_words_: 0,
            virgin_: unique_ptr_atomic_usize_array::__Cr_new_435_2f58f(),
            crash_virgin_: unique_ptr_atomic_usize_array::__Cr_new_435_2f58f(),
            found_edges_: atomic_u32::__Cr_new_T_c444d(0),
            flaky_mutex_: mutex::new(),
            flaky_counts_: unordered_map_u32_i32::new(),
            suppressed_: atomic_usize::__Cr_new_T_c444d(0),
        }
    }

    #[inline]
    pub unsafe fn num_edges(this: *const Self) -> u32 { (*this).num_edges_ }

    #[inline]
    pub unsafe fn found_edges(this: *const Self) -> u32 {
        <__Cr___atomic_base_65f19<u32>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).found_edges_.base.base,
            memory_order_relaxed,
        )
    }

    /// The number of counted edges (1..counted_edges) that reached the flaky
    /// threshold. Like found_edges(), it does not include the other features.
    #[inline]
    pub unsafe fn suppressed_flaky_edges(this: *const Self) -> usize {
        <__Cr___atomic_base_65f19<usize>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).suppressed_.base.base,
            memory_order_relaxed,
        )
    }
}
