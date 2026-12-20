// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/unordered_map

use crate::lib::__functional::hash::__hash_impl_usize;
use crate::lib::__functional::operations::{equal_to_string, equal_to_usize};
use crate::lib::__hash_table::__hash_table_9907;
use crate::lib::__memory::pointer_traits::pointer_traits_pair_const_string_usize_ptr;
use crate::lib::__utility::pair::{pair_const_string_usize, pair_i32_i32};
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::string::{__string_hash_i8_allocator_i8, string};
use crate::lib::tuple::forward_as_tuple;
use crate::lib::unordered_map::{
    __unordered_map_equal_string_e87e, __unordered_map_hasher_string_3c4e, unordered_map_string_usize,
};
use crate::src::copies::lib::__functional::hash::hash_i32;
use crate::src::copies::lib::__functional::operations::equal_to_i32;
use crate::src::copies::lib::__hash_table::{
    __hash_const_iterator_2b57, __hash_iterator_a5d7, __hash_iterator_d41a, __hash_table_1382, __hash_table_1b2b,
    __hash_table_1c7b, __hash_table_44bf, __hash_table_89cd, __hash_table_93fc, __hash_table_b057, __hash_table_b6ed,
    __hash_table_d300, __hash_table_ee0a, __hash_table_ee5b, __hash_table_efee, __hash_table_fd44,
    op_eq___hash_iterator_a5d7_ref,
};
use crate::src::copies::lib::__memory::pointer_traits::pointer_traits_pair_const_i32_i32_ptr;
use crate::src::copies::lib::__utility::pair::{pair_const_i32_i32, pair_const_string_i32};
use crate::src::copies::lib::tuple::{forward_as_tuple_i32, forward_as_tuple_string_ref, forward_as_tuple_u32};
use crate::src::copies::lib::unordered_map::{
    BranchHintInfo, __hash_map_const_iterator_d820, __hash_map_iterator_2f15, __unordered_map_equal_i32_7bb9,
    __unordered_map_hasher_i32_59a3, unordered_map_i32_Constant_58c4, unordered_map_i32_Node_ptr_6f58,
    unordered_map_i32_String16, unordered_map_i32_a718, unordered_map_i32_i32, unordered_map_isize_Node_ptr_dfcb,
    unordered_map_pair_i32_i8_0fc6, unordered_map_pair_isize_i8_38fc, unordered_map_string_i32,
    unordered_map_u32_BranchHint, unordered_map_u32_i32_hash_u32_6d8c, unordered_map_usize_vector_usize,
};
use crate::src::inspector::string_16::String16;
use crate::src::objects::script::Script_Type;
use crate::src::torque::copies::lib::__hash_table::{__hash_iterator_0631, __hash_iterator_8302, __hash_table_29a1};
use crate::src::torque::copies::lib::__utility::pair::pair_const_string_bool;
use crate::src::torque::copies::lib::unordered_map::{
    __hash_map_iterator_8d45, __hash_map_iterator_d263, __unordered_map_equal_string_7c9c,
    __unordered_map_hasher_string_1461, unordered_map_string_bool,
};
use crate::src::wasm::branch_hint_map::BranchHintMap;
use crate::test_::unittests::copies::lib::__functional::hash::__hash_impl_Type;
use crate::test_::unittests::copies::lib::__functional::operations::equal_to_Type;
use crate::test_::unittests::copies::lib::__hash_table::{
    __hash_const_iterator_539c, __hash_const_iterator_84fe, __hash_iterator_17f6, __hash_iterator_677f,
    __hash_iterator_fa54, __hash_table_02c7, __hash_table_4677, __hash_table_92c2, __hash_table_b095,
    op_eq___hash_const_iterator_539c_ref, op_eq___hash_const_iterator_84fe_ref, op_eq___hash_iterator_17f6_ref,
    op_eq___hash_iterator_677f_ref, op_eq___hash_iterator_fa54_ref,
};
use crate::test_::unittests::copies::lib::__memory::pointer_traits::{
    pointer_traits_be4b, pointer_traits_f3dc, pointer_traits_pair_const_string_CachedKey_ptr,
    pointer_traits_pair_const_usize_string_ptr,
};
use crate::test_::unittests::copies::lib::__utility::pair::{
    pair_2ce3, pair_310d, pair_a550, pair_aed1, pair_const_Type_i32, pair_const_string_CachedKey,
    pair_const_string_unique_ptr_Entry, pair_const_usize_string, pair_e3db, pair_efae, pair_i8_ptr_bool,
};
use crate::test_::unittests::copies::lib::tuple::forward_as_tuple_Type;
use crate::test_::unittests::objects::swiss_name_dictionary_infra::CachedKey;

impl __unordered_map_hasher_i32_59a3 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        hash_i32::__Cr_op_assign_hash_i32_ref_ec1d8(this as *mut hash_i32, *(&raw mut p1 as *mut hash_i32));
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_string_869c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_string_027c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_usize_07aa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_Type_ba31 {
    pub _empty: u8,
}

impl __unordered_map_hasher_string_1461 {
    #[inline]
    pub unsafe fn __Cr_new_23f6e() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_string_869c {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_string_027c {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_usize_07aa {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_Type_ba31 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_string_1461 {
    #[inline]
    pub unsafe fn call_pair_const_string_bool_ref(mut self, __x: *const pair_const_string_bool) -> usize {
        (*(&raw mut self as *const __string_hash_i8_allocator_i8)).call(&raw const (*__x).first)
    }
}

impl __unordered_map_hasher_string_869c {
    #[inline]
    pub unsafe fn call_pair_const_string_unique_ptr_Entry_ref(
        mut self,
        __x: *const pair_const_string_unique_ptr_Entry,
    ) -> usize {
        (*(&raw mut self as *const __string_hash_i8_allocator_i8)).call(&raw const (*__x).first)
    }

    #[inline]
    pub unsafe fn call(mut self, __x: *const string) -> usize {
        (*(&raw mut self as *const __string_hash_i8_allocator_i8)).call(__x)
    }
}

impl __unordered_map_hasher_string_3c4e {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_const_eb9fa(mut self, __x: *const string) -> usize {
        (*(&raw mut self as *const __string_hash_i8_allocator_i8)).call(__x)
    }
}

impl __unordered_map_hasher_string_027c {
    #[inline]
    pub unsafe fn call(mut self, __x: *const string) -> usize {
        (*(&raw mut self as *const __string_hash_i8_allocator_i8)).call(__x)
    }
}

impl __unordered_map_hasher_usize_07aa {
    #[inline]
    pub unsafe fn call(mut self, __x: usize) -> usize {
        (*(&raw mut self as *const __hash_impl_usize)).__Cr_call_usize_const_9a2ca(__x)
    }
}

impl __unordered_map_hasher_Type_ba31 {
    #[inline]
    pub unsafe fn call(mut self, __x: Script_Type) -> usize { (*(&raw mut self as *const __hash_impl_Type)).call(__x) }
}

impl __unordered_map_equal_i32_7bb9 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, mut p1: Self) -> *mut Self {
        equal_to_i32::__Cr_op_assign_equal_to_i32_ref_0fc24(
            this as *mut equal_to_i32,
            *(&raw mut p1 as *mut equal_to_i32),
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_string_5433 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_string_c963 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_usize_ad71 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_Type_16c6 {
    pub _empty: u8,
}

impl __unordered_map_equal_string_7c9c {
    #[inline]
    pub unsafe fn __Cr_new_2cde4() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_string_5433 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_string_c963 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_usize_ad71 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_Type_16c6 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_string_7c9c {
    #[inline]
    pub unsafe fn call_pair_const_string_bool_ref(
        mut self,
        __x: *const pair_const_string_bool,
        __y: *const pair_const_string_bool,
    ) -> bool {
        (*(&raw mut self as *const equal_to_string))
            .__Cr_call_string_ref_string_ref_const_d583a(&raw const (*__x).first, &raw const (*__y).first)
    }
}

impl __unordered_map_equal_string_5433 {
    #[inline]
    pub unsafe fn call_pair_const_string_unique_ptr_Entry_ref(
        mut self,
        __x: *const pair_const_string_unique_ptr_Entry,
        __y: *const pair_const_string_unique_ptr_Entry,
    ) -> bool {
        (*(&raw mut self as *const equal_to_string))
            .__Cr_call_string_ref_string_ref_const_d583a(&raw const (*__x).first, &raw const (*__y).first)
    }

    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_string_unique_ptr_Entry, __y: *const string) -> bool {
        (*(&raw mut self as *const equal_to_string))
            .__Cr_call_string_ref_string_ref_const_d583a(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_string_e87e {
    #[inline]
    pub unsafe fn __Cr_call_pair_const_string_usize_ref_string_ref_const_2d07f(
        mut self,
        __x: *const pair_const_string_usize,
        __y: *const string,
    ) -> bool {
        (*(&raw mut self as *const equal_to_string))
            .__Cr_call_string_ref_string_ref_const_d583a(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_string_c963 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_string_CachedKey, __y: *const string) -> bool {
        (*(&raw mut self as *const equal_to_string))
            .__Cr_call_string_ref_string_ref_const_d583a(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_usize_ad71 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_usize_string, __y: usize) -> bool {
        (*(&raw mut self as *const equal_to_usize)).__Cr_call_usize_ref_usize_ref_const_38365((*__x).first, __y)
    }
}

impl __unordered_map_equal_Type_16c6 {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_Type_i32, __y: Script_Type) -> bool {
        (*(&raw mut self as *const equal_to_Type)).call(__x.first, __y)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_cdbb {
    pub __i_: __hash_iterator_a5d7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_bca2 {
    pub __i_: __hash_iterator_17f6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_34b2 {
    pub __i_: __hash_iterator_fa54,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_6473 {
    pub __i_: __hash_iterator_677f,
}

impl __hash_map_iterator_cdbb {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __hash_iterator_a5d7::new() } }
}

impl __hash_map_iterator_2f15 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __hash_iterator_d41a::new() } }
}

impl __hash_map_iterator_cdbb {
    #[inline]
    pub unsafe fn new___hash_iterator_a5d7(__i: __hash_iterator_a5d7) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_d263 {
    #[inline]
    pub unsafe fn __Cr_new___hash_iterator_8302_87fca(__i: __hash_iterator_8302) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_bca2 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_17f6) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_8d45 {
    #[inline]
    pub unsafe fn __Cr_new___hash_iterator_0631_18643(__i: __hash_iterator_0631) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_34b2 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_fa54) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_6473 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_677f) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_cdbb {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_i32_i32 { self.__i_.op_deref() }
}

impl __hash_map_iterator_bca2 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_string_unique_ptr_Entry { self.__i_.op_deref() }
}

impl __hash_map_iterator_6473 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_usize_string { self.__i_.op_deref() }
}

impl __hash_map_iterator_cdbb {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_i32_i32 {
        pointer_traits_pair_const_i32_i32_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_bca2 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_string_unique_ptr_Entry {
        pointer_traits_be4b::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_8d45 {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_710de(self) -> *mut pair_const_string_usize {
        pointer_traits_pair_const_string_usize_ptr::__Cr_pointer_to_pair_const_string_usize_ref_80e27(
            self.__i_.__Cr_op_deref_const_aad1e(),
        )
    }
}

impl __hash_map_iterator_34b2 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_string_CachedKey {
        pointer_traits_pair_const_string_CachedKey_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_6473 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_usize_string {
        pointer_traits_pair_const_usize_string_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_cdbb {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_a5d7::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_2f15 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_d41a::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_bca2 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_17f6::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_iterator_6473 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_677f::op_inc(&raw mut (*this).__i_);
        this
    }
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_8d45_ref(__x: __hash_map_iterator_8d45, __y: __hash_map_iterator_8d45) -> bool {
    crate::test_::unittests::copies::lib::__hash_table::op_eq(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_bca2_ref(__x: __hash_map_iterator_bca2, __y: __hash_map_iterator_bca2) -> bool {
    op_eq___hash_iterator_17f6_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_6473_ref(__x: __hash_map_iterator_6473, __y: __hash_map_iterator_6473) -> bool {
    op_eq___hash_iterator_677f_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_cdbb_ref(__x: __hash_map_iterator_cdbb, __y: __hash_map_iterator_cdbb) -> bool {
    op_eq___hash_iterator_a5d7_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq(__x: __hash_map_iterator_34b2, __y: __hash_map_iterator_34b2) -> bool {
    op_eq___hash_iterator_fa54_ref(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_8443 {
    pub __i_: __hash_const_iterator_539c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_adad {
    pub __i_: __hash_const_iterator_84fe,
}

impl __hash_map_const_iterator_d820 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __hash_const_iterator_2b57::new() } }
}

impl __hash_map_const_iterator_8443 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: __hash_const_iterator_539c::new() } }

    #[inline]
    pub unsafe fn new___hash_const_iterator_539c(__i: __hash_const_iterator_539c) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_adad {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_84fe) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_d820 {
    #[inline]
    pub unsafe fn new___hash_map_iterator_cdbb(__i: __hash_map_iterator_cdbb) -> Self {
        Self { __i_: __hash_const_iterator_2b57::new___hash_iterator_a5d7_ref(__i.__i_) }
    }
}

impl __hash_map_const_iterator_adad {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_const_string_unique_ptr_Entry { self.__i_.op_deref() }

    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_string_unique_ptr_Entry {
        pointer_traits_f3dc::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_const_iterator_d820 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_const_iterator_2b57::op_inc(&raw mut (*this).__i_);
        this
    }
}

impl __hash_map_const_iterator_adad {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_const_iterator_84fe::op_inc(&raw mut (*this).__i_);
        this
    }
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_adad_ref(
    __x: __hash_map_const_iterator_adad,
    __y: __hash_map_const_iterator_adad,
) -> bool {
    op_eq___hash_const_iterator_84fe_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_8443_ref(
    __x: __hash_map_const_iterator_8443,
    __y: __hash_map_const_iterator_8443,
) -> bool {
    op_eq___hash_const_iterator_539c_ref(__x.__i_, __y.__i_)
}

impl rt::Destroy for unordered_map_i32_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_i32_i32) { unordered_map_i32_i32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_string_unique_ptr_Entry {
    pub __table_: __hash_table_92c2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeyCache {
    pub __table_: __hash_table_b095,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_usize_string {
    pub __table_: __hash_table_4677,
}

impl rt::Destroy for unordered_map_usize_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_usize_string) { unordered_map_usize_string::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_Type_i32 {
    pub __table_: __hash_table_02c7,
}

impl rt::Destroy for unordered_map_Type_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_Type_i32) { unordered_map_Type_i32::dtor(this) }
}

impl unordered_map_string_bool {
    #[inline]
    pub unsafe fn __Cr_new_ce6d5() -> Self { Self { __table_: __hash_table_29a1::__Cr_new_581f3() } }
}

impl unordered_map_string_unique_ptr_Entry {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_92c2::new() } }
}

impl KeyCache {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_b095::new() } }
}

impl unordered_map_usize_string {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_4677::new() } }
}

impl unordered_map_Type_i32 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_02c7::new() } }
}

impl unordered_map_i32_Constant_58c4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_1b2b::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_i32_a718 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_ee0a::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_i32_Node_ptr_6f58 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_fd44::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_isize_Node_ptr_dfcb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_b6ed::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_pair_i32_i8_0fc6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_d300::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_pair_isize_i8_38fc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_ee5b::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_string_unique_ptr_Entry {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_92c2::dtor(&raw mut (*this).__table_); }
}

impl KeyCache {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_b095::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_u32_i32_hash_u32_6d8c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_93fc::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_usize_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_4677::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_usize_vector_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_1382::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_Type_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_02c7::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_i32_i32 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *const Self) -> *mut Self {
        __hash_table_89cd::op_assign(&raw mut (*this).__table_, &raw const (*__u).__table_);
        this
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __hash_table_89cd::size_const(&raw const (*this).__table_) == 0 }
}

impl unordered_map_string_i32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __hash_table_1c7b::size_const(&raw const (*this).__table_) == 0 }
}

impl unordered_map_i32_i32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_89cd::size_const(&raw const (*this).__table_) }
}

impl unordered_map_string_i32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_1c7b::size_const(&raw const (*this).__table_) }
}

impl unordered_map_string_unique_ptr_Entry {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_92c2::size_const(&raw const (*this).__table_) }
}

impl unordered_map_u32_BranchHint {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __hash_table_b057::size_const(&raw const (*this).__table_) }
}

impl unordered_map_i32_i32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_cdbb {
        __hash_map_iterator_cdbb::new___hash_iterator_a5d7(__hash_table_89cd::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_string_i32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_2f15 {
        __hash_map_iterator_2f15::new___hash_iterator_d41a(__hash_table_1c7b::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_string_unique_ptr_Entry {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_bca2 {
        __hash_map_iterator_bca2::new(__hash_table_92c2::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_usize_string {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_6473 {
        __hash_map_iterator_6473::new(__hash_table_4677::begin(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_cdbb {
        __hash_map_iterator_cdbb::new___hash_iterator_a5d7(__hash_table_89cd::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_string_unique_ptr_Entry {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_bca2 {
        __hash_map_iterator_bca2::new(__hash_table_92c2::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_string_usize {
    #[inline]
    pub unsafe fn __Cr_end_bebde(this: *mut Self) -> __hash_map_iterator_8d45 {
        __hash_map_iterator_8d45::__Cr_new___hash_iterator_0631_18643(__hash_table_9907::__Cr_end_dd58d(
            &raw mut (*this).__table_,
        ))
    }
}

impl KeyCache {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_34b2 {
        __hash_map_iterator_34b2::new(__hash_table_b095::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_usize_string {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_6473 {
        __hash_map_iterator_6473::new(__hash_table_4677::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_i32_i32 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __hash_map_const_iterator_d820 {
        __hash_map_const_iterator_d820::new___hash_const_iterator_2b57(__hash_table_89cd::begin_const(
            &raw const (*this).__table_,
        ))
    }
}

impl unordered_map_string_unique_ptr_Entry {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __hash_map_const_iterator_adad {
        __hash_map_const_iterator_adad::new(__hash_table_92c2::begin_const(&raw const (*this).__table_))
    }
}

impl unordered_map_string_i32 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_map_const_iterator_8443 {
        __hash_map_const_iterator_8443::new___hash_const_iterator_539c(__hash_table_1c7b::end_const(
            &raw const (*this).__table_,
        ))
    }
}

impl unordered_map_string_unique_ptr_Entry {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_map_const_iterator_adad {
        __hash_map_const_iterator_adad::new(__hash_table_92c2::end_const(&raw const (*this).__table_))
    }
}

impl unordered_map_i32_i32 {
    #[inline]
    pub unsafe fn __Cr_insert_pair_const_i32_i32_ref_24cac(
        this: *mut Self,
        __x: *const pair_const_i32_i32,
    ) -> pair_efae {
        pair_efae::new_7557(__hash_table_89cd::__emplace_unique_pair_const_i32_i32_ref(&raw mut (*this).__table_, __x))
    }

    #[inline]
    pub unsafe fn __Cr_insert_pair_const_i32_i32_ref_427ca(this: *mut Self, __x: *mut pair_const_i32_i32) -> pair_efae {
        pair_efae::new_7557(__hash_table_89cd::__emplace_unique_pair_const_i32_i32(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_string_i32 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut pair_const_string_i32) -> pair_aed1 {
        pair_aed1::new_a4c8(__hash_table_1c7b::__emplace_unique_pair_const_string_i32(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_usize_string {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut pair_const_usize_string) -> pair_2ce3 {
        pair_2ce3::new_0f19(__hash_table_4677::__emplace_unique_pair_const_usize_string(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_i32_i32 {
    #[inline]
    pub unsafe fn insert_pair_i32_i32_ref_0(this: *mut Self, __x: *const pair_i32_i32) -> pair_efae {
        pair_efae::new_7557(__hash_table_89cd::__emplace_unique_pair_i32_i32_ref(&raw mut (*this).__table_, __x))
    }

    #[inline]
    pub unsafe fn insert_pair_i32_i32_0(this: *mut Self, __x: *mut pair_i32_i32) -> pair_efae {
        pair_efae::new_7557(__hash_table_89cd::__emplace_unique_pair_i32_i32(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_string_bool {
    #[inline]
    pub unsafe fn insert_pair_i8_ptr_bool_0(this: *mut Self, __x: *mut pair_i8_ptr_bool) -> pair_310d {
        pair_310d::new_d615(__hash_table_29a1::__emplace_unique_pair_i8_ptr_bool(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_string_unique_ptr_Entry {
    #[inline]
    pub unsafe fn emplace_i8_ptr_ref_mutrtcvoid(
        this: *mut Self,
        __args: *mut *const i8,
        __args_2: *mut *mut rt::c_void,
    ) -> pair_a550 {
        pair_a550::new_a93c(__hash_table_92c2::__emplace_unique_i8_ptr_ref_mutrtcvoid(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_string_usize {
    #[inline]
    pub unsafe fn emplace_string_usize(this: *mut Self, __args: *mut string, __args_2: *mut usize) -> pair_e3db {
        pair_e3db::new_a970(__hash_table_9907::__emplace_unique_string_usize(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_string_i32 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __hash_map_iterator_2f15) -> __hash_map_iterator_2f15 {
        __hash_map_iterator_2f15::new___hash_iterator_d41a(__hash_table_1c7b::erase(
            &raw mut (*this).__table_,
            __hash_const_iterator_539c::new___hash_iterator_d41a_ref(__p.__i_),
        ))
    }
}

impl unordered_map_i32_i32 {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const i32) -> __hash_map_iterator_cdbb {
        __hash_map_iterator_cdbb::new___hash_iterator_a5d7(__hash_table_89cd::find_i32(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_string_usize {
    #[inline]
    pub unsafe fn __Cr_find_string_ref_798db(this: *mut Self, __k: *const string) -> __hash_map_iterator_8d45 {
        __hash_map_iterator_8d45::__Cr_new___hash_iterator_0631_18643(
            __hash_table_9907::__Cr_find_string_string_ref_1792_d00d6(&raw mut (*this).__table_, __k),
        )
    }
}

impl KeyCache {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __hash_map_iterator_34b2 {
        __hash_map_iterator_34b2::new(__hash_table_b095::find_string(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_usize_string {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const usize) -> __hash_map_iterator_6473 {
        __hash_map_iterator_6473::new(__hash_table_4677::find_usize(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_string_i32 {
    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const string) -> __hash_map_const_iterator_8443 {
        __hash_map_const_iterator_8443::new___hash_const_iterator_539c(__hash_table_1c7b::find_string_const(
            &raw const (*this).__table_,
            __k,
        ))
    }
}

impl unordered_map_string_unique_ptr_Entry {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const string) -> __hash_map_const_iterator_adad {
        __hash_map_const_iterator_adad::new(__hash_table_92c2::find_string(&raw const (*this).__table_, __k))
    }
}

impl KeyCache {
    pub unsafe fn op_index(this: *mut Self, __k: *const string) -> *mut CachedKey {
        &raw mut (*__hash_table_b095::__emplace_unique_ee6b(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_string_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_i32_String16 {
    pub unsafe fn __Cr_op_index_i32_ref_35a7e(this: *mut Self, __k: *mut i32) -> *mut String16 {
        &raw mut (*__hash_table_efee::__emplace_unique_c759(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_i32(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl BranchHintInfo {
    pub unsafe fn op_index(this: *mut Self, __k: *mut u32) -> *mut BranchHintMap {
        &raw mut (*__hash_table_44bf::__emplace_unique_b656(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_u32(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_Type_i32 {
    pub unsafe fn op_index(this: *mut Self, __k: *mut Script_Type) -> *mut i32 {
        &raw mut (*__hash_table_02c7::__emplace_unique_1f7a(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_Type(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}
