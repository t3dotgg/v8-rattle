// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/intrusive-set.h

use crate::src::compiler::turboshaft::snapshot_table::{SnapshotTableKey_0019, Variable};
use crate::src::compiler::turboshaft::store_store_elimination_reducer::MaybeRedundantStoresTable_GetActiveKeysIndex;
use crate::src::compiler::turboshaft::variable_reducer::{
    VariableReducer_072c_GetActiveLoopVariablesIndex, VariableReducer_0ec2_GetActiveLoopVariablesIndex,
    VariableReducer_17bd_GetActiveLoopVariablesIndex, VariableReducer_1f75_GetActiveLoopVariablesIndex,
    VariableReducer_2da5_GetActiveLoopVariablesIndex, VariableReducer_2ee4_GetActiveLoopVariablesIndex,
    VariableReducer_32cb_GetActiveLoopVariablesIndex, VariableReducer_3786_GetActiveLoopVariablesIndex,
    VariableReducer_44b5_GetActiveLoopVariablesIndex, VariableReducer_506b_GetActiveLoopVariablesIndex,
    VariableReducer_554e_GetActiveLoopVariablesIndex, VariableReducer_572b_GetActiveLoopVariablesIndex,
    VariableReducer_5b8f_GetActiveLoopVariablesIndex, VariableReducer_60fb_GetActiveLoopVariablesIndex,
    VariableReducer_6376_GetActiveLoopVariablesIndex, VariableReducer_71aa_GetActiveLoopVariablesIndex,
    VariableReducer_78fd_GetActiveLoopVariablesIndex, VariableReducer_7ccb_GetActiveLoopVariablesIndex,
    VariableReducer_7d8e_GetActiveLoopVariablesIndex, VariableReducer_8b38_GetActiveLoopVariablesIndex,
    VariableReducer_96cb_GetActiveLoopVariablesIndex, VariableReducer_9f3b_GetActiveLoopVariablesIndex,
    VariableReducer_b19b_GetActiveLoopVariablesIndex, VariableReducer_c1ac_GetActiveLoopVariablesIndex,
    VariableReducer_c558_GetActiveLoopVariablesIndex, VariableReducer_e5dd_GetActiveLoopVariablesIndex,
    VariableReducer_e806_GetActiveLoopVariablesIndex, VariableReducer_f019_GetActiveLoopVariablesIndex,
    VariableReducer_fdbf_GetActiveLoopVariablesIndex, VariableReducer_fdf2_GetActiveLoopVariablesIndex,
};
use crate::src::zone::zone_containers::{ZoneVector_622f, internal_ZoneVector_Variable_8b273};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSetIndex {
    pub value: usize,
}

impl IntrusiveSetIndex {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: Self::kNotInSet } }

    pub const kNotInSet: usize = usize::MAX;
}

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
pub struct IntrusiveSet_Variable_2ea6 {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_9f3b_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_fedb {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_78fd_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_cef3 {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_17bd_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_097e {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_c558_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_fdac {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_1f75_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_5ef7 {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_3786_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_e895 {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_2ee4_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_a0e3 {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_fdf2_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_c5c7 {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_5b8f_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_ccff {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_0ec2_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_ed50 {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_60fb_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_dd68 {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_2da5_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_e310 {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_6376_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_8604 {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_96cb_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_3ad2 {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_7d8e_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_51f2 {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_072c_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_1c44 {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_8b38_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_cf3e {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_fdbf_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_24a7 {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_e806_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_67ec {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_506b_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_9e3d {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_f019_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_a7bd {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_44b5_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_5dc6 {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_32cb_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_89e3 {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_572b_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_c7a3 {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_554e_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_84cd {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_e5dd_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_1ba9 {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_71aa_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_5d99 {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_7ccb_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_2e2e {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_c1ac_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_e876 {
    pub elements_: internal_ZoneVector_Variable_8b273,
    pub index_functor_: VariableReducer_b19b_GetActiveLoopVariablesIndex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_acad {
    pub elements_: ZoneVector_622f,
    pub index_functor_: MaybeRedundantStoresTable_GetActiveKeysIndex,
}

impl IntrusiveSet_Variable_2ea6 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_9f3b_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_fedb {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_78fd_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_cef3 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_17bd_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_097e {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_c558_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_fdac {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_1f75_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_5ef7 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_3786_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_e895 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_2ee4_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_a0e3 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_fdf2_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_c5c7 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_5b8f_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_ccff {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_0ec2_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_ed50 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_60fb_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_dd68 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_2da5_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_e310 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_6376_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_8604 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_96cb_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_3ad2 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_7d8e_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_51f2 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_072c_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_1c44 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_8b38_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_cf3e {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_fdbf_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_24a7 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_e806_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_67ec {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_506b_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_9e3d {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_f019_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_a7bd {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_44b5_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_5dc6 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_32cb_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_89e3 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_572b_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_c7a3 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_554e_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_84cd {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_e5dd_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_1ba9 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_71aa_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_5d99 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_7ccb_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_2e2e {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_c1ac_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_e876 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut internal_ZoneVector_Variable_8b273,
        index_functor: VariableReducer_b19b_GetActiveLoopVariablesIndex,
    ) {
        internal_ZoneVector_Variable_8b273::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_acad {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        container: *mut ZoneVector_622f,
        index_functor: MaybeRedundantStoresTable_GetActiveKeysIndex,
    ) {
        ZoneVector_622f::ctor(&raw mut (*this).elements_, container);
    }
}

impl IntrusiveSet_Variable_2ea6 {
    // Adding elements while iterating is allowed.
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_fedb {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_cef3 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_097e {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_fdac {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_5ef7 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_e895 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_a0e3 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_c5c7 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_ccff {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_ed50 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_dd68 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_e310 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_8604 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_3ad2 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_51f2 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_1c44 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_cf3e {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_24a7 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_67ec {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_9e3d {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_a7bd {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_5dc6 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_89e3 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_c7a3 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_84cd {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_1ba9 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_5d99 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_2e2e {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_e876 {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: Variable) {
        *Self::Index(this, x) = internal_ZoneVector_Variable_8b273::size(&raw const (*this).elements_);
        internal_ZoneVector_Variable_8b273::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_acad {
    #[inline]
    pub unsafe fn Add(this: *mut Self, x: SnapshotTableKey_0019) {
        *Self::Index(this, x) = ZoneVector_622f::size(&raw const (*this).elements_);
        ZoneVector_622f::push_back(&raw mut (*this).elements_, &raw const x);
    }
}

impl IntrusiveSet_Variable_2ea6 {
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

impl IntrusiveSet_Variable_fedb {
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

impl IntrusiveSet_Variable_cef3 {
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

impl IntrusiveSet_Variable_097e {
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

impl IntrusiveSet_Variable_fdac {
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

impl IntrusiveSet_Variable_5ef7 {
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

impl IntrusiveSet_Variable_e895 {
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

impl IntrusiveSet_Variable_a0e3 {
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

impl IntrusiveSet_Variable_c5c7 {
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

impl IntrusiveSet_Variable_ccff {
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

impl IntrusiveSet_Variable_ed50 {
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

impl IntrusiveSet_Variable_dd68 {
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

impl IntrusiveSet_Variable_e310 {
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

impl IntrusiveSet_Variable_8604 {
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

impl IntrusiveSet_Variable_3ad2 {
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

impl IntrusiveSet_Variable_51f2 {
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

impl IntrusiveSet_Variable_1c44 {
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

impl IntrusiveSet_Variable_cf3e {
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

impl IntrusiveSet_Variable_24a7 {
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

impl IntrusiveSet_Variable_67ec {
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

impl IntrusiveSet_Variable_9e3d {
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

impl IntrusiveSet_Variable_a7bd {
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

impl IntrusiveSet_Variable_5dc6 {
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

impl IntrusiveSet_Variable_89e3 {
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

impl IntrusiveSet_Variable_c7a3 {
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

impl IntrusiveSet_Variable_84cd {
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

impl IntrusiveSet_Variable_1ba9 {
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

impl IntrusiveSet_Variable_5d99 {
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

impl IntrusiveSet_Variable_2e2e {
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

impl IntrusiveSet_Variable_e876 {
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

impl IntrusiveSet_acad {
    #[inline]
    pub unsafe fn Remove(this: *mut Self, x: SnapshotTableKey_0019) {
        let index: *mut usize = Self::Index(this, x);
        *Self::Index(this, *ZoneVector_622f::back(&raw mut (*this).elements_)) = *index;
        *ZoneVector_622f::op_index(&raw mut (*this).elements_, *index) =
            *ZoneVector_622f::back(&raw mut (*this).elements_);
        *index = IntrusiveSetIndex::kNotInSet;
        ZoneVector_622f::pop_back(&raw mut (*this).elements_);
    }
}

// Since C++17, it is possible to have a sentinel end-iterator that is not an
// iterator itself.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_2ea6_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_fedb_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_cef3_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_097e_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_fdac_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_5ef7_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_e895_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_a0e3_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_c5c7_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_ccff_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_ed50_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_dd68_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_e310_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_8604_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_3ad2_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_51f2_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_1c44_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_cf3e_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_24a7_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_67ec_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_9e3d_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_a7bd_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_5dc6_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_89e3_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_c7a3_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_84cd_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_1ba9_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_5d99_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_2e2e_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_e876_end_iterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_acad_end_iterator {
    pub _empty: u8,
}

// This iterator supports insertion (newly inserted elements will be visited
// as part of the iteration) and removal of the current element while
// iterating. Removing previously visited elements is undefined behavior.
// ATTENTION! The memory the removed element points to needs to remain alive
// until the end of the iteration.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_2ea6_iterator {
    pub set_: *const IntrusiveSet_Variable_2ea6,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_fedb_iterator {
    pub set_: *const IntrusiveSet_Variable_fedb,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_cef3_iterator {
    pub set_: *const IntrusiveSet_Variable_cef3,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_097e_iterator {
    pub set_: *const IntrusiveSet_Variable_097e,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_fdac_iterator {
    pub set_: *const IntrusiveSet_Variable_fdac,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_5ef7_iterator {
    pub set_: *const IntrusiveSet_Variable_5ef7,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_e895_iterator {
    pub set_: *const IntrusiveSet_Variable_e895,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_a0e3_iterator {
    pub set_: *const IntrusiveSet_Variable_a0e3,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_c5c7_iterator {
    pub set_: *const IntrusiveSet_Variable_c5c7,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_ccff_iterator {
    pub set_: *const IntrusiveSet_Variable_ccff,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_ed50_iterator {
    pub set_: *const IntrusiveSet_Variable_ed50,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_dd68_iterator {
    pub set_: *const IntrusiveSet_Variable_dd68,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_e310_iterator {
    pub set_: *const IntrusiveSet_Variable_e310,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_8604_iterator {
    pub set_: *const IntrusiveSet_Variable_8604,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_3ad2_iterator {
    pub set_: *const IntrusiveSet_Variable_3ad2,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_51f2_iterator {
    pub set_: *const IntrusiveSet_Variable_51f2,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_1c44_iterator {
    pub set_: *const IntrusiveSet_Variable_1c44,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_cf3e_iterator {
    pub set_: *const IntrusiveSet_Variable_cf3e,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_24a7_iterator {
    pub set_: *const IntrusiveSet_Variable_24a7,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_67ec_iterator {
    pub set_: *const IntrusiveSet_Variable_67ec,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_9e3d_iterator {
    pub set_: *const IntrusiveSet_Variable_9e3d,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_a7bd_iterator {
    pub set_: *const IntrusiveSet_Variable_a7bd,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_5dc6_iterator {
    pub set_: *const IntrusiveSet_Variable_5dc6,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_89e3_iterator {
    pub set_: *const IntrusiveSet_Variable_89e3,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_c7a3_iterator {
    pub set_: *const IntrusiveSet_Variable_c7a3,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_84cd_iterator {
    pub set_: *const IntrusiveSet_Variable_84cd,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_1ba9_iterator {
    pub set_: *const IntrusiveSet_Variable_1ba9,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_5d99_iterator {
    pub set_: *const IntrusiveSet_Variable_5d99,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_2e2e_iterator {
    pub set_: *const IntrusiveSet_Variable_2e2e,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_Variable_e876_iterator {
    pub set_: *const IntrusiveSet_Variable_e876,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet_acad_iterator {
    pub set_: *const IntrusiveSet_acad,
    pub index_: usize,
    // If the current element is removed, another element is swapped in to the
    // same position. We notice this by remembering the index memory location of
    // the last retrieved element.
    pub last_index_location_: *const usize,
}

impl IntrusiveSet_Variable_2ea6_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_2ea6) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_fedb_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_fedb) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_cef3_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_cef3) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_097e_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_097e) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_fdac_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_fdac) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_5ef7_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_5ef7) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_e895_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_e895) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_a0e3_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_a0e3) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_c5c7_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_c5c7) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_ccff_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_ccff) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_ed50_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_ed50) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_dd68_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_dd68) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_e310_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_e310) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_8604_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_8604) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_3ad2_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_3ad2) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_51f2_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_51f2) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_1c44_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_1c44) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_cf3e_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_cf3e) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_24a7_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_24a7) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_67ec_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_67ec) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_9e3d_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_9e3d) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_a7bd_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_a7bd) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_5dc6_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_5dc6) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_89e3_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_89e3) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_c7a3_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_c7a3) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_84cd_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_84cd) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_1ba9_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_1ba9) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_5d99_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_5d99) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_2e2e_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_2e2e) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_e876_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_Variable_e876) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_acad_iterator {
    #[inline]
    pub unsafe fn new(set: *const IntrusiveSet_acad) -> Self {
        Self { set_: set, index_: 0, last_index_location_: std::ptr::null::<usize>() }
    }
}

impl IntrusiveSet_Variable_2ea6_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_2ea6::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_fedb_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_fedb::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_cef3_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_cef3::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_097e_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_097e::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_fdac_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_fdac::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_5ef7_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_5ef7::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_e895_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_e895::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_a0e3_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_a0e3::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_c5c7_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_c5c7::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_ccff_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_ccff::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_ed50_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_ed50::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_dd68_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_dd68::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_e310_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_e310::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_8604_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_8604::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_3ad2_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_3ad2::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_51f2_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_51f2::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_1c44_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_1c44::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_cf3e_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_cf3e::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_24a7_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_24a7::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_67ec_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_67ec::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_9e3d_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_9e3d::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_a7bd_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_a7bd::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_5dc6_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_5dc6::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_89e3_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_89e3::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_c7a3_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_c7a3::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_84cd_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_84cd::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_1ba9_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_1ba9::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_5d99_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_5d99::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_2e2e_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_2e2e::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_e876_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Variable {
        let result =
            *internal_ZoneVector_Variable_8b273::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_Variable_e876::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_acad_iterator {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> SnapshotTableKey_0019 {
        let result = *ZoneVector_622f::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_);
        (*this).last_index_location_ = IntrusiveSet_acad::Index((*this).set_, result);
        result
    }
}

impl IntrusiveSet_Variable_2ea6_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_2ea6::Index(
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

impl IntrusiveSet_Variable_fedb_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_fedb::Index(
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

impl IntrusiveSet_Variable_cef3_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_cef3::Index(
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

impl IntrusiveSet_Variable_097e_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_097e::Index(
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

impl IntrusiveSet_Variable_fdac_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_fdac::Index(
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

impl IntrusiveSet_Variable_5ef7_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_5ef7::Index(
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

impl IntrusiveSet_Variable_e895_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_e895::Index(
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

impl IntrusiveSet_Variable_a0e3_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_a0e3::Index(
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

impl IntrusiveSet_Variable_c5c7_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_c5c7::Index(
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

impl IntrusiveSet_Variable_ccff_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_ccff::Index(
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

impl IntrusiveSet_Variable_ed50_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_ed50::Index(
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

impl IntrusiveSet_Variable_dd68_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_dd68::Index(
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

impl IntrusiveSet_Variable_e310_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_e310::Index(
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

impl IntrusiveSet_Variable_8604_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_8604::Index(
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

impl IntrusiveSet_Variable_3ad2_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_3ad2::Index(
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

impl IntrusiveSet_Variable_51f2_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_51f2::Index(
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

impl IntrusiveSet_Variable_1c44_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_1c44::Index(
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

impl IntrusiveSet_Variable_cf3e_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_cf3e::Index(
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

impl IntrusiveSet_Variable_24a7_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_24a7::Index(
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

impl IntrusiveSet_Variable_67ec_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_67ec::Index(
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

impl IntrusiveSet_Variable_9e3d_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_9e3d::Index(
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

impl IntrusiveSet_Variable_a7bd_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_a7bd::Index(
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

impl IntrusiveSet_Variable_5dc6_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_5dc6::Index(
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

impl IntrusiveSet_Variable_89e3_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_89e3::Index(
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

impl IntrusiveSet_Variable_c7a3_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_c7a3::Index(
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

impl IntrusiveSet_Variable_84cd_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_84cd::Index(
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

impl IntrusiveSet_Variable_1ba9_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_1ba9::Index(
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

impl IntrusiveSet_Variable_5d99_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_5d99::Index(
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

impl IntrusiveSet_Variable_2e2e_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_2e2e::Index(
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

impl IntrusiveSet_Variable_e876_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_Variable_e876::Index(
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

impl IntrusiveSet_acad_iterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*this).index_ < ZoneVector_622f::size(&raw const (*(*this).set_).elements_)
            && (*this).last_index_location_
                == IntrusiveSet_acad::Index(
                    (*this).set_,
                    *ZoneVector_622f::op_index_const(&raw const (*(*this).set_).elements_, (*this).index_),
                ) as *const usize
        {
            (*this).index_ = (*this).index_.wrapping_add(1);
        }
        this
    }
}

impl IntrusiveSet_Variable_2ea6_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_2ea6_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_fedb_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_fedb_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_cef3_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_cef3_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_097e_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_097e_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_fdac_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_fdac_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_5ef7_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_5ef7_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_e895_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_e895_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_a0e3_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_a0e3_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_c5c7_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_c5c7_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_ccff_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_ccff_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_ed50_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_ed50_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_dd68_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_dd68_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_e310_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_e310_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_8604_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_8604_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_3ad2_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_3ad2_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_51f2_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_51f2_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_1c44_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_1c44_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_cf3e_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_cf3e_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_24a7_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_24a7_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_67ec_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_67ec_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_9e3d_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_9e3d_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_a7bd_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_a7bd_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_5dc6_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_5dc6_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_89e3_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_89e3_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_c7a3_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_c7a3_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_84cd_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_84cd_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_1ba9_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_1ba9_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_5d99_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_5d99_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_2e2e_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_2e2e_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_e876_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_Variable_e876_end_iterator) -> bool {
        (*this).index_ < internal_ZoneVector_Variable_8b273::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_acad_iterator {
    #[inline]
    pub unsafe fn op_ne(this: *const Self, p1: IntrusiveSet_acad_end_iterator) -> bool {
        (*this).index_ < ZoneVector_622f::size(&raw const (*(*this).set_).elements_)
    }
}

impl IntrusiveSet_Variable_2ea6 {
    // These iterators are only intended for range-based for loops.
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_2ea6_iterator {
        IntrusiveSet_Variable_2ea6_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_fedb {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_fedb_iterator {
        IntrusiveSet_Variable_fedb_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_cef3 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_cef3_iterator {
        IntrusiveSet_Variable_cef3_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_097e {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_097e_iterator {
        IntrusiveSet_Variable_097e_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_fdac {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_fdac_iterator {
        IntrusiveSet_Variable_fdac_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_5ef7 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_5ef7_iterator {
        IntrusiveSet_Variable_5ef7_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_e895 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_e895_iterator {
        IntrusiveSet_Variable_e895_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_a0e3 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_a0e3_iterator {
        IntrusiveSet_Variable_a0e3_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_c5c7 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_c5c7_iterator {
        IntrusiveSet_Variable_c5c7_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_ccff {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_ccff_iterator {
        IntrusiveSet_Variable_ccff_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_ed50 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_ed50_iterator {
        IntrusiveSet_Variable_ed50_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_dd68 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_dd68_iterator {
        IntrusiveSet_Variable_dd68_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_e310 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_e310_iterator {
        IntrusiveSet_Variable_e310_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_8604 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_8604_iterator {
        IntrusiveSet_Variable_8604_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_3ad2 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_3ad2_iterator {
        IntrusiveSet_Variable_3ad2_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_51f2 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_51f2_iterator {
        IntrusiveSet_Variable_51f2_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_1c44 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_1c44_iterator {
        IntrusiveSet_Variable_1c44_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_cf3e {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_cf3e_iterator {
        IntrusiveSet_Variable_cf3e_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_24a7 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_24a7_iterator {
        IntrusiveSet_Variable_24a7_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_67ec {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_67ec_iterator {
        IntrusiveSet_Variable_67ec_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_9e3d {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_9e3d_iterator {
        IntrusiveSet_Variable_9e3d_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_a7bd {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_a7bd_iterator {
        IntrusiveSet_Variable_a7bd_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_5dc6 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_5dc6_iterator {
        IntrusiveSet_Variable_5dc6_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_89e3 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_89e3_iterator {
        IntrusiveSet_Variable_89e3_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_c7a3 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_c7a3_iterator {
        IntrusiveSet_Variable_c7a3_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_84cd {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_84cd_iterator {
        IntrusiveSet_Variable_84cd_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_1ba9 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_1ba9_iterator {
        IntrusiveSet_Variable_1ba9_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_5d99 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_5d99_iterator {
        IntrusiveSet_Variable_5d99_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_2e2e {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_2e2e_iterator {
        IntrusiveSet_Variable_2e2e_iterator::new(this)
    }
}

impl IntrusiveSet_Variable_e876 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_Variable_e876_iterator {
        IntrusiveSet_Variable_e876_iterator::new(this)
    }
}

impl IntrusiveSet_acad {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> IntrusiveSet_acad_iterator { IntrusiveSet_acad_iterator::new(this) }
}

impl IntrusiveSet_Variable_2ea6 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_2ea6_end_iterator {
        IntrusiveSet_Variable_2ea6_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_fedb {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_fedb_end_iterator {
        IntrusiveSet_Variable_fedb_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_cef3 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_cef3_end_iterator {
        IntrusiveSet_Variable_cef3_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_097e {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_097e_end_iterator {
        IntrusiveSet_Variable_097e_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_fdac {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_fdac_end_iterator {
        IntrusiveSet_Variable_fdac_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_5ef7 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_5ef7_end_iterator {
        IntrusiveSet_Variable_5ef7_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_e895 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_e895_end_iterator {
        IntrusiveSet_Variable_e895_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_a0e3 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_a0e3_end_iterator {
        IntrusiveSet_Variable_a0e3_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_c5c7 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_c5c7_end_iterator {
        IntrusiveSet_Variable_c5c7_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_ccff {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_ccff_end_iterator {
        IntrusiveSet_Variable_ccff_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_ed50 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_ed50_end_iterator {
        IntrusiveSet_Variable_ed50_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_dd68 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_dd68_end_iterator {
        IntrusiveSet_Variable_dd68_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_e310 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_e310_end_iterator {
        IntrusiveSet_Variable_e310_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_8604 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_8604_end_iterator {
        IntrusiveSet_Variable_8604_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_3ad2 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_3ad2_end_iterator {
        IntrusiveSet_Variable_3ad2_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_51f2 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_51f2_end_iterator {
        IntrusiveSet_Variable_51f2_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_1c44 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_1c44_end_iterator {
        IntrusiveSet_Variable_1c44_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_cf3e {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_cf3e_end_iterator {
        IntrusiveSet_Variable_cf3e_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_24a7 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_24a7_end_iterator {
        IntrusiveSet_Variable_24a7_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_67ec {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_67ec_end_iterator {
        IntrusiveSet_Variable_67ec_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_9e3d {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_9e3d_end_iterator {
        IntrusiveSet_Variable_9e3d_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_a7bd {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_a7bd_end_iterator {
        IntrusiveSet_Variable_a7bd_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_5dc6 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_5dc6_end_iterator {
        IntrusiveSet_Variable_5dc6_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_89e3 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_89e3_end_iterator {
        IntrusiveSet_Variable_89e3_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_c7a3 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_c7a3_end_iterator {
        IntrusiveSet_Variable_c7a3_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_84cd {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_84cd_end_iterator {
        IntrusiveSet_Variable_84cd_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_1ba9 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_1ba9_end_iterator {
        IntrusiveSet_Variable_1ba9_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_5d99 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_5d99_end_iterator {
        IntrusiveSet_Variable_5d99_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_2e2e {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_2e2e_end_iterator {
        IntrusiveSet_Variable_2e2e_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_e876 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_Variable_e876_end_iterator {
        IntrusiveSet_Variable_e876_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_acad {
    #[inline]
    pub unsafe fn end(this: *const Self) -> IntrusiveSet_acad_end_iterator {
        IntrusiveSet_acad_end_iterator { _empty: 0 }
    }
}

impl IntrusiveSet_Variable_2ea6 {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_fedb {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_cef3 {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_097e {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_fdac {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_5ef7 {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_e895 {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_a0e3 {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_c5c7 {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_ccff {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_ed50 {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_dd68 {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_e310 {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_8604 {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_3ad2 {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_51f2 {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_1c44 {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_cf3e {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_24a7 {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_67ec {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_9e3d {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_a7bd {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_5dc6 {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_89e3 {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_c7a3 {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_84cd {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_1ba9 {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_5d99 {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_2e2e {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_Variable_e876 {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}

impl IntrusiveSet_acad {
    #[inline]
    pub unsafe fn Index(this: *const Self, x: SnapshotTableKey_0019) -> *mut usize {
        &raw mut (*(*this).index_functor_.call(x)).value
    }
}
