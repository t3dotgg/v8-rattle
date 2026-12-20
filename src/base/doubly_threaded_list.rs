// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/doubly-threaded-list.h

use crate::src::compiler::turboshaft::late_load_elimination_reducer::{BaseListTraits, OffsetListTraits};
use crate::src::compiler::turboshaft::snapshot_table::{
    turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
};
use crate::src::handles::traced_handles::{
    TracedNodeBlock, TracedNodeBlock_BaseListTraits_OverallListTraits, TracedNodeBlock_BaseListTraits_UsableListTraits,
    TracedNodeBlock_BaseListTraits_YoungListTraits,
};

// `DoublyThreadedList` is an intrusive doubly-linked list that threads through
// its nodes, somewhat like `v8::base::ThreadedList`.
//
// Of interest is the fact that instead of having regular next/prev pointers,
// nodes have a regular "next" pointer, but their "prev" pointer contains the
// address of the "next" of the previous element. This way, removing an element
// doesn't require special treatment for the head of the list, and does not
// even require to know the head of the list.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedList_9b7c {
    pub head_: *mut TracedNodeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedList_0d41 {
    pub head_: *mut TracedNodeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedList_e038 {
    pub head_: *mut TracedNodeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedList_b283 {
    pub head_: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedList_ed9f {
    pub head_: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedList_2ad2 {
    pub head_: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedList_49c2 {
    pub head_: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
}

// Since C++17, it is possible to have a sentinel end-iterator that is not an
// iterator itself.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedList_9b7c_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedList_e038_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedList_b283_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedList_ed9f_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedList_2ad2_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedList_49c2_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedList_9b7c_iterator {
    pub curr_: *mut TracedNodeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedList_0d41_iterator {
    pub curr_: *mut TracedNodeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedList_e038_iterator {
    pub curr_: *mut TracedNodeBlock,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedList_b283_iterator {
    pub curr_: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedList_ed9f_iterator {
    pub curr_: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedList_2ad2_iterator {
    pub curr_: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedList_49c2_iterator {
    pub curr_: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
}

impl DoublyThreadedList_9b7c_iterator {
    #[inline]
    pub unsafe fn new(head: *mut TracedNodeBlock) -> Self { Self { curr_: head } }
}

impl DoublyThreadedList_0d41_iterator {
    #[inline]
    pub unsafe fn new(head: *mut TracedNodeBlock) -> Self { Self { curr_: head } }
}

impl DoublyThreadedList_e038_iterator {
    #[inline]
    pub unsafe fn new(head: *mut TracedNodeBlock) -> Self { Self { curr_: head } }
}

impl DoublyThreadedList_b283_iterator {
    #[inline]
    pub unsafe fn new(head: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776) -> Self { Self { curr_: head } }
}

impl DoublyThreadedList_ed9f_iterator {
    #[inline]
    pub unsafe fn new(head: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776) -> Self { Self { curr_: head } }
}

impl DoublyThreadedList_2ad2_iterator {
    #[inline]
    pub unsafe fn new(head: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6) -> Self { Self { curr_: head } }
}

impl DoublyThreadedList_49c2_iterator {
    #[inline]
    pub unsafe fn new(head: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6) -> Self { Self { curr_: head } }
}

impl DoublyThreadedList_9b7c_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut TracedNodeBlock { (*this).curr_ }
}

impl DoublyThreadedList_0d41_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut TracedNodeBlock { (*this).curr_ }
}

impl DoublyThreadedList_e038_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut TracedNodeBlock { (*this).curr_ }
}

impl DoublyThreadedList_b283_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776 { (*this).curr_ }
}

impl DoublyThreadedList_ed9f_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776 { (*this).curr_ }
}

impl DoublyThreadedList_2ad2_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6 { (*this).curr_ }
}

impl DoublyThreadedList_49c2_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6 { (*this).curr_ }
}

impl DoublyThreadedList_9b7c_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).curr_ = *TracedNodeBlock_BaseListTraits_OverallListTraits::next((*this).curr_);
        this
    }
}

impl DoublyThreadedList_e038_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).curr_ = *TracedNodeBlock_BaseListTraits_YoungListTraits::next((*this).curr_);
        this
    }
}

impl DoublyThreadedList_b283_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).curr_ = *BaseListTraits::next((*this).curr_);
        this
    }
}

impl DoublyThreadedList_ed9f_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).curr_ = *OffsetListTraits::next((*this).curr_);
        this
    }
}

impl DoublyThreadedList_2ad2_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).curr_ =
            *crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits::next((*this).curr_);
        this
    }
}

impl DoublyThreadedList_49c2_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).curr_ =
            *crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits::next((*this).curr_);
        this
    }
}

impl DoublyThreadedList_9b7c_iterator {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::op_inc(this);
        tmp
    }
}

impl DoublyThreadedList_e038_iterator {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::op_inc(this);
        tmp
    }
}

impl DoublyThreadedList_9b7c_iterator {
    #[inline]
    pub unsafe fn op_eq(this: *mut Self, p1: DoublyThreadedList_9b7c_end_iterator) -> bool {
        !TracedNodeBlock_BaseListTraits_OverallListTraits::non_empty((*this).curr_)
    }
}

impl DoublyThreadedList_e038_iterator {
    #[inline]
    pub unsafe fn op_eq(this: *mut Self, p1: DoublyThreadedList_e038_end_iterator) -> bool {
        !TracedNodeBlock_BaseListTraits_YoungListTraits::non_empty((*this).curr_)
    }
}

impl DoublyThreadedList_b283_iterator {
    #[inline]
    pub unsafe fn op_eq(this: *mut Self, p1: DoublyThreadedList_b283_end_iterator) -> bool {
        !BaseListTraits::non_empty((*this).curr_)
    }
}

impl DoublyThreadedList_ed9f_iterator {
    #[inline]
    pub unsafe fn op_eq(this: *mut Self, p1: DoublyThreadedList_ed9f_end_iterator) -> bool {
        !OffsetListTraits::non_empty((*this).curr_)
    }
}

impl DoublyThreadedList_2ad2_iterator {
    #[inline]
    pub unsafe fn op_eq(this: *mut Self, p1: DoublyThreadedList_2ad2_end_iterator) -> bool {
        !crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits::non_empty((*this).curr_)
    }
}

impl DoublyThreadedList_49c2_iterator {
    #[inline]
    pub unsafe fn op_eq(this: *mut Self, p1: DoublyThreadedList_49c2_end_iterator) -> bool {
        !crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits::non_empty((*this).curr_)
    }
}

impl DoublyThreadedList_9b7c {
    // Removes `x` from the list. Iterators that are currently on `x` are
    // invalidated. To remove while iterating, use RemoveAt.
    #[inline]
    pub unsafe fn Remove(x: *mut TracedNodeBlock) {
        if (*TracedNodeBlock_BaseListTraits_OverallListTraits::prev(x)).is_null() {
            // {x} already removed from the list.
            return;
        }
        let prev = TracedNodeBlock_BaseListTraits_OverallListTraits::prev(x);
        let next = TracedNodeBlock_BaseListTraits_OverallListTraits::next(x);
        **prev = *next;
        if TracedNodeBlock_BaseListTraits_OverallListTraits::non_empty(*next) {
            *TracedNodeBlock_BaseListTraits_OverallListTraits::prev(*next) = *prev;
        }
        *TracedNodeBlock_BaseListTraits_OverallListTraits::prev(x) = std::ptr::null_mut::<*mut TracedNodeBlock>();
        *TracedNodeBlock_BaseListTraits_OverallListTraits::next(x) = std::ptr::null_mut::<TracedNodeBlock>();
    }
}

impl DoublyThreadedList_0d41 {
    #[inline]
    pub unsafe fn Remove(x: *mut TracedNodeBlock) {
        if (*TracedNodeBlock_BaseListTraits_UsableListTraits::prev(x)).is_null() {
            // {x} already removed from the list.
            return;
        }
        let prev = TracedNodeBlock_BaseListTraits_UsableListTraits::prev(x);
        let next = TracedNodeBlock_BaseListTraits_UsableListTraits::next(x);
        **prev = *next;
        if TracedNodeBlock_BaseListTraits_UsableListTraits::non_empty(*next) {
            *TracedNodeBlock_BaseListTraits_UsableListTraits::prev(*next) = *prev;
        }
        *TracedNodeBlock_BaseListTraits_UsableListTraits::prev(x) = std::ptr::null_mut::<*mut TracedNodeBlock>();
        *TracedNodeBlock_BaseListTraits_UsableListTraits::next(x) = std::ptr::null_mut::<TracedNodeBlock>();
    }
}

impl DoublyThreadedList_e038 {
    #[inline]
    pub unsafe fn Remove(x: *mut TracedNodeBlock) {
        if (*TracedNodeBlock_BaseListTraits_YoungListTraits::prev(x)).is_null() {
            // {x} already removed from the list.
            return;
        }
        let prev = TracedNodeBlock_BaseListTraits_YoungListTraits::prev(x);
        let next = TracedNodeBlock_BaseListTraits_YoungListTraits::next(x);
        **prev = *next;
        if TracedNodeBlock_BaseListTraits_YoungListTraits::non_empty(*next) {
            *TracedNodeBlock_BaseListTraits_YoungListTraits::prev(*next) = *prev;
        }
        *TracedNodeBlock_BaseListTraits_YoungListTraits::prev(x) = std::ptr::null_mut::<*mut TracedNodeBlock>();
        *TracedNodeBlock_BaseListTraits_YoungListTraits::next(x) = std::ptr::null_mut::<TracedNodeBlock>();
    }
}

impl DoublyThreadedList_b283 {
    #[inline]
    pub unsafe fn Remove(x: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776) {
        if (*BaseListTraits::prev(x)).is_null() {
            // {x} already removed from the list.
            return;
        }
        let prev = BaseListTraits::prev(x);
        let next = BaseListTraits::next(x);
        **prev = *next;
        if BaseListTraits::non_empty(*next) {
            *BaseListTraits::prev(*next) = *prev;
        }
        *BaseListTraits::prev(x) = std::ptr::null_mut::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>();
        *BaseListTraits::next(x) = turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new();
    }
}

impl DoublyThreadedList_ed9f {
    #[inline]
    pub unsafe fn Remove(x: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776) {
        if (*OffsetListTraits::prev(x)).is_null() {
            // {x} already removed from the list.
            return;
        }
        let prev = OffsetListTraits::prev(x);
        let next = OffsetListTraits::next(x);
        **prev = *next;
        if OffsetListTraits::non_empty(*next) {
            *OffsetListTraits::prev(*next) = *prev;
        }
        *OffsetListTraits::prev(x) = std::ptr::null_mut::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776>();
        *OffsetListTraits::next(x) = turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new();
    }
}

impl DoublyThreadedList_2ad2 {
    #[inline]
    pub unsafe fn Remove(x: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6) {
        if (*crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits::prev(x)).is_null() {
            // {x} already removed from the list.
            return;
        }
        let prev = crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits::prev(x);
        let next = crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits::next(x);
        **prev = *next;
        if crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits::non_empty(*next) {
            *crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits::prev(*next) = *prev;
        }
        *crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits::prev(x) =
            std::ptr::null_mut::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6>();
        *crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits::next(x) =
            turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::new();
    }
}

impl DoublyThreadedList_49c2 {
    #[inline]
    pub unsafe fn Remove(x: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6) {
        if (*crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits::prev(x)).is_null() {
            // {x} already removed from the list.
            return;
        }
        let prev = crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits::prev(x);
        let next = crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits::next(x);
        **prev = *next;
        if crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits::non_empty(*next) {
            *crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits::prev(*next) = *prev;
        }
        *crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits::prev(x) =
            std::ptr::null_mut::<turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6>();
        *crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits::next(x) =
            turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::new();
    }
}

impl DoublyThreadedList_9b7c {
    #[inline]
    pub unsafe fn new() -> Self { Self { head_: std::ptr::null_mut::<TracedNodeBlock>() } }
}

impl DoublyThreadedList_0d41 {
    #[inline]
    pub unsafe fn new() -> Self { Self { head_: std::ptr::null_mut::<TracedNodeBlock>() } }
}

impl DoublyThreadedList_e038 {
    #[inline]
    pub unsafe fn new() -> Self { Self { head_: std::ptr::null_mut::<TracedNodeBlock>() } }
}

impl DoublyThreadedList_b283 {
    #[inline]
    pub unsafe fn new() -> Self { Self { head_: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new() } }
}

impl DoublyThreadedList_ed9f {
    #[inline]
    pub unsafe fn new() -> Self { Self { head_: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new() } }
}

impl DoublyThreadedList_2ad2 {
    #[inline]
    pub unsafe fn new() -> Self { Self { head_: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::new() } }
}

impl DoublyThreadedList_49c2 {
    #[inline]
    pub unsafe fn new() -> Self { Self { head_: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::new() } }
}

impl DoublyThreadedList_b283 {
    // Defining move constructor so that when resizing container, the prev pointer
    // of the next(head_) doesn't point to the old head_ but rather to the new
    // one.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        (*this).head_ = turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new();
        (*this).head_ = (*other).head_;
        if BaseListTraits::non_empty((*this).head_) {
            *BaseListTraits::prev((*this).head_) = &raw mut (*this).head_;
        }
        (*other).head_ = turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new();
    }
}

impl DoublyThreadedList_ed9f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        (*this).head_ = turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new();
        (*this).head_ = (*other).head_;
        if OffsetListTraits::non_empty((*this).head_) {
            *OffsetListTraits::prev((*this).head_) = &raw mut (*this).head_;
        }
        (*other).head_ = turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new();
    }
}

impl DoublyThreadedList_2ad2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        (*this).head_ = turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::new();
        (*this).head_ = (*other).head_;
        if crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits::non_empty((*this).head_) {
            *crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits::prev((*this).head_) =
                &raw mut (*this).head_;
        }
        (*other).head_ = turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::new();
    }
}

impl DoublyThreadedList_49c2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        (*this).head_ = turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::new();
        (*this).head_ = (*other).head_;
        if crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits::non_empty((*this).head_) {
            *crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits::prev((*this).head_) =
                &raw mut (*this).head_;
        }
        (*other).head_ = turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::new();
    }
}

impl DoublyThreadedList_9b7c {
    // Add `x` at the beginning of the list. `x` will not be visible to any
    // existing iterator. Does not invalidate any existing iterator.
    #[inline]
    pub unsafe fn PushFront(this: *mut Self, x: *mut TracedNodeBlock) {
        *TracedNodeBlock_BaseListTraits_OverallListTraits::next(x) = (*this).head_;
        *TracedNodeBlock_BaseListTraits_OverallListTraits::prev(x) = &raw mut (*this).head_;
        if TracedNodeBlock_BaseListTraits_OverallListTraits::non_empty((*this).head_) {
            *TracedNodeBlock_BaseListTraits_OverallListTraits::prev((*this).head_) =
                TracedNodeBlock_BaseListTraits_OverallListTraits::next(x);
        }
        (*this).head_ = x;
    }
}

impl DoublyThreadedList_0d41 {
    #[inline]
    pub unsafe fn PushFront(this: *mut Self, x: *mut TracedNodeBlock) {
        *TracedNodeBlock_BaseListTraits_UsableListTraits::next(x) = (*this).head_;
        *TracedNodeBlock_BaseListTraits_UsableListTraits::prev(x) = &raw mut (*this).head_;
        if TracedNodeBlock_BaseListTraits_UsableListTraits::non_empty((*this).head_) {
            *TracedNodeBlock_BaseListTraits_UsableListTraits::prev((*this).head_) =
                TracedNodeBlock_BaseListTraits_UsableListTraits::next(x);
        }
        (*this).head_ = x;
    }
}

impl DoublyThreadedList_e038 {
    #[inline]
    pub unsafe fn PushFront(this: *mut Self, x: *mut TracedNodeBlock) {
        *TracedNodeBlock_BaseListTraits_YoungListTraits::next(x) = (*this).head_;
        *TracedNodeBlock_BaseListTraits_YoungListTraits::prev(x) = &raw mut (*this).head_;
        if TracedNodeBlock_BaseListTraits_YoungListTraits::non_empty((*this).head_) {
            *TracedNodeBlock_BaseListTraits_YoungListTraits::prev((*this).head_) =
                TracedNodeBlock_BaseListTraits_YoungListTraits::next(x);
        }
        (*this).head_ = x;
    }
}

impl DoublyThreadedList_b283 {
    #[inline]
    pub unsafe fn PushFront(this: *mut Self, x: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776) {
        *BaseListTraits::next(x) = (*this).head_;
        *BaseListTraits::prev(x) = &raw mut (*this).head_;
        if BaseListTraits::non_empty((*this).head_) {
            *BaseListTraits::prev((*this).head_) = BaseListTraits::next(x);
        }
        (*this).head_ = x;
    }
}

impl DoublyThreadedList_ed9f {
    #[inline]
    pub unsafe fn PushFront(this: *mut Self, x: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776) {
        *OffsetListTraits::next(x) = (*this).head_;
        *OffsetListTraits::prev(x) = &raw mut (*this).head_;
        if OffsetListTraits::non_empty((*this).head_) {
            *OffsetListTraits::prev((*this).head_) = OffsetListTraits::next(x);
        }
        (*this).head_ = x;
    }
}

impl DoublyThreadedList_2ad2 {
    #[inline]
    pub unsafe fn PushFront(this: *mut Self, x: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6) {
        *crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits::next(x) = (*this).head_;
        *crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits::prev(x) =
            &raw mut (*this).head_;
        if crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits::non_empty((*this).head_) {
            *crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits::prev((*this).head_) =
                crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits::next(x);
        }
        (*this).head_ = x;
    }
}

impl DoublyThreadedList_49c2 {
    #[inline]
    pub unsafe fn PushFront(this: *mut Self, x: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6) {
        *crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits::next(x) = (*this).head_;
        *crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits::prev(x) =
            &raw mut (*this).head_;
        if crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits::non_empty((*this).head_) {
            *crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits::prev((*this).head_) =
                crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits::next(x);
        }
        (*this).head_ = x;
    }
}

impl DoublyThreadedList_9b7c {
    #[inline]
    pub unsafe fn Front(this: *const Self) -> *mut TracedNodeBlock {
        DoublyThreadedList_9b7c_iterator::op_deref(&mut Self::begin(this))
    }
}

impl DoublyThreadedList_0d41 {
    #[inline]
    pub unsafe fn Front(this: *const Self) -> *mut TracedNodeBlock {
        DoublyThreadedList_0d41_iterator::op_deref(&mut Self::begin(this))
    }
}

impl DoublyThreadedList_9b7c {
    #[inline]
    pub unsafe fn PopFront(this: *mut Self) { Self::Remove(Self::Front(this)); }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        !TracedNodeBlock_BaseListTraits_OverallListTraits::non_empty((*this).head_)
    }
}

impl DoublyThreadedList_0d41 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        !TracedNodeBlock_BaseListTraits_UsableListTraits::non_empty((*this).head_)
    }
}

impl DoublyThreadedList_e038 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        !TracedNodeBlock_BaseListTraits_YoungListTraits::non_empty((*this).head_)
    }
}

impl DoublyThreadedList_9b7c {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> DoublyThreadedList_9b7c_iterator {
        DoublyThreadedList_9b7c_iterator::new((*this).head_)
    }
}

impl DoublyThreadedList_0d41 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> DoublyThreadedList_0d41_iterator {
        DoublyThreadedList_0d41_iterator::new((*this).head_)
    }
}

impl DoublyThreadedList_e038 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> DoublyThreadedList_e038_iterator {
        DoublyThreadedList_e038_iterator::new((*this).head_)
    }
}

impl DoublyThreadedList_b283 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> DoublyThreadedList_b283_iterator {
        DoublyThreadedList_b283_iterator::new((*this).head_)
    }
}

impl DoublyThreadedList_ed9f {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> DoublyThreadedList_ed9f_iterator {
        DoublyThreadedList_ed9f_iterator::new((*this).head_)
    }
}

impl DoublyThreadedList_2ad2 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> DoublyThreadedList_2ad2_iterator {
        DoublyThreadedList_2ad2_iterator::new((*this).head_)
    }
}

impl DoublyThreadedList_49c2 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> DoublyThreadedList_49c2_iterator {
        DoublyThreadedList_49c2_iterator::new((*this).head_)
    }
}

impl DoublyThreadedList_9b7c {
    #[inline]
    pub unsafe fn end(this: *const Self) -> DoublyThreadedList_9b7c_end_iterator {
        DoublyThreadedList_9b7c_end_iterator { _empty: 0 }
    }
}

impl DoublyThreadedList_e038 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> DoublyThreadedList_e038_end_iterator {
        DoublyThreadedList_e038_end_iterator { _empty: 0 }
    }
}

impl DoublyThreadedList_b283 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> DoublyThreadedList_b283_end_iterator {
        DoublyThreadedList_b283_end_iterator { _empty: 0 }
    }
}

impl DoublyThreadedList_ed9f {
    #[inline]
    pub unsafe fn end(this: *const Self) -> DoublyThreadedList_ed9f_end_iterator {
        DoublyThreadedList_ed9f_end_iterator { _empty: 0 }
    }
}

impl DoublyThreadedList_2ad2 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> DoublyThreadedList_2ad2_end_iterator {
        DoublyThreadedList_2ad2_end_iterator { _empty: 0 }
    }
}

impl DoublyThreadedList_49c2 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> DoublyThreadedList_49c2_end_iterator {
        DoublyThreadedList_49c2_end_iterator { _empty: 0 }
    }
}

impl DoublyThreadedList_e038 {
    // Removes the element at `it`, and make `it` point to the next element.
    // Iterators on the same element as `it` are invalidated. Other iterators are
    // not affected.
    #[inline]
    pub unsafe fn RemoveAt(
        this: *mut Self,
        it: *mut DoublyThreadedList_e038_iterator,
    ) -> DoublyThreadedList_e038_iterator {
        let curr = DoublyThreadedList_e038_iterator::op_deref(it);
        let next = *TracedNodeBlock_BaseListTraits_YoungListTraits::next(curr);
        Self::Remove(curr);
        DoublyThreadedList_e038_iterator::new(next)
    }
}

impl DoublyThreadedList_b283 {
    #[inline]
    pub unsafe fn RemoveAt(
        this: *mut Self,
        it: *mut DoublyThreadedList_b283_iterator,
    ) -> DoublyThreadedList_b283_iterator {
        let curr = DoublyThreadedList_b283_iterator::op_deref(it);
        let next = *BaseListTraits::next(curr);
        Self::Remove(curr);
        DoublyThreadedList_b283_iterator::new(next)
    }
}

impl DoublyThreadedList_ed9f {
    #[inline]
    pub unsafe fn RemoveAt(
        this: *mut Self,
        it: *mut DoublyThreadedList_ed9f_iterator,
    ) -> DoublyThreadedList_ed9f_iterator {
        let curr = DoublyThreadedList_ed9f_iterator::op_deref(it);
        let next = *OffsetListTraits::next(curr);
        Self::Remove(curr);
        DoublyThreadedList_ed9f_iterator::new(next)
    }
}

impl DoublyThreadedList_2ad2 {
    #[inline]
    pub unsafe fn RemoveAt(
        this: *mut Self,
        it: *mut DoublyThreadedList_2ad2_iterator,
    ) -> DoublyThreadedList_2ad2_iterator {
        let curr = DoublyThreadedList_2ad2_iterator::op_deref(it);
        let next = *crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits::next(curr);
        Self::Remove(curr);
        DoublyThreadedList_2ad2_iterator::new(next)
    }
}

impl DoublyThreadedList_49c2 {
    #[inline]
    pub unsafe fn RemoveAt(
        this: *mut Self,
        it: *mut DoublyThreadedList_49c2_iterator,
    ) -> DoublyThreadedList_49c2_iterator {
        let curr = DoublyThreadedList_49c2_iterator::op_deref(it);
        let next = *crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits::next(curr);
        Self::Remove(curr);
        DoublyThreadedList_49c2_iterator::new(next)
    }
}

impl DoublyThreadedList_0d41 {
    #[inline]
    pub unsafe fn Contains(this: *const Self, needle: *mut TracedNodeBlock) -> bool {
        let in_use = TracedNodeBlock_BaseListTraits_UsableListTraits::in_use(needle);
        in_use
    }
}
