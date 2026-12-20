// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/engine/shared_coverage.cc, experimental/redline/engine/shared_coverage.h

use crate::experimental::redline::base::log::StringPrintf;
use crate::experimental::redline::copies::lib::__memory::unique_ptr::{
    make_unique_atomic_usize_array_0, unique_ptr_atomic_usize_array,
};
use crate::experimental::redline::copies::lib::unordered_map::unordered_map_u32_i32;
use crate::lib::__atomic::atomic::{
    __atomic_base_u32_0, __atomic_base_u32_1, __atomic_base_usize_0, __atomic_base_usize_1, atomic_u32, atomic_usize,
};
use crate::lib::__atomic::memory_order::{memory_order_acq_rel, memory_order_relaxed};
use crate::lib::__mutex::mutex::mutex;
use crate::lib::mutex::scoped_lock_mutex;
use crate::lib::string::string;
use crate::src::copies::lib::__vector::vector::vector_u32;

impl SharedCoverage {
    pub unsafe fn Initialize(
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
        let mut lock = rt::room!(scoped_lock_mutex);
        scoped_lock_mutex::ctor(&raw mut lock, &raw mut (*this).flaky_mutex_);
        let _lock = rt::guard(&raw mut lock);
        if (*this).words_ != 0 {
            if num_edges != (*this).num_edges_ || bitmap_size != (*this).words_.wrapping_mul(8) {
                {
                    rt::temp!(t_1, string);
                    StringPrintf(t_1.p(), c"target reports %u edges but the session was started with %u; are all workers running the same d8?".as_ptr(), rt::va!(num_edges, (*this).num_edges_));
                    string::__Cr_op_assign_string_ref_7549b(error, t_1.live())
                };
                return false;
            }
            return true;
        }
        if num_edges == 0 || bitmap_size == 0 || bitmap_size % 8 != 0 {
            string::op_assign_i8_ptr(error, c"invalid coverage bitmap geometry".as_ptr());
            return false;
        }
        (*this).num_edges_ = num_edges;
        (*this).counted_edges_ = counted_edges;
        let words: u32 = bitmap_size / 8;
        // The words that hold the edges 0..real_edges.
        (*this).edge_words_ = words.min((real_edges / 64).wrapping_add(1));
        unique_ptr_atomic_usize_array::op_assign(
            &raw mut (*this).virgin_,
            &mut rt::scoped(make_unique_atomic_usize_array_0(words as usize)).0,
        );
        unique_ptr_atomic_usize_array::op_assign(
            &raw mut (*this).crash_virgin_,
            &mut rt::scoped(make_unique_atomic_usize_array_0(words as usize)).0,
        );
        for i in 0..words {
            __atomic_base_usize_0::store(
                &raw mut (*(*this).virgin_.op_index(i as usize)).base.base,
                !0,
                memory_order_relaxed,
            );
            __atomic_base_usize_0::store(
                &raw mut (*(*this).crash_virgin_.op_index(i as usize)).base.base,
                !0,
                memory_order_relaxed,
            );
        }
        // Edge 0 is never reported; bits beyond num_edges never get set.
        __atomic_base_usize_1::fetch_and(
            (*this).virgin_.op_index(0) as *mut __atomic_base_usize_1,
            !1,
            memory_order_relaxed,
        );
        __atomic_base_usize_1::fetch_and(
            (*this).crash_virgin_.op_index(0) as *mut __atomic_base_usize_1,
            !1,
            memory_order_relaxed,
        );
        let tail_bits: u32 = num_edges.wrapping_add(1) % 64;
        if tail_bits != 0 {
            let tail_mask: usize = 1usize.wrapping_shl(tail_bits).wrapping_sub(1);
            __atomic_base_usize_1::fetch_and(
                (*this).virgin_.op_index(words.wrapping_sub(1) as usize) as *mut __atomic_base_usize_1,
                tail_mask,
                memory_order_relaxed,
            );
            __atomic_base_usize_1::fetch_and(
                (*this).crash_virgin_.op_index(words.wrapping_sub(1) as usize) as *mut __atomic_base_usize_1,
                tail_mask,
                memory_order_relaxed,
            );
        }
        // Crash deduplication counts only the edges. In the counters layout, the
        // first bucket features are in the last word of the edges.
        let crash_tail_bits: u32 = real_edges.wrapping_add(1) % 64;
        if crash_tail_bits != 0 {
            __atomic_base_usize_1::fetch_and(
                (*this).crash_virgin_.op_index((*this).edge_words_.wrapping_sub(1) as usize)
                    as *mut __atomic_base_usize_1,
                1usize.wrapping_shl(crash_tail_bits).wrapping_sub(1),
                memory_order_relaxed,
            );
        }
        (*this).words_ = words;
        true
    }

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

    pub unsafe fn ClaimNewEdges(ret: *mut vector_u32, this: *mut Self, bitmap: *const u8) {
        *ret = vector_u32::new();
        let _claimed = rt::guard(ret);
        let mut count: u32 = 0;
        let mut w: u32 = 0;
        while w < (*this).words_ {
            'next: {
                let current: usize = (bitmap.add((w as usize).wrapping_mul(8)) as *const usize).read_unaligned();
                if current == 0 {
                    break 'next;
                }
                let fresh: usize = current
                    & __atomic_base_usize_0::load(
                        &raw const (*(*this).virgin_.op_index(w as usize)).base.base,
                        memory_order_relaxed,
                    );
                if fresh == 0 {
                    break 'next;
                }
                // Clear the bits; whatever was still set in the old value is ours.
                let old = __atomic_base_usize_1::fetch_and(
                    (*this).virgin_.op_index(w as usize) as *mut __atomic_base_usize_1,
                    !fresh,
                    memory_order_acq_rel,
                );
                let mut mine: usize = old & fresh;
                while mine != 0 {
                    let bit = rt::ctzll(mine as u64) as u32;
                    let index: u32 = w.wrapping_mul(64).wrapping_add(bit);
                    vector_u32::__Cr_push_back_u32_ref_333f9(ret, &raw const index);
                    mine &= mine.wrapping_sub(1);
                    if index <= (*this).counted_edges_ {
                        count = count.wrapping_add(1);
                    }
                }
            }
            w = w.wrapping_add(1);
        }
        if count != 0 {
            __atomic_base_u32_1::fetch_add(&raw mut (*this).found_edges_.base, count, memory_order_relaxed);
        }
        _claimed.forget();
    }

    pub unsafe fn HasNewEdges(this: *const Self, bitmap: *const u8) -> bool {
        let mut w: u32 = 0;
        while w < (*this).words_ {
            'next: {
                let current: usize = (bitmap.add((w as usize).wrapping_mul(8)) as *const usize).read_unaligned();
                if current == 0 {
                    break 'next;
                }
                if (current
                    & __atomic_base_usize_0::load(
                        &raw const (*(*this).virgin_.op_index(w as usize)).base.base,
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

    pub unsafe fn Release(this: *mut Self, edges: *const vector_u32) {
        let mut count: u32 = 0;
        for edge in rt::values(vector_u32::begin_const(edges).__i_, vector_u32::end_const(edges).__i_) {
            if edge == 0 || edge > (*this).num_edges_ {
                continue;
            }
            let bit: usize = 1usize.wrapping_shl(edge % 64);
            let old = __atomic_base_usize_1::fetch_or(
                (*this).virgin_.op_index((edge / 64) as usize) as *mut __atomic_base_usize_1,
                bit,
                memory_order_acq_rel,
            );
            if (old & bit) == 0 && edge <= (*this).counted_edges_ {
                count = count.wrapping_add(1);
            }
        }
        if count != 0 {
            __atomic_base_u32_1::fetch_sub(&raw mut (*this).found_edges_.base, count, memory_order_relaxed);
        }
    }

    pub unsafe fn MarkSeen(this: *mut Self, edges: *const vector_u32) {
        let mut count: u32 = 0;
        for edge in rt::values(vector_u32::begin_const(edges).__i_, vector_u32::end_const(edges).__i_) {
            if edge == 0 || edge > (*this).num_edges_ {
                continue;
            }
            let bit: usize = 1usize.wrapping_shl(edge % 64);
            let old = __atomic_base_usize_1::fetch_and(
                (*this).virgin_.op_index((edge / 64) as usize) as *mut __atomic_base_usize_1,
                !bit,
                memory_order_acq_rel,
            );
            if (old & bit) != 0 && edge <= (*this).counted_edges_ {
                count = count.wrapping_add(1);
            }
        }
        if count != 0 {
            __atomic_base_u32_1::fetch_add(&raw mut (*this).found_edges_.base, count, memory_order_relaxed);
        }
    }

    pub unsafe fn IsSeen(this: *const Self, edge: u32) -> bool {
        if edge == 0 || edge > (*this).num_edges_ {
            return true;
        }
        let bit: usize = 1usize.wrapping_shl(edge % 64);
        (__atomic_base_usize_0::load(
            &raw const (*(*this).virgin_.op_index((edge / 64) as usize)).base.base,
            memory_order_relaxed,
        ) & bit)
            == 0
    }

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
            let w: u32 = index / 64;
            let seen: usize = !__atomic_base_usize_0::load(
                &raw const (*(*this).virgin_.op_index(w as usize)).base.base,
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

    pub unsafe fn ClaimNewCrashEdges(this: *mut Self, bitmap: *const u8) -> bool {
        let mut any: bool = false;
        let mut w: u32 = 0;
        while w < (*this).edge_words_ {
            'next: {
                let current: usize = (bitmap.add((w as usize).wrapping_mul(8)) as *const usize).read_unaligned();
                if current == 0 {
                    break 'next;
                }
                let fresh: usize = current
                    & __atomic_base_usize_0::load(
                        &raw const (*(*this).crash_virgin_.op_index(w as usize)).base.base,
                        memory_order_relaxed,
                    );
                if fresh == 0 {
                    break 'next;
                }
                let old = __atomic_base_usize_1::fetch_and(
                    (*this).crash_virgin_.op_index(w as usize) as *mut __atomic_base_usize_1,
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

    pub unsafe fn RecordFlaky(this: *mut Self, edge: u32, threshold: i32) -> bool {
        let mut lock = rt::room!(scoped_lock_mutex);
        scoped_lock_mutex::ctor(&raw mut lock, &raw mut (*this).flaky_mutex_);
        let _lock = rt::guard(&raw mut lock);
        let p_1 = unordered_map_u32_i32::op_index(&raw mut (*this).flaky_counts_, &raw const edge);
        *p_1 = (*p_1).wrapping_add(1);
        let count: i32 = *p_1;
        // found_edges() counts only the counted edges. Thus only a counted edge can
        // make coverage_fraction() smaller.
        if count == threshold && edge <= (*this).counted_edges_ {
            __atomic_base_usize_1::fetch_add(&raw mut (*this).suppressed_.base, 1, memory_order_relaxed);
        }
        count >= threshold
    }
}

// Coverage bookkeeping shared by all workers of a fuzzing session: which
// edges some corpus program already reaches ("virgin bits", one bit per
// edge, set while unseen), which edges some crash already reached, and how
// often each edge failed a determinism check.
//
// Every worker owns a target process with its own bitmap (CoverageMap); the
// bitmaps are scanned against this shared state. Claiming is atomic per
// 64-bit word, so two workers that reach the same new edge at the same time
// never both consider it new.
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
        unordered_map_u32_i32::dtor(&raw mut (*this).flaky_counts_);
        unique_ptr_atomic_usize_array::dtor(&raw mut (*this).crash_virgin_);
        unique_ptr_atomic_usize_array::dtor(&raw mut (*this).virgin_);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            num_edges_: 0,
            counted_edges_: 0,
            words_: 0,
            edge_words_: 0,
            virgin_: unique_ptr_atomic_usize_array::new_b4c1(),
            crash_virgin_: unique_ptr_atomic_usize_array::new_b4c1(),
            found_edges_: atomic_u32::new_u32(0),
            flaky_mutex_: mutex::new(),
            flaky_counts_: unordered_map_u32_i32::new(),
            suppressed_: atomic_usize::new_usize(0),
        }
    }

    #[inline]
    pub unsafe fn num_edges(this: *const Self) -> u32 { (*this).num_edges_ }

    #[inline]
    pub unsafe fn found_edges(this: *const Self) -> u32 {
        __atomic_base_u32_0::load(&raw const (*this).found_edges_.base.base, memory_order_relaxed)
    }

    // The number of counted edges (1..counted_edges) that reached the flaky
    // threshold. Like found_edges(), it does not include the other features.
    #[inline]
    pub unsafe fn suppressed_flaky_edges(this: *const Self) -> usize {
        __atomic_base_usize_0::load(&raw const (*this).suppressed_.base.base, memory_order_relaxed)
    }
}
