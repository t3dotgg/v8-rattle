// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/intrusive-set.h

use crate::src::base::intrusive_set::IntrusiveSetIndex;
use crate::src::compiler::turboshaft::snapshot_table::Variable;
use crate::src::zone::zone_containers::internal_ZoneVector_Variable_8b273;
use crate::test_::unittests::copies::src::compiler::turboshaft::variable_reducer::{
    VariableReducer_0224_GetActiveLoopVariablesIndex, VariableReducer_1869_GetActiveLoopVariablesIndex,
    VariableReducer_1a2e_GetActiveLoopVariablesIndex, VariableReducer_2860_GetActiveLoopVariablesIndex,
    VariableReducer_2c3b_GetActiveLoopVariablesIndex, VariableReducer_417c_GetActiveLoopVariablesIndex,
    VariableReducer_52a2_GetActiveLoopVariablesIndex, VariableReducer_6216_GetActiveLoopVariablesIndex,
    VariableReducer_8f4a_GetActiveLoopVariablesIndex, VariableReducer_9aaa_GetActiveLoopVariablesIndex,
    VariableReducer_b1f0_GetActiveLoopVariablesIndex, VariableReducer_c366_GetActiveLoopVariablesIndex,
    VariableReducer_c677_GetActiveLoopVariablesIndex, VariableReducer_ec7f_GetActiveLoopVariablesIndex,
    VariableReducer_fb8b_GetActiveLoopVariablesIndex,
};

// A set of pointer-like values (`T`) that point to memory containing the
// position inside of the set (`IntrusiveSetIndex`), to allow for O(1) insertion
// and removal without using a hash table. This set is intrusive in the sense
// that elements need to know their position inside of the set by storing an
// `IntrusiveSetIndex` somewhere. In particular, all copies of a `T` value
// should point to the same `IntrusiveSetIndex` instance. `GetIntrusiveSetIndex`
// has to be a functor that produces `IntrusiveSetIndex&` given a `T`. The
// reference has to remain valid and refer to the same memory location while the
// element is in the set and until we finish iterating over the data structure
// if the element is removed during iteration.
//
// Add(T):     amortized O(1)
// Contain(T): O(1)
// Remove(T):  O(1)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_999d {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_c366_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_f279 {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_2c3b_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_229d {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_fb8b_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_94b6 {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_0224_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_5e5a {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_c677_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_989c {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_6216_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_92ed {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_8f4a_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_3c00 {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_b1f0_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_4429 {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_9aaa_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_ca20 {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_2860_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_bb63 {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_417c_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_14fb {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_ec7f_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_c882 {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_1a2e_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_43bc {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_1869_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_53cb {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_52a2_GetActiveLoopVariablesIndex,
}

impl IntrusiveSet_Variable_999d {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_c366_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_f279 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_2c3b_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_229d {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_fb8b_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_94b6 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_0224_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_5e5a {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_c677_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_989c {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_6216_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_92ed {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_8f4a_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_3c00 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_b1f0_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_4429 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_9aaa_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_ca20 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_2860_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_bb63 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_417c_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_14fb {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_ec7f_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_c882 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_1a2e_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_43bc {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_1869_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_53cb {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_52a2_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_999d {
    // Adding elements while iterating is allowed.
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_f279 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_229d {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_94b6 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_5e5a {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_989c {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_92ed {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_3c00 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_4429 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_ca20 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_bb63 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_14fb {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_c882 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_43bc {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_53cb {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_999d {
    // Removing while iterating is allowed under very specific circumstances. See
    // comment on `IntrusiveSet::iterator`.
    #[inline]
    pub unsafe fn Remove(this: *mut Self, x: Variable) {
        let index: *mut usize = Self::Index(this, x);
        *Self::Index(this, *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_)) = *index;
        *internal_ZoneVector_Variable_8b273::op_index(&raw mut (*this).elements_, *index) =
            *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_);
        *index = IntrusiveSetIndex::kNotInSet;
        internal_ZoneVector_Variable_8b273::pop_back(&raw mut (*this).elements_);
    }
}

impl IntrusiveSet_Variable_f279 {
    #[inline]
    pub unsafe fn Remove(this: *mut Self, x: Variable) {
        let index: *mut usize = Self::Index(this, x);
        *Self::Index(this, *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_)) = *index;
        *internal_ZoneVector_Variable_8b273::op_index(&raw mut (*this).elements_, *index) =
            *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_);
        *index = IntrusiveSetIndex::kNotInSet;
        internal_ZoneVector_Variable_8b273::pop_back(&raw mut (*this).elements_);
    }
}

impl IntrusiveSet_Variable_229d {
    #[inline]
    pub unsafe fn Remove(this: *mut Self, x: Variable) {
        let index: *mut usize = Self::Index(this, x);
        *Self::Index(this, *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_)) = *index;
        *internal_ZoneVector_Variable_8b273::op_index(&raw mut (*this).elements_, *index) =
            *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_);
        *index = IntrusiveSetIndex::kNotInSet;
        internal_ZoneVector_Variable_8b273::pop_back(&raw mut (*this).elements_);
    }
}

impl IntrusiveSet_Variable_94b6 {
    #[inline]
    pub unsafe fn Remove(this: *mut Self, x: Variable) {
        let index: *mut usize = Self::Index(this, x);
        *Self::Index(this, *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_)) = *index;
        *internal_ZoneVector_Variable_8b273::op_index(&raw mut (*this).elements_, *index) =
            *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_);
        *index = IntrusiveSetIndex::kNotInSet;
        internal_ZoneVector_Variable_8b273::pop_back(&raw mut (*this).elements_);
    }
}

impl IntrusiveSet_Variable_5e5a {
    #[inline]
    pub unsafe fn Remove(this: *mut Self, x: Variable) {
        let index: *mut usize = Self::Index(this, x);
        *Self::Index(this, *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_)) = *index;
        *internal_ZoneVector_Variable_8b273::op_index(&raw mut (*this).elements_, *index) =
            *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_);
        *index = IntrusiveSetIndex::kNotInSet;
        internal_ZoneVector_Variable_8b273::pop_back(&raw mut (*this).elements_);
    }
}

impl IntrusiveSet_Variable_989c {
    #[inline]
    pub unsafe fn Remove(this: *mut Self, x: Variable) {
        let index: *mut usize = Self::Index(this, x);
        *Self::Index(this, *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_)) = *index;
        *internal_ZoneVector_Variable_8b273::op_index(&raw mut (*this).elements_, *index) =
            *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_);
        *index = IntrusiveSetIndex::kNotInSet;
        internal_ZoneVector_Variable_8b273::pop_back(&raw mut (*this).elements_);
    }
}

impl IntrusiveSet_Variable_92ed {
    #[inline]
    pub unsafe fn Remove(this: *mut Self, x: Variable) {
        let index: *mut usize = Self::Index(this, x);
        *Self::Index(this, *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_)) = *index;
        *internal_ZoneVector_Variable_8b273::op_index(&raw mut (*this).elements_, *index) =
            *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_);
        *index = IntrusiveSetIndex::kNotInSet;
        internal_ZoneVector_Variable_8b273::pop_back(&raw mut (*this).elements_);
    }
}

impl IntrusiveSet_Variable_3c00 {
    #[inline]
    pub unsafe fn Remove(this: *mut Self, x: Variable) {
        let index: *mut usize = Self::Index(this, x);
        *Self::Index(this, *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_)) = *index;
        *internal_ZoneVector_Variable_8b273::op_index(&raw mut (*this).elements_, *index) =
            *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_);
        *index = IntrusiveSetIndex::kNotInSet;
        internal_ZoneVector_Variable_8b273::pop_back(&raw mut (*this).elements_);
    }
}

impl IntrusiveSet_Variable_4429 {
    #[inline]
    pub unsafe fn Remove(this: *mut Self, x: Variable) {
        let index: *mut usize = Self::Index(this, x);
        *Self::Index(this, *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_)) = *index;
        *internal_ZoneVector_Variable_8b273::op_index(&raw mut (*this).elements_, *index) =
            *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_);
        *index = IntrusiveSetIndex::kNotInSet;
        internal_ZoneVector_Variable_8b273::pop_back(&raw mut (*this).elements_);
    }
}

impl IntrusiveSet_Variable_ca20 {
    #[inline]
    pub unsafe fn Remove(this: *mut Self, x: Variable) {
        let index: *mut usize = Self::Index(this, x);
        *Self::Index(this, *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_)) = *index;
        *internal_ZoneVector_Variable_8b273::op_index(&raw mut (*this).elements_, *index) =
            *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_);
        *index = IntrusiveSetIndex::kNotInSet;
        internal_ZoneVector_Variable_8b273::pop_back(&raw mut (*this).elements_);
    }
}

impl IntrusiveSet_Variable_bb63 {
    #[inline]
    pub unsafe fn Remove(this: *mut Self, x: Variable) {
        let index: *mut usize = Self::Index(this, x);
        *Self::Index(this, *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_)) = *index;
        *internal_ZoneVector_Variable_8b273::op_index(&raw mut (*this).elements_, *index) =
            *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_);
        *index = IntrusiveSetIndex::kNotInSet;
        internal_ZoneVector_Variable_8b273::pop_back(&raw mut (*this).elements_);
    }
}

impl IntrusiveSet_Variable_14fb {
    #[inline]
    pub unsafe fn Remove(this: *mut Self, x: Variable) {
        let index: *mut usize = Self::Index(this, x);
        *Self::Index(this, *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_)) = *index;
        *internal_ZoneVector_Variable_8b273::op_index(&raw mut (*this).elements_, *index) =
            *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_);
        *index = IntrusiveSetIndex::kNotInSet;
        internal_ZoneVector_Variable_8b273::pop_back(&raw mut (*this).elements_);
    }
}

impl IntrusiveSet_Variable_c882 {
    #[inline]
    pub unsafe fn Remove(this: *mut Self, x: Variable) {
        let index: *mut usize = Self::Index(this, x);
        *Self::Index(this, *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_)) = *index;
        *internal_ZoneVector_Variable_8b273::op_index(&raw mut (*this).elements_, *index) =
            *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_);
        *index = IntrusiveSetIndex::kNotInSet;
        internal_ZoneVector_Variable_8b273::pop_back(&raw mut (*this).elements_);
    }
}

impl IntrusiveSet_Variable_43bc {
    #[inline]
    pub unsafe fn Remove(this: *mut Self, x: Variable) {
        let index: *mut usize = Self::Index(this, x);
        *Self::Index(this, *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_)) = *index;
        *internal_ZoneVector_Variable_8b273::op_index(&raw mut (*this).elements_, *index) =
            *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_);
        *index = IntrusiveSetIndex::kNotInSet;
        internal_ZoneVector_Variable_8b273::pop_back(&raw mut (*this).elements_);
    }
}

impl IntrusiveSet_Variable_53cb {
    #[inline]
    pub unsafe fn Remove(this: *mut Self, x: Variable) {
        let index: *mut usize = Self::Index(this, x);
        *Self::Index(this, *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_)) = *index;
        *internal_ZoneVector_Variable_8b273::op_index(&raw mut (*this).elements_, *index) =
            *internal_ZoneVector_Variable_8b273::back(&raw mut (*this).elements_);
        *index = IntrusiveSetIndex::kNotInSet;
        internal_ZoneVector_Variable_8b273::pop_back(&raw mut (*this).elements_);
    }
}

// Since C++17, it is possible to have a sentinel end-iterator that is not an
// iterator itself.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_999d_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_f279_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_229d_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_94b6_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_5e5a_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_989c_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_92ed_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_3c00_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_4429_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_ca20_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_bb63_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_14fb_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_c882_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_43bc_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_53cb_end_iterator {
    pub _empty: u8,
}

// This iterator supports insertion (newly inserted elements will be visited
// as part of the iteration) and removal of the current element while
// iterating. Removing previously visited elements is undefined behavior.
// ATTENTION! The memory the removed element points to needs to remain alive
// until the end of the iteration.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_999d_iterator {
    pub set_: *const IntrusiveSet_Variable_999d,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_f279_iterator {
    pub set_: *const IntrusiveSet_Variable_f279,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_229d_iterator {
    pub set_: *const IntrusiveSet_Variable_229d,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_94b6_iterator {
    pub set_: *const IntrusiveSet_Variable_94b6,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_5e5a_iterator {
    pub set_: *const IntrusiveSet_Variable_5e5a,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_989c_iterator {
    pub set_: *const IntrusiveSet_Variable_989c,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_92ed_iterator {
    pub set_: *const IntrusiveSet_Variable_92ed,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_3c00_iterator {
    pub set_: *const IntrusiveSet_Variable_3c00,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_4429_iterator {
    pub set_: *const IntrusiveSet_Variable_4429,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_ca20_iterator {
    pub set_: *const IntrusiveSet_Variable_ca20,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_bb63_iterator {
    pub set_: *const IntrusiveSet_Variable_bb63,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_14fb_iterator {
    pub set_: *const IntrusiveSet_Variable_14fb,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_c882_iterator {
    pub set_: *const IntrusiveSet_Variable_c882,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_43bc_iterator {
    pub set_: *const IntrusiveSet_Variable_43bc,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_53cb_iterator {
    pub set_: *const IntrusiveSet_Variable_53cb,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

impl IntrusiveSet_Variable_999d_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_999d) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_f279_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_f279) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_229d_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_229d) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_94b6_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_94b6) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_5e5a_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_5e5a) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_989c_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_989c) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_92ed_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_92ed) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_3c00_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_3c00) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_4429_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_4429) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_ca20_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_ca20) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_bb63_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_bb63) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_14fb_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_14fb) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_c882_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_c882) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_43bc_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_43bc) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_53cb_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_53cb) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_999d_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_999d::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_f279_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_f279::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_229d_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_229d::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_94b6_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_94b6::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_5e5a_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_5e5a::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_989c_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_989c::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_92ed_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_92ed::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_3c00_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_3c00::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_4429_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_4429::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_ca20_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_ca20::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_bb63_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_bb63::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_14fb_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_14fb::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_c882_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_c882::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_43bc_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_43bc::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_53cb_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_53cb::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_999d_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_999d::Index(
                    (*this).set_,
                    *internal_ZoneVector_Variable_8b273::op_index_const(
                        &raw const (*(*this).set_).elements_,
                        (*this).index_,
                    ),
                ) as *const usize
        {
            (*this).index_ = (*this).index_.wrapping_add(1);
        }
        this
    }
}

impl IntrusiveSet_Variable_f279_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_f279::Index(
                    (*this).set_,
                    *internal_ZoneVector_Variable_8b273::op_index_const(
                        &raw const (*(*this).set_).elements_,
                        (*this).index_,
                    ),
                ) as *const usize
        {
            (*this).index_ = (*this).index_.wrapping_add(1);
        }
        this
    }
}

impl IntrusiveSet_Variable_229d_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_229d::Index(
                    (*this).set_,
                    *internal_ZoneVector_Variable_8b273::op_index_const(
                        &raw const (*(*this).set_).elements_,
                        (*this).index_,
                    ),
                ) as *const usize
        {
            (*this).index_ = (*this).index_.wrapping_add(1);
        }
        this
    }
}

impl IntrusiveSet_Variable_94b6_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_94b6::Index(
                    (*this).set_,
                    *internal_ZoneVector_Variable_8b273::op_index_const(
                        &raw const (*(*this).set_).elements_,
                        (*this).index_,
                    ),
                ) as *const usize
        {
            (*this).index_ = (*this).index_.wrapping_add(1);
        }
        this
    }
}

impl IntrusiveSet_Variable_5e5a_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_5e5a::Index(
                    (*this).set_,
                    *internal_ZoneVector_Variable_8b273::op_index_const(
                        &raw const (*(*this).set_).elements_,
                        (*this).index_,
                    ),
                ) as *const usize
        {
            (*this).index_ = (*this).index_.wrapping_add(1);
        }
        this
    }
}

impl IntrusiveSet_Variable_989c_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_989c::Index(
                    (*this).set_,
                    *internal_ZoneVector_Variable_8b273::op_index_const(
                        &raw const (*(*this).set_).elements_,
                        (*this).index_,
                    ),
                ) as *const usize
        {
            (*this).index_ = (*this).index_.wrapping_add(1);
        }
        this
    }
}

impl IntrusiveSet_Variable_92ed_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_92ed::Index(
                    (*this).set_,
                    *internal_ZoneVector_Variable_8b273::op_index_const(
                        &raw const (*(*this).set_).elements_,
                        (*this).index_,
                    ),
                ) as *const usize
        {
            (*this).index_ = (*this).index_.wrapping_add(1);
        }
        this
    }
}

impl IntrusiveSet_Variable_3c00_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_3c00::Index(
                    (*this).set_,
                    *internal_ZoneVector_Variable_8b273::op_index_const(
                        &raw const (*(*this).set_).elements_,
                        (*this).index_,
                    ),
                ) as *const usize
        {
            (*this).index_ = (*this).index_.wrapping_add(1);
        }
        this
    }
}

impl IntrusiveSet_Variable_4429_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_4429::Index(
                    (*this).set_,
                    *internal_ZoneVector_Variable_8b273::op_index_const(
                        &raw const (*(*this).set_).elements_,
                        (*this).index_,
                    ),
                ) as *const usize
        {
            (*this).index_ = (*this).index_.wrapping_add(1);
        }
        this
    }
}

impl IntrusiveSet_Variable_ca20_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_ca20::Index(
                    (*this).set_,
                    *internal_ZoneVector_Variable_8b273::op_index_const(
                        &raw const (*(*this).set_).elements_,
                        (*this).index_,
                    ),
                ) as *const usize
        {
            (*this).index_ = (*this).index_.wrapping_add(1);
        }
        this
    }
}

impl IntrusiveSet_Variable_bb63_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_bb63::Index(
                    (*this).set_,
                    *internal_ZoneVector_Variable_8b273::op_index_const(
                        &raw const (*(*this).set_).elements_,
                        (*this).index_,
                    ),
                ) as *const usize
        {
            (*this).index_ = (*this).index_.wrapping_add(1);
        }
        this
    }
}

impl IntrusiveSet_Variable_14fb_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_14fb::Index(
                    (*this).set_,
                    *internal_ZoneVector_Variable_8b273::op_index_const(
                        &raw const (*(*this).set_).elements_,
                        (*this).index_,
                    ),
                ) as *const usize
        {
            (*this).index_ = (*this).index_.wrapping_add(1);
        }
        this
    }
}

impl IntrusiveSet_Variable_c882_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_c882::Index(
                    (*this).set_,
                    *internal_ZoneVector_Variable_8b273::op_index_const(
                        &raw const (*(*this).set_).elements_,
                        (*this).index_,
                    ),
                ) as *const usize
        {
            (*this).index_ = (*this).index_.wrapping_add(1);
        }
        this
    }
}

impl IntrusiveSet_Variable_43bc_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_43bc::Index(
                    (*this).set_,
                    *internal_ZoneVector_Variable_8b273::op_index_const(
                        &raw const (*(*this).set_).elements_,
                        (*this).index_,
                    ),
                ) as *const usize
        {
            (*this).index_ = (*this).index_.wrapping_add(1);
        }
        this
    }
}

impl IntrusiveSet_Variable_53cb_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_53cb::Index(
                    (*this).set_,
                    *internal_ZoneVector_Variable_8b273::op_index_const(
                        &raw const (*(*this).set_).elements_,
                        (*this).index_,
                    ),
                ) as *const usize
        {
            (*this).index_ = (*this).index_.wrapping_add(1);
        }
        this
    }
}

impl IntrusiveSet_Variable_999d_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_999d_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_f279_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_f279_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_229d_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_229d_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_94b6_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_94b6_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_5e5a_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_5e5a_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_989c_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_989c_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_92ed_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_92ed_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_3c00_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_3c00_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_4429_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_4429_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_ca20_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_ca20_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_bb63_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_bb63_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_14fb_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_14fb_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_c882_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_c882_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_43bc_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_43bc_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_53cb_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_53cb_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_999d {
    // These iterators are only intended for range-based for loops.
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_999d_iterator {
        IntrusiveSet_Variable_999d_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_f279 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_f279_iterator {
        IntrusiveSet_Variable_f279_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_229d {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_229d_iterator {
        IntrusiveSet_Variable_229d_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_94b6 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_94b6_iterator {
        IntrusiveSet_Variable_94b6_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_5e5a {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_5e5a_iterator {
        IntrusiveSet_Variable_5e5a_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_989c {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_989c_iterator {
        IntrusiveSet_Variable_989c_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_92ed {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_92ed_iterator {
        IntrusiveSet_Variable_92ed_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_3c00 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_3c00_iterator {
        IntrusiveSet_Variable_3c00_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_4429 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_4429_iterator {
        IntrusiveSet_Variable_4429_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_ca20 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_ca20_iterator {
        IntrusiveSet_Variable_ca20_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_bb63 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_bb63_iterator {
        IntrusiveSet_Variable_bb63_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_14fb {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_14fb_iterator {
        IntrusiveSet_Variable_14fb_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_c882 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_c882_iterator {
        IntrusiveSet_Variable_c882_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_43bc {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_43bc_iterator {
        IntrusiveSet_Variable_43bc_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_53cb {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_53cb_iterator {
        IntrusiveSet_Variable_53cb_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_999d {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_999d_end_iterator {
        IntrusiveSet_Variable_999d_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_f279 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_f279_end_iterator {
        IntrusiveSet_Variable_f279_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_229d {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_229d_end_iterator {
        IntrusiveSet_Variable_229d_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_94b6 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_94b6_end_iterator {
        IntrusiveSet_Variable_94b6_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_5e5a {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_5e5a_end_iterator {
        IntrusiveSet_Variable_5e5a_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_989c {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_989c_end_iterator {
        IntrusiveSet_Variable_989c_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_92ed {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_92ed_end_iterator {
        IntrusiveSet_Variable_92ed_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_3c00 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_3c00_end_iterator {
        IntrusiveSet_Variable_3c00_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_4429 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_4429_end_iterator {
        IntrusiveSet_Variable_4429_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_ca20 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_ca20_end_iterator {
        IntrusiveSet_Variable_ca20_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_bb63 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_bb63_end_iterator {
        IntrusiveSet_Variable_bb63_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_14fb {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_14fb_end_iterator {
        IntrusiveSet_Variable_14fb_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_c882 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_c882_end_iterator {
        IntrusiveSet_Variable_c882_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_43bc {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_43bc_end_iterator {
        IntrusiveSet_Variable_43bc_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_53cb {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_53cb_end_iterator {
        IntrusiveSet_Variable_53cb_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_999d {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_f279 {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_229d {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_94b6 {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_5e5a {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_989c {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_92ed {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_3c00 {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_4429 {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_ca20 {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_bb63 {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_14fb {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_c882 {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_43bc {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_53cb {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}
