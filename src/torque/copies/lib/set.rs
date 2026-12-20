// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/set

use crate::lib::__functional::operations::less_string;
use crate::lib::__tree::{__tree_const_iterator_string_3d7e, __tree_string_f36e};
use crate::lib::__utility::pair::pair_3654;
use crate::lib::initializer_list::initializer_list_string;
use crate::lib::set::set_string;
use crate::lib::string::string;
use crate::src::torque::copies::lib::__algorithm::equal::equal_25cc;
use crate::src::torque::copies::lib::__functional::operations::{
    less_CppInclude, less_SourceId, less_const_Item_ptr, less_pair_TorqueMacro_ptr_SourceId,
};
use crate::src::torque::copies::lib::__tree::{
    __tree_CppInclude_ab2b, __tree_SourceId_020c, __tree_SourcePosition_9a22, __tree_a362, __tree_const_Item_ptr_9199,
    __tree_const_Type_ptr_5ef6, __tree_const_iterator_CppInclude_d6fb, __tree_const_iterator_SourceId_0310,
    __tree_const_iterator_const_Item_ptr_8a12, __tree_const_iterator_const_Type_ptr_01d5,
    op_ne___tree_const_iterator_string_3d7e_ref,
};
use crate::src::torque::copies::lib::__utility::pair::{
    pair_00cc, pair_3cc8, pair_93e9, pair_TorqueMacro_ptr_SourceId, pair_f945, pair_fd9f,
};
use crate::src::torque::copies::lib::initializer_list::initializer_list_const_Type_ptr;
use crate::src::torque::earley_parser::Item;
use crate::src::torque::global_context::CppInclude;
use crate::src::torque::source_positions::SourceId;
use crate::src::torque::types::{Type, TypeLess};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_const_Item_ptr {
    pub __tree_: __tree_const_Item_ptr_9199,
}

impl rt::Destroy for set_const_Item_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_const_Item_ptr) { set_const_Item_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_const_Type_ptr_TypeLess {
    pub __tree_: __tree_const_Type_ptr_5ef6,
}

impl rt::Destroy for set_const_Type_ptr_TypeLess {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_const_Type_ptr_TypeLess) { set_const_Type_ptr_TypeLess::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_pair_TorqueMacro_ptr_SourceId {
    pub __tree_: __tree_a362,
}

impl rt::Destroy for set_pair_TorqueMacro_ptr_SourceId {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_pair_TorqueMacro_ptr_SourceId) { set_pair_TorqueMacro_ptr_SourceId::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_CppInclude {
    pub __tree_: __tree_CppInclude_ab2b,
}

impl rt::Destroy for set_CppInclude {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_CppInclude) { set_CppInclude::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_SourceId {
    pub __tree_: __tree_SourceId_020c,
}

impl rt::Destroy for set_SourceId {
    #[inline(always)]
    unsafe fn destroy(this: *mut set_SourceId) { set_SourceId::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct set_SourcePosition {
    pub __tree_: __tree_SourcePosition_9a22,
}

impl set_const_Item_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_const_Item_ptr_9199::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_const_Item_ptr));
    }
}

impl set_pair_TorqueMacro_ptr_SourceId {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_a362::ctor_less_pair_TorqueMacro_ptr_SourceId_ref(
            &raw mut (*this).__tree_,
            rt::zeroed!(less_pair_TorqueMacro_ptr_SourceId),
        );
    }
}

impl set_string {
    #[inline]
    pub unsafe fn __Cr_ctor_0ca7a(this: *mut Self) {
        __tree_string_f36e::__Cr_ctor_less_string_ref_c5c1a(&raw mut (*this).__tree_, rt::zeroed!(less_string));
    }
}

impl set_CppInclude {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_CppInclude_ab2b::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_CppInclude));
    }
}

impl set_SourceId {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_SourceId_020c::ctor(&raw mut (*this).__tree_, rt::zeroed!(less_SourceId));
    }
}

impl set_const_Type_ptr_TypeLess {
    #[inline]
    pub unsafe fn __Cr_ctor_set_const_Type_ptr_TypeLess_ref_0da94(this: *mut Self, __s: *const Self) {
        __tree_const_Type_ptr_5ef6::__Cr_ctor___tree_const_Type_ptr_5ef6_ref_2a1a9(
            &raw mut (*this).__tree_,
            &raw const (*__s).__tree_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_set_const_Type_ptr_TypeLess_ref_f00ac(this: *mut Self, __s: *mut Self) {
        __tree_const_Type_ptr_5ef6::__Cr_ctor___tree_const_Type_ptr_5ef6_ref_43b33(
            &raw mut (*this).__tree_,
            &raw mut (*__s).__tree_,
        );
    }
}

impl set_pair_TorqueMacro_ptr_SourceId {
    #[inline]
    pub unsafe fn ctor_set_pair_TorqueMacro_ptr_SourceId_ref(this: *mut Self, __s: *mut Self) {
        __tree_a362::ctor(&raw mut (*this).__tree_, &raw mut (*__s).__tree_);
    }
}

impl set_CppInclude {
    #[inline]
    pub unsafe fn ctor_set_CppInclude_ref(this: *mut Self, __s: *mut Self) {
        __tree_CppInclude_ab2b::ctor___tree_CppInclude_ab2b_ref(&raw mut (*this).__tree_, &raw mut (*__s).__tree_);
    }
}

impl set_const_Type_ptr_TypeLess {
    #[inline]
    pub unsafe fn ctor_initializer_list_const_Type_ptr(
        this: *mut Self,
        __il: initializer_list_const_Type_ptr,
        __comp: TypeLess,
    ) {
        __tree_const_Type_ptr_5ef6::ctor(&raw mut (*this).__tree_, __comp);
        Self::insert_const_Type_ptr_ptr(this, __il.begin(), __il.end());
    }
}

impl set_string {
    #[inline]
    pub unsafe fn __Cr_ctor_initializer_list_string_less_string_ref_de157(
        this: *mut Self,
        __il: initializer_list_string,
        __comp: less_string,
    ) {
        __tree_string_f36e::__Cr_ctor_less_string_ref_c5c1a(&raw mut (*this).__tree_, __comp);
        Self::__Cr_insert_const_string_ptr_string_ptr_string_ptr_783_88fcd(this, __il.begin(), __il.end());
    }
}

impl set_const_Item_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_const_Item_ptr_9199::dtor(&raw mut (*this).__tree_); }
}

impl set_const_Type_ptr_TypeLess {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_const_Type_ptr_5ef6::dtor(&raw mut (*this).__tree_); }
}

impl set_pair_TorqueMacro_ptr_SourceId {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_a362::dtor(&raw mut (*this).__tree_); }
}

impl set_CppInclude {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_CppInclude_ab2b::dtor(&raw mut (*this).__tree_); }
}

impl set_SourceId {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_SourceId_020c::dtor(&raw mut (*this).__tree_); }
}

impl set_SourcePosition {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_SourcePosition_9a22::dtor(&raw mut (*this).__tree_); }
}

impl set_const_Item_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_const_Item_ptr_8a12 {
        __tree_const_iterator_const_Item_ptr_8a12::new(__tree_const_Item_ptr_9199::begin(&raw mut (*this).__tree_))
    }
}

impl set_const_Type_ptr_TypeLess {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_const_Type_ptr_01d5 {
        __tree_const_iterator_const_Type_ptr_01d5::new(__tree_const_Type_ptr_5ef6::begin(&raw mut (*this).__tree_))
    }
}

impl set_string {
    #[inline]
    pub unsafe fn __Cr_begin_8e8e6(this: *mut Self) -> __tree_const_iterator_string_3d7e {
        __tree_const_iterator_string_3d7e::__Cr_new___tree_iterator_string_d3f1_49ad2(
            __tree_string_f36e::__Cr_begin_a5b9a(&raw mut (*this).__tree_),
        )
    }
}

impl set_SourceId {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_const_iterator_SourceId_0310 {
        __tree_const_iterator_SourceId_0310::new(__tree_SourceId_020c::begin(&raw mut (*this).__tree_))
    }
}

impl set_const_Type_ptr_TypeLess {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __tree_const_iterator_const_Type_ptr_01d5 {
        __tree_const_Type_ptr_5ef6::begin_const(&raw const (*this).__tree_)
    }
}

impl set_CppInclude {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_CppInclude_d6fb {
        __tree_CppInclude_ab2b::begin(&raw const (*this).__tree_)
    }
}

impl set_const_Item_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_const_Item_ptr_8a12 {
        __tree_const_iterator_const_Item_ptr_8a12::new(__tree_const_Item_ptr_9199::end(&raw mut (*this).__tree_))
    }
}

impl set_const_Type_ptr_TypeLess {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_const_Type_ptr_01d5 {
        __tree_const_iterator_const_Type_ptr_01d5::new(__tree_const_Type_ptr_5ef6::end(&raw mut (*this).__tree_))
    }
}

impl set_string {
    #[inline]
    pub unsafe fn __Cr_end_b8ad5(this: *mut Self) -> __tree_const_iterator_string_3d7e {
        __tree_const_iterator_string_3d7e::__Cr_new___tree_iterator_string_d3f1_49ad2(
            __tree_string_f36e::__Cr_end_45ed2(&raw mut (*this).__tree_),
        )
    }
}

impl set_SourceId {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_const_iterator_SourceId_0310 {
        __tree_const_iterator_SourceId_0310::new(__tree_SourceId_020c::end(&raw mut (*this).__tree_))
    }
}

impl set_const_Type_ptr_TypeLess {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __tree_const_iterator_const_Type_ptr_01d5 {
        __tree_const_Type_ptr_5ef6::end_const(&raw const (*this).__tree_)
    }
}

impl set_string {
    #[inline]
    pub unsafe fn __Cr_end_const_dd5da(this: *const Self) -> __tree_const_iterator_string_3d7e {
        __tree_string_f36e::__Cr_end_const_76506(&raw const (*this).__tree_)
    }
}

impl set_CppInclude {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_CppInclude_d6fb {
        __tree_CppInclude_ab2b::end(&raw const (*this).__tree_)
    }
}

impl set_const_Type_ptr_TypeLess {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __tree_const_Type_ptr_5ef6::size(&raw const (*this).__tree_) == 0 }
}

impl set_string {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __tree_string_f36e::__Cr_size_const_33f98(&raw const (*this).__tree_) == 0
    }
}

impl set_const_Type_ptr_TypeLess {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __tree_const_Type_ptr_5ef6::size(&raw const (*this).__tree_) }
}

impl set_string {
    #[inline]
    pub unsafe fn __Cr_size_const_055fd(this: *const Self) -> usize {
        __tree_string_f36e::__Cr_size_const_33f98(&raw const (*this).__tree_)
    }
}

impl set_const_Type_ptr_TypeLess {
    #[inline]
    pub unsafe fn __Cr_insert_Type_ptr_ref_b53f6(this: *mut Self, __v: *const *const Type) -> pair_fd9f {
        pair_fd9f::new_e91d(__tree_const_Type_ptr_5ef6::__emplace_unique_Type_ptr_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_pair_TorqueMacro_ptr_SourceId {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *const pair_TorqueMacro_ptr_SourceId) -> pair_3cc8 {
        pair_3cc8::new_2f02(__tree_a362::__emplace_unique_cdd6(&raw mut (*this).__tree_, __v))
    }
}

impl set_string {
    #[inline]
    pub unsafe fn __Cr_insert_string_ref_f2ea3(this: *mut Self, __v: *const string) -> pair_3654 {
        pair_3654::new_037c(__tree_string_f36e::__Cr___emplace_unique_string_ref_string_ref_1076_30f2d(
            &raw mut (*this).__tree_,
            __v,
        ))
    }
}

impl set_SourceId {
    #[inline]
    pub unsafe fn __Cr_insert_SourceId_ref_5ea2a(this: *mut Self, __v: *const SourceId) -> pair_93e9 {
        pair_93e9::new_babe(__tree_SourceId_020c::__emplace_unique_SourceId_ref(&raw mut (*this).__tree_, __v))
    }
}

impl set_const_Type_ptr_TypeLess {
    #[inline]
    pub unsafe fn insert_const_Type_ptr_ptr(this: *mut Self, __first: *const *const Type, __last: *const *const Type) {
        __tree_const_Type_ptr_5ef6::__insert_range_unique_9b15(&raw mut (*this).__tree_, __first, __last);
    }
}

impl set_string {
    #[inline]
    pub unsafe fn __Cr_insert_const_string_ptr_string_ptr_string_ptr_783_88fcd(
        this: *mut Self,
        __first: *const string,
        __last: *const string,
    ) {
        __tree_string_f36e::__insert_range_unique_const_string_ptr_2494(&raw mut (*this).__tree_, __first, __last);
    }
}

impl set_const_Item_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut *const Item) -> pair_f945 {
        pair_f945::new_18e5(__tree_const_Item_ptr_9199::__emplace_unique_const_Item_ptr(&raw mut (*this).__tree_, __v))
    }
}

impl set_const_Type_ptr_TypeLess {
    #[inline]
    pub unsafe fn __Cr_insert_Type_ptr_ref_d455c(this: *mut Self, __v: *mut *const Type) -> pair_fd9f {
        pair_fd9f::new_e91d(__tree_const_Type_ptr_5ef6::__emplace_unique_const_Type_ptr(&raw mut (*this).__tree_, __v))
    }
}

impl set_string {
    #[inline]
    pub unsafe fn __Cr_insert_string_ref_7deed(this: *mut Self, __v: *mut string) -> pair_3654 {
        pair_3654::new_037c(__tree_string_f36e::__Cr___emplace_unique_string_string_ref_1076_7f4bc(
            &raw mut (*this).__tree_,
            __v,
        ))
    }
}

impl set_CppInclude {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __v: *mut CppInclude) -> pair_00cc {
        pair_00cc::new_ba52(__tree_CppInclude_ab2b::__emplace_unique_CppInclude(&raw mut (*this).__tree_, __v))
    }
}

impl set_SourceId {
    #[inline]
    pub unsafe fn __Cr_insert_SourceId_ref_42a83(this: *mut Self, __v: *mut SourceId) -> pair_93e9 {
        pair_93e9::new_babe(__tree_SourceId_020c::__emplace_unique_SourceId(&raw mut (*this).__tree_, __v))
    }
}

impl set_const_Type_ptr_TypeLess {
    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        __p: __tree_const_iterator_const_Type_ptr_01d5,
    ) -> __tree_const_iterator_const_Type_ptr_01d5 {
        __tree_const_iterator_const_Type_ptr_01d5::new(__tree_const_Type_ptr_5ef6::erase(&raw mut (*this).__tree_, __p))
    }
}

impl set_string {
    #[inline]
    pub unsafe fn __Cr_find_string_ref_const_e38d4(
        this: *const Self,
        __k: *const string,
    ) -> __tree_const_iterator_string_3d7e {
        __tree_string_f36e::__Cr_find_string_string_ref_const_1267_a05b9(&raw const (*this).__tree_, __k)
    }
}

impl set_SourceId {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const SourceId) -> usize {
        __tree_SourceId_020c::__count_unique_SourceId(&raw const (*this).__tree_, __k)
    }
}

impl set_string {
    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const string) -> bool {
        op_ne___tree_const_iterator_string_3d7e_ref(
            Self::__Cr_find_string_ref_const_e38d4(this, __k),
            Self::__Cr_end_const_dd5da(this),
        )
    }
}

#[inline]
pub unsafe fn op_eq_const_Type_ptr_2b8f(
    __x: *const set_const_Type_ptr_TypeLess,
    __y: *const set_const_Type_ptr_TypeLess,
) -> bool {
    set_const_Type_ptr_TypeLess::size(__x) == set_const_Type_ptr_TypeLess::size(__y)
        && equal_25cc(
            set_const_Type_ptr_TypeLess::begin_const(__x),
            set_const_Type_ptr_TypeLess::end_const(__x),
            set_const_Type_ptr_TypeLess::begin_const(__y),
        )
}
