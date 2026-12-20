// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/doubly-threaded-list.h

use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{BaseListTraits, OffsetListTraits};
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableKey, turboshaft_SnapshotTableEntry_13633, turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
    turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
};
use crate::src::handles::traced_handles::{
    TracedNodeBlock, TracedNodeBlock_BaseListTraits, TracedNodeBlock_OverallListTraits,
    TracedNodeBlock_UsableListTraits, TracedNodeBlock_YoungListTraits,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::base::doubly_threaded_list_unittest::{
    DoublyThreadedListTest_BasicTest_Test_TestBody_Elem, DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedListTraits<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> DoublyThreadedListTraits<*mut T> {
    #[inline]
    pub unsafe fn non_empty(t: *mut T) -> bool { !t.is_null() }
}

/// `DoublyThreadedList` is an intrusive doubly-linked list that threads through
/// its nodes, somewhat like `v8::base::ThreadedList`.
///
/// Of interest is the fact that instead of having regular next/prev pointers,
/// nodes have a regular "next" pointer, but their "prev" pointer contains the
/// address of the "next" of the previous element. This way, removing an element
/// doesn't require special treatment for the head of the list, and does not
/// even require to know the head of the list.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedList<T, DTLTraits> {
    pub head_: T,
    pub _of: std::marker::PhantomData<DTLTraits>,
}

#[cfg(feature = "unittests")]
pub type base_DoublyThreadedList_Elem_ptr_723e6 = DoublyThreadedList<
    *mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
    DoublyThreadedListTraits<*mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>,
>;

#[cfg(feature = "unittests")]
pub type base_DoublyThreadedList_Elem_ptr_54511 = DoublyThreadedList<
    *mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
    DoublyThreadedListTraits<*mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem>,
>;

/// Since C++17, it is possible to have a sentinel end-iterator that is not an
/// iterator itself.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedList_end_iterator<T, DTLTraits> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, DTLTraits)>,
}

#[cfg(feature = "unittests")]
pub type DoublyThreadedList_Elem_ptr_end_iterator = DoublyThreadedList_end_iterator<
    *mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
    DoublyThreadedListTraits<*mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedList_iterator<T, DTLTraits> {
    pub curr_: T,
    pub _of: std::marker::PhantomData<DTLTraits>,
}

#[cfg(feature = "unittests")]
pub type base_DoublyThreadedList_Elem_ptr_iterator_98ae7 = DoublyThreadedList_iterator<
    *mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem,
    DoublyThreadedListTraits<*mut DoublyThreadedListTest_IteratorTest_Test_TestBody_Elem>,
>;

#[cfg(feature = "unittests")]
pub type base_DoublyThreadedList_Elem_ptr_iterator_770f1 = DoublyThreadedList_iterator<
    *mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem,
    DoublyThreadedListTraits<*mut DoublyThreadedListTest_BasicTest_Test_TestBody_Elem>,
>;

impl<T: Copy, DTLTraits: Copy> DoublyThreadedList_iterator<T, DTLTraits> {
    #[inline]
    pub unsafe fn new(head: T) -> Self { Self { curr_: head, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> T { (*this).curr_ }
}

impl DoublyThreadedList_iterator<*mut TracedNodeBlock, TracedNodeBlock_OverallListTraits> {
    #[inline]
    pub unsafe fn base_op_inc_c8f20(this: *mut Self) -> *mut Self {
        (*this).curr_ = *TracedNodeBlock_BaseListTraits::<TracedNodeBlock_OverallListTraits>::internal_next_TracedNodeBlock_ptr_621e5((*this).curr_);
        this
    }

    #[inline]
    pub unsafe fn base_op_post_inc_i32_f8039(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::base_op_inc_c8f20(this);
        tmp
    }
}

impl DoublyThreadedList_iterator<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits> {
    #[inline]
    pub unsafe fn base_op_inc_e5f1f(this: *mut Self) -> *mut Self {
        (*this).curr_ =
            *TracedNodeBlock_BaseListTraits::<TracedNodeBlock_YoungListTraits>::internal_next_TracedNodeBlock_ptr_bcba6(
                (*this).curr_,
            );
        this
    }

    #[inline]
    pub unsafe fn base_op_post_inc_i32_760dc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::base_op_inc_e5f1f(this);
        tmp
    }
}

impl DoublyThreadedList_iterator<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits> {
    #[inline]
    pub unsafe fn base_op_inc_e001c(this: *mut Self) -> *mut Self {
        (*this).curr_ = *BaseListTraits::next((*this).curr_);
        this
    }

    #[inline]
    pub unsafe fn base_op_eq_end_iterator_33a26(
        this: *mut Self,
        p1: DoublyThreadedList_end_iterator<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>,
    ) -> bool {
        !BaseListTraits::non_empty((*this).curr_)
    }
}

impl DoublyThreadedList_iterator<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits> {
    #[inline]
    pub unsafe fn base_op_inc_1d76c(this: *mut Self) -> *mut Self {
        (*this).curr_ = *OffsetListTraits::next((*this).curr_);
        this
    }

    #[inline]
    pub unsafe fn base_op_eq_end_iterator_ebd02(
        this: *mut Self,
        p1: DoublyThreadedList_end_iterator<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>,
    ) -> bool {
        !OffsetListTraits::non_empty((*this).curr_)
    }
}

impl
    DoublyThreadedList_iterator<
        turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits,
    >
{
    #[inline]
    pub unsafe fn base_op_inc_b2a6e(this: *mut Self) -> *mut Self {
        (*this).curr_ =
            *crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits::next((*this).curr_);
        this
    }

    #[inline]
    pub unsafe fn base_op_eq_end_iterator_cdbd8(
        this: *mut Self,
        p1: DoublyThreadedList_end_iterator<
            turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
            crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits,
        >,
    ) -> bool {
        !crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits::non_empty((*this).curr_)
    }
}

impl
    DoublyThreadedList_iterator<
        turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits,
    >
{
    #[inline]
    pub unsafe fn base_op_inc_4b671(this: *mut Self) -> *mut Self {
        (*this).curr_ =
            *crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits::next((*this).curr_);
        this
    }

    #[inline]
    pub unsafe fn base_op_eq_end_iterator_ab6e2(
        this: *mut Self,
        p1: DoublyThreadedList_end_iterator<
            turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
            crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits,
        >,
    ) -> bool {
        !crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits::non_empty((*this).curr_)
    }
}

impl<DTLTraits: Copy> DoublyThreadedList_iterator<*mut TracedNodeBlock, DTLTraits> {
    #[inline]
    pub unsafe fn base_op_eq_end_iterator_f533f(
        this: *mut Self,
        p1: DoublyThreadedList_end_iterator<*mut TracedNodeBlock, DTLTraits>,
    ) -> bool {
        !TracedNodeBlock_BaseListTraits::<DTLTraits>::non_empty((*this).curr_)
    }
}

impl DoublyThreadedList<*mut TracedNodeBlock, TracedNodeBlock_OverallListTraits> {
    /// Removes `x` from the list. Iterators that are currently on `x` are
    /// invalidated. To remove while iterating, use RemoveAt.
    #[inline]
    pub unsafe fn base_Remove_TracedNodeBlock_ptr_59556(x: *mut TracedNodeBlock) {
        if (*TracedNodeBlock_BaseListTraits::<TracedNodeBlock_OverallListTraits>::internal_prev_TracedNodeBlock_ptr_68708(x)).is_null() {
            // {x} already removed from the list.
            return;
        }
        let prev = TracedNodeBlock_BaseListTraits::<TracedNodeBlock_OverallListTraits>::internal_prev_TracedNodeBlock_ptr_68708(x);
        let next = TracedNodeBlock_BaseListTraits::<TracedNodeBlock_OverallListTraits>::internal_next_TracedNodeBlock_ptr_621e5(x);
        **prev = *next;
        if TracedNodeBlock_BaseListTraits::<TracedNodeBlock_OverallListTraits>::non_empty(*next) {
            *TracedNodeBlock_BaseListTraits::<TracedNodeBlock_OverallListTraits>::internal_prev_TracedNodeBlock_ptr_68708(*next) = *prev;
        }
        *TracedNodeBlock_BaseListTraits::<TracedNodeBlock_OverallListTraits>::internal_prev_TracedNodeBlock_ptr_68708(
            x,
        ) = std::ptr::null_mut::<*mut TracedNodeBlock>();
        *TracedNodeBlock_BaseListTraits::<TracedNodeBlock_OverallListTraits>::internal_next_TracedNodeBlock_ptr_621e5(
            x,
        ) = std::ptr::null_mut::<TracedNodeBlock>();
    }

    /// Add `x` at the beginning of the list. `x` will not be visible to any
    /// existing iterator. Does not invalidate any existing iterator.
    #[inline]
    pub unsafe fn base_PushFront_TracedNodeBlock_ptr_50293(this: *mut Self, x: *mut TracedNodeBlock) {
        *TracedNodeBlock_BaseListTraits::<TracedNodeBlock_OverallListTraits>::internal_next_TracedNodeBlock_ptr_621e5(
            x,
        ) = (*this).head_;
        *TracedNodeBlock_BaseListTraits::<TracedNodeBlock_OverallListTraits>::internal_prev_TracedNodeBlock_ptr_68708(
            x,
        ) = &raw mut (*this).head_;
        if TracedNodeBlock_BaseListTraits::<TracedNodeBlock_OverallListTraits>::non_empty((*this).head_) {
            *TracedNodeBlock_BaseListTraits::<TracedNodeBlock_OverallListTraits>::internal_prev_TracedNodeBlock_ptr_68708((*this).head_) = TracedNodeBlock_BaseListTraits::<TracedNodeBlock_OverallListTraits>::internal_next_TracedNodeBlock_ptr_621e5(x);
        }
        (*this).head_ = x;
    }

    #[inline]
    pub unsafe fn PopFront(this: *mut Self) { Self::base_Remove_TracedNodeBlock_ptr_59556(Self::Front(this)); }
}

impl DoublyThreadedList<*mut TracedNodeBlock, TracedNodeBlock_UsableListTraits> {
    #[inline]
    pub unsafe fn base_Remove_TracedNodeBlock_ptr_a9994(x: *mut TracedNodeBlock) {
        if (*TracedNodeBlock_BaseListTraits::<TracedNodeBlock_UsableListTraits>::internal_prev_TracedNodeBlock_ptr_d135b(x)).is_null() {
            // {x} already removed from the list.
            return;
        }
        let prev =
            TracedNodeBlock_BaseListTraits::<TracedNodeBlock_UsableListTraits>::internal_prev_TracedNodeBlock_ptr_d135b(
                x,
            );
        let next =
            TracedNodeBlock_BaseListTraits::<TracedNodeBlock_UsableListTraits>::internal_next_TracedNodeBlock_ptr_fa50b(
                x,
            );
        **prev = *next;
        if TracedNodeBlock_BaseListTraits::<TracedNodeBlock_UsableListTraits>::non_empty(*next) {
            *TracedNodeBlock_BaseListTraits::<TracedNodeBlock_UsableListTraits>::internal_prev_TracedNodeBlock_ptr_d135b(*next) = *prev;
        }
        *TracedNodeBlock_BaseListTraits::<TracedNodeBlock_UsableListTraits>::internal_prev_TracedNodeBlock_ptr_d135b(
            x,
        ) = std::ptr::null_mut::<*mut TracedNodeBlock>();
        *TracedNodeBlock_BaseListTraits::<TracedNodeBlock_UsableListTraits>::internal_next_TracedNodeBlock_ptr_fa50b(
            x,
        ) = std::ptr::null_mut::<TracedNodeBlock>();
    }

    #[inline]
    pub unsafe fn base_PushFront_TracedNodeBlock_ptr_049dd(this: *mut Self, x: *mut TracedNodeBlock) {
        *TracedNodeBlock_BaseListTraits::<TracedNodeBlock_UsableListTraits>::internal_next_TracedNodeBlock_ptr_fa50b(
            x,
        ) = (*this).head_;
        *TracedNodeBlock_BaseListTraits::<TracedNodeBlock_UsableListTraits>::internal_prev_TracedNodeBlock_ptr_d135b(
            x,
        ) = &raw mut (*this).head_;
        if TracedNodeBlock_BaseListTraits::<TracedNodeBlock_UsableListTraits>::non_empty((*this).head_) {
            *TracedNodeBlock_BaseListTraits::<TracedNodeBlock_UsableListTraits>::internal_prev_TracedNodeBlock_ptr_d135b((*this).head_) = TracedNodeBlock_BaseListTraits::<TracedNodeBlock_UsableListTraits>::internal_next_TracedNodeBlock_ptr_fa50b(x);
        }
        (*this).head_ = x;
    }

    #[inline]
    pub unsafe fn Contains(this: *const Self, needle: *mut TracedNodeBlock) -> bool {
        let in_use = TracedNodeBlock_BaseListTraits::<TracedNodeBlock_UsableListTraits>::internal_in_use_TracedNodeBlock_ptr_7cd8b(needle);
        in_use
    }
}

impl DoublyThreadedList<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits> {
    #[inline]
    pub unsafe fn base_Remove_TracedNodeBlock_ptr_49101(x: *mut TracedNodeBlock) {
        if (*TracedNodeBlock_BaseListTraits::<TracedNodeBlock_YoungListTraits>::internal_prev_TracedNodeBlock_ptr_e0828(
            x,
        ))
        .is_null()
        {
            // {x} already removed from the list.
            return;
        }
        let prev =
            TracedNodeBlock_BaseListTraits::<TracedNodeBlock_YoungListTraits>::internal_prev_TracedNodeBlock_ptr_e0828(
                x,
            );
        let next =
            TracedNodeBlock_BaseListTraits::<TracedNodeBlock_YoungListTraits>::internal_next_TracedNodeBlock_ptr_bcba6(
                x,
            );
        **prev = *next;
        if TracedNodeBlock_BaseListTraits::<TracedNodeBlock_YoungListTraits>::non_empty(*next) {
            *TracedNodeBlock_BaseListTraits::<TracedNodeBlock_YoungListTraits>::internal_prev_TracedNodeBlock_ptr_e0828(*next) = *prev;
        }
        *TracedNodeBlock_BaseListTraits::<TracedNodeBlock_YoungListTraits>::internal_prev_TracedNodeBlock_ptr_e0828(
            x,
        ) = std::ptr::null_mut::<*mut TracedNodeBlock>();
        *TracedNodeBlock_BaseListTraits::<TracedNodeBlock_YoungListTraits>::internal_next_TracedNodeBlock_ptr_bcba6(
            x,
        ) = std::ptr::null_mut::<TracedNodeBlock>();
    }

    #[inline]
    pub unsafe fn base_PushFront_TracedNodeBlock_ptr_ab3de(this: *mut Self, x: *mut TracedNodeBlock) {
        *TracedNodeBlock_BaseListTraits::<TracedNodeBlock_YoungListTraits>::internal_next_TracedNodeBlock_ptr_bcba6(
            x,
        ) = (*this).head_;
        *TracedNodeBlock_BaseListTraits::<TracedNodeBlock_YoungListTraits>::internal_prev_TracedNodeBlock_ptr_e0828(
            x,
        ) = &raw mut (*this).head_;
        if TracedNodeBlock_BaseListTraits::<TracedNodeBlock_YoungListTraits>::non_empty((*this).head_) {
            *TracedNodeBlock_BaseListTraits::<TracedNodeBlock_YoungListTraits>::internal_prev_TracedNodeBlock_ptr_e0828((*this).head_) = TracedNodeBlock_BaseListTraits::<TracedNodeBlock_YoungListTraits>::internal_next_TracedNodeBlock_ptr_bcba6(x);
        }
        (*this).head_ = x;
    }

    /// Removes the element at `it`, and make `it` point to the next element.
    /// Iterators on the same element as `it` are invalidated. Other iterators are
    /// not affected.
    #[inline]
    pub unsafe fn base_RemoveAt_iterator_ref_2b7fb(
        this: *mut Self,
        it: *mut DoublyThreadedList_iterator<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>,
    ) -> DoublyThreadedList_iterator<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits> {
        let curr = DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::op_deref(it);
        let next =
            *TracedNodeBlock_BaseListTraits::<TracedNodeBlock_YoungListTraits>::internal_next_TracedNodeBlock_ptr_bcba6(
                curr,
            );
        Self::base_Remove_TracedNodeBlock_ptr_49101(curr);
        DoublyThreadedList_iterator::<*mut TracedNodeBlock, TracedNodeBlock_YoungListTraits>::new(next)
    }
}

impl DoublyThreadedList<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits> {
    #[inline]
    pub unsafe fn base_Remove_SnapshotTableKey_OpIndex_KeyData_0eedc(
        x: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
    ) {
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

    /// Defining move constructor so that when resizing container, the prev pointer
    /// of the next(head_) doesn't point to the old head_ but rather to the new
    /// one.
    #[inline]
    pub unsafe fn ctor_DoublyThreadedList_b283_ref(this: *mut Self, other: *mut Self) {
        (*this).head_ = turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new();
        (*this).head_ = (*other).head_;
        if BaseListTraits::non_empty((*this).head_) {
            *BaseListTraits::prev((*this).head_) = &raw mut (*this).head_;
        }
        (*other).head_ = turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new();
    }

    #[inline]
    pub unsafe fn base_PushFront_SnapshotTableKey_OpIndex_KeyData_f9633(
        this: *mut Self,
        x: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
    ) {
        *BaseListTraits::next(x) = (*this).head_;
        *BaseListTraits::prev(x) = &raw mut (*this).head_;
        if BaseListTraits::non_empty((*this).head_) {
            *BaseListTraits::prev((*this).head_) = BaseListTraits::next(x);
        }
        (*this).head_ = x;
    }

    #[inline]
    pub unsafe fn base_RemoveAt_iterator_ref_d7943(
        this: *mut Self,
        it: *mut DoublyThreadedList_iterator<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>,
    ) -> DoublyThreadedList_iterator<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits> {
        let curr =
            DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::op_deref(
                it,
            );
        let next = *BaseListTraits::next(curr);
        Self::base_Remove_SnapshotTableKey_OpIndex_KeyData_0eedc(curr);
        DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, BaseListTraits>::new(next)
    }
}

impl DoublyThreadedList<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits> {
    #[inline]
    pub unsafe fn base_Remove_SnapshotTableKey_OpIndex_KeyData_fd7e3(
        x: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
    ) {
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

    #[inline]
    pub unsafe fn ctor_DoublyThreadedList_ed9f_ref(this: *mut Self, other: *mut Self) {
        (*this).head_ = turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new();
        (*this).head_ = (*other).head_;
        if OffsetListTraits::non_empty((*this).head_) {
            *OffsetListTraits::prev((*this).head_) = &raw mut (*this).head_;
        }
        (*other).head_ = turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776::new();
    }

    #[inline]
    pub unsafe fn base_PushFront_SnapshotTableKey_OpIndex_KeyData_caa6a(
        this: *mut Self,
        x: turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776,
    ) {
        *OffsetListTraits::next(x) = (*this).head_;
        *OffsetListTraits::prev(x) = &raw mut (*this).head_;
        if OffsetListTraits::non_empty((*this).head_) {
            *OffsetListTraits::prev((*this).head_) = OffsetListTraits::next(x);
        }
        (*this).head_ = x;
    }

    #[inline]
    pub unsafe fn base_RemoveAt_iterator_ref_8af6d(
        this: *mut Self,
        it: *mut DoublyThreadedList_iterator<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>,
    ) -> DoublyThreadedList_iterator<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits> {
        let curr = DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>::op_deref(it);
        let next = *OffsetListTraits::next(curr);
        Self::base_Remove_SnapshotTableKey_OpIndex_KeyData_fd7e3(curr);
        DoublyThreadedList_iterator::<turboshaft_SnapshotTableKey_OpIndex_KeyData_0e776, OffsetListTraits>::new(next)
    }
}

impl
    DoublyThreadedList<
        turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits,
    >
{
    #[inline]
    pub unsafe fn base_Remove_SnapshotTableKey_OpIndex_KeyData_48d0b(
        x: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
    ) {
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

    #[inline]
    pub unsafe fn base_PushFront_SnapshotTableKey_OpIndex_KeyData_9ad45(
        this: *mut Self,
        x: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
    ) {
        *crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits::next(x) = (*this).head_;
        *crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits::prev(x) =
            &raw mut (*this).head_;
        if crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits::non_empty((*this).head_) {
            *crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits::prev((*this).head_) =
                crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits::next(x);
        }
        (*this).head_ = x;
    }

    #[inline]
    pub unsafe fn base_RemoveAt_iterator_ref_77f37(
        this: *mut Self,
        it: *mut DoublyThreadedList_iterator<
            turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
            crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits,
        >,
    ) -> DoublyThreadedList_iterator<
        turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits,
    > {
        let curr = DoublyThreadedList_iterator::<
            turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
            crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits,
        >::op_deref(it);
        let next = *crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits::next(curr);
        Self::base_Remove_SnapshotTableKey_OpIndex_KeyData_48d0b(curr);
        DoublyThreadedList_iterator::<
            turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
            crate::src::compiler::turboshaft::wasm_load_elimination_reducer::BaseListTraits,
        >::new(next)
    }
}

impl
    DoublyThreadedList<
        turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits,
    >
{
    #[inline]
    pub unsafe fn base_Remove_SnapshotTableKey_OpIndex_KeyData_894e8(
        x: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
    ) {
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

    #[inline]
    pub unsafe fn ctor_DoublyThreadedList_49c2_ref(this: *mut Self, other: *mut Self) {
        (*this).head_ = turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::new();
        (*this).head_ = (*other).head_;
        if crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits::non_empty((*this).head_) {
            *crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits::prev((*this).head_) =
                &raw mut (*this).head_;
        }
        (*other).head_ = turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6::new();
    }

    #[inline]
    pub unsafe fn base_PushFront_SnapshotTableKey_OpIndex_KeyData_cc7e8(
        this: *mut Self,
        x: turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
    ) {
        *crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits::next(x) = (*this).head_;
        *crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits::prev(x) =
            &raw mut (*this).head_;
        if crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits::non_empty((*this).head_) {
            *crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits::prev((*this).head_) =
                crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits::next(x);
        }
        (*this).head_ = x;
    }

    #[inline]
    pub unsafe fn base_RemoveAt_iterator_ref_cbad5(
        this: *mut Self,
        it: *mut DoublyThreadedList_iterator<
            turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
            crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits,
        >,
    ) -> DoublyThreadedList_iterator<
        turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
        crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits,
    > {
        let curr = DoublyThreadedList_iterator::<
            turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
            crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits,
        >::op_deref(it);
        let next = *crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits::next(curr);
        Self::base_Remove_SnapshotTableKey_OpIndex_KeyData_894e8(curr);
        DoublyThreadedList_iterator::<
            turboshaft_SnapshotTableKey_OpIndex_KeyData_dc0a6,
            crate::src::compiler::turboshaft::wasm_load_elimination_reducer::OffsetListTraits,
        >::new(next)
    }
}

impl<T: Copy, DTLTraits: Copy> DoublyThreadedList<*mut T, DTLTraits> {
    #[inline]
    pub unsafe fn base_new_d25e7() -> Self { Self { head_: std::ptr::null_mut::<T>(), _of: std::marker::PhantomData } }
}

impl<T: Copy, DTLTraits: Copy>
    DoublyThreadedList<SnapshotTableKey<OpIndex, T, turboshaft_SnapshotTableEntry_13633<OpIndex, T>>, DTLTraits>
{
    #[inline]
    pub unsafe fn base_new_8aee1() -> Self {
        Self {
            head_: SnapshotTableKey::<OpIndex, T, turboshaft_SnapshotTableEntry_13633<OpIndex, T>>::new(),
            _of: std::marker::PhantomData,
        }
    }
}

impl<DTLTraits: Copy> DoublyThreadedList<*mut TracedNodeBlock, DTLTraits> {
    #[inline]
    pub unsafe fn Front(this: *const Self) -> *mut TracedNodeBlock {
        DoublyThreadedList_iterator::<*mut TracedNodeBlock, DTLTraits>::op_deref(&mut Self::begin(this))
    }

    #[inline]
    pub unsafe fn base_empty_const_2c587(this: *const Self) -> bool {
        !TracedNodeBlock_BaseListTraits::<DTLTraits>::non_empty((*this).head_)
    }
}

impl<T: Copy> DoublyThreadedList<*mut T, DoublyThreadedListTraits<*mut T>> {
    #[inline]
    pub unsafe fn base_empty_const_a853f(this: *const Self) -> bool {
        !DoublyThreadedListTraits::<*mut T>::non_empty((*this).head_)
    }
}

impl<T: Copy, DTLTraits: Copy> DoublyThreadedList<T, DTLTraits> {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> DoublyThreadedList_iterator<T, DTLTraits> {
        DoublyThreadedList_iterator::<T, DTLTraits>::new((*this).head_)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> DoublyThreadedList_end_iterator<T, DTLTraits> {
        DoublyThreadedList_end_iterator::<T, DTLTraits> { _empty: 0, _of: std::marker::PhantomData }
    }
}
