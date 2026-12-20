//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::lib::__hash_table::{
    __hash_const_iterator___hash_node_string_void_ptr_ptr, __hash_const_iterator___hash_node_usize_void_ptr_ptr,
    __hash_iterator_0c20, __hash_iterator_3a45, __hash_iterator___hash_node_string_void_ptr_ptr,
    __hash_iterator___hash_node_usize_void_ptr_ptr,
};
use crate::lib::__memory::unique_ptr::unique_ptr_SyncPointState;
use crate::lib::__tree::{
    __tree_const_iterator_Region_ptr_f53d, __tree_const_iterator_string_3d7e,
    __tree_end_node___tree_node_base_void_ptr_ptr, __tree_iterator_846b, __tree_iterator_98de,
    __tree_iterator_Region_ptr_6d94, __tree_iterator_f3e2, __tree_iterator_string_d3f1, __tree_node_base_void_ptr,
};
use crate::lib::__utility::integer_sequence::{__integer_sequence_usize, __integer_sequence_usize_0};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::map::__map_iterator_5ad6;
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_string_ref_7c4f5, get_0_string_ref, tuple};
use crate::lib::unordered_map::__hash_map_iterator_6810;
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::NonIterableBitMask_u32_16;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::FindInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_FindInfo_687e {
    pub first: FindInfo,
    pub second: NonIterableBitMask_u32_16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_i8_ptr_const_i8_ptr {
    pub first: *const i8,
    pub second: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_0ef7 {
    pub first: *const pair_string_string,
    pub second: *const pair_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_ptr_be35 {
    pub first: *const string,
    pub second: *const string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_string {
    pub first: string,
    pub second: string,
}

impl rt::Destroy for pair_const_string_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_string) { pair_const_string_string::dtor(this) }
}

impl pair_const_string_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_4bbf {
    pub first: string,
    pub second: unique_ptr_SyncPointState,
}

impl pair_const_string_4bbf {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_SyncPointState::dtor(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_usize {
    pub first: string,
    pub second: usize,
}

impl pair_const_string_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_usize_usize {
    pub first: usize,
    pub second: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_i32_ptr_const_i32_ptr {
    pub first: *const i32,
    pub second: *const i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_i32_i32 {
    pub first: i32,
    pub second: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_9f05 {
    pub first: __hash_const_iterator___hash_node_string_void_ptr_ptr,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_69c6 {
    pub first: __hash_const_iterator___hash_node_usize_void_ptr_ptr,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_8bd9 {
    pub first: __hash_const_iterator___hash_node_usize_void_ptr_ptr,
    pub second: __hash_const_iterator___hash_node_usize_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_9d8a {
    pub first: __hash_iterator_0c20,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_e9ac {
    pub first: __hash_iterator_3a45,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_737e {
    pub first: __hash_iterator___hash_node_string_void_ptr_ptr,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_0f5f {
    pub first: __hash_iterator___hash_node_usize_void_ptr_ptr,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c7ea {
    pub first: __hash_map_iterator_6810,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_36a0 {
    pub first: __map_iterator_5ad6,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_3654 {
    pub first: __tree_const_iterator_string_3d7e,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c790 {
    pub first: __tree_const_iterator_Region_ptr_f53d,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_552f {
    pub first: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub second: *mut *mut __tree_node_base_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_4f21 {
    pub first: __tree_iterator_98de,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_5072 {
    pub first: __tree_iterator_f3e2,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_e210 {
    pub first: __tree_iterator_846b,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_44d5 {
    pub first: __tree_iterator_string_d3f1,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_1966 {
    pub first: __tree_iterator_Region_ptr_6d94,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_string_ptr_ptr_string_ptr_ptr {
    pub first: *mut *mut string,
    pub second: *mut *mut string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_string_ptr_bool {
    pub first: *mut string,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_string_ptr_string_ptr {
    pub first: *mut string,
    pub second: *mut string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_string_string {
    pub first: string,
    pub second: string,
}

impl rt::Destroy for pair_string_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_string_string) { pair_string_string::dtor(this) }
}

impl pair_string_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        string::dtor(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_usize_usize {
    pub first: usize,
    pub second: usize,
}

impl pair_FindInfo_687e {
    #[inline]
    pub unsafe fn new_e1ba(__t1: FindInfo, __t2: NonIterableBitMask_u32_16) -> Self {
        Self { first: __t1, second: __t2 }
    }
}

impl pair_const_i8_ptr_const_i8_ptr {
    #[inline]
    pub unsafe fn __Cr_new_i8_ptr_ref_i8_ptr_ref_0_i8_ptr_ref_i8_ptr_ref_155_6355c(
        __u1: *const i8,
        __u2: *const i8,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_const_i8_ptr_const_i8_ptr_0_i8_ptr_ref_i8_ptr_ref_155_f80de(
        __u1: *const i8,
        __u2: *const i8,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_const_i8_ptr_const_i8_ptr_0_i8_ptr_ref_i8_ptr_ref_155_85b68(
        __u1: *const i8,
        __u2: *const i8,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_const_usize_usize {
    #[inline]
    pub unsafe fn new_usize_ref_usize_ref_0(__u1: usize, __u2: usize) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_const_i32_ptr_const_i32_ptr {
    #[inline]
    pub unsafe fn new_i32_ptr_ref_i32_ptr_ref_0(__u1: *const i32, __u2: *const i32) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_8bd9 {
    #[inline]
    pub unsafe fn new_8b0d(
        __u1: __hash_const_iterator___hash_node_usize_void_ptr_ptr,
        __u2: __hash_const_iterator___hash_node_usize_void_ptr_ptr,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_e9ac {
    #[inline]
    pub unsafe fn new_bb0c(__u1: __hash_iterator_3a45, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_0f5f {
    #[inline]
    pub unsafe fn new_bdae(__u1: __hash_iterator___hash_node_usize_void_ptr_ptr, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_552f {
    #[inline]
    pub unsafe fn new_3fdd(
        __u1: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __u2: *mut *mut __tree_node_base_void_ptr,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_4c1f(
        __u1: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __u2: *mut *mut __tree_node_base_void_ptr,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_5072 {
    #[inline]
    pub unsafe fn new_8a08(__u1: __tree_iterator_f3e2, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_1966 {
    #[inline]
    pub unsafe fn new_055a(__u1: __tree_iterator_Region_ptr_6d94, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_usize_usize {
    #[inline]
    pub unsafe fn __Cr_new_usize_usize_0_usize_ref_usize_ref_155_d5d79(__u1: usize, __u2: usize) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_usize_usize_0_usize_ref_usize_ref_155_3a6e2(__u1: usize, __u2: usize) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_69c6 {
    #[inline]
    pub unsafe fn new_62f1(__p: pair_0f5f) -> Self {
        Self { first: __hash_const_iterator___hash_node_usize_void_ptr_ptr::new(__p.first), second: __p.second }
    }
}

impl pair_c7ea {
    #[inline]
    pub unsafe fn new_5702(__p: pair_e9ac) -> Self {
        Self { first: __hash_map_iterator_6810::__Cr_new___hash_iterator_3a45_30532(__p.first), second: __p.second }
    }
}

impl pair_c790 {
    #[inline]
    pub unsafe fn new_3ff9(__p: pair_1966) -> Self {
        Self { first: __tree_const_iterator_Region_ptr_f53d::new(__p.first), second: __p.second }
    }
}

impl pair_const_string_4bbf {
    #[inline]
    pub unsafe fn ctor_string_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_7c4f5,
        __second_args: tuple,
    ) {
        Self::ctor_string_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_usize_usize {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __p: *mut Self) -> *mut Self {
        (*this).first = (*__p).first;
        (*this).second = (*__p).second;
        this
    }
}

impl pair_const_string_4bbf {
    #[inline]
    pub unsafe fn ctor_string_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_7c4f5,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, get_0_string_ref(__first_args));
        (*this).second = unique_ptr_SyncPointState::new_default_delete_SyncPointState_0();
    }
}

#[inline]
pub unsafe fn make_pair_i8_ptr_ref_i8_ptr_ref(__t1: *const i8, __t2: *const i8) -> pair_const_i8_ptr_const_i8_ptr {
    pair_const_i8_ptr_const_i8_ptr::__Cr_new_i8_ptr_ref_i8_ptr_ref_0_i8_ptr_ref_i8_ptr_ref_155_6355c(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_i32_ptr_ref_i32_ptr_ref(
    __t1: *const i32,
    __t2: *const i32,
) -> pair_const_i32_ptr_const_i32_ptr {
    pair_const_i32_ptr_const_i32_ptr::new_i32_ptr_ref_i32_ptr_ref_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_usize_usize(__t1: usize, __t2: usize) -> pair_usize_usize {
    pair_usize_usize::__Cr_new_usize_usize_0_usize_ref_usize_ref_155_3a6e2(__t1, __t2)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __get_pair_0 {
    pub _empty: u8,
}

impl __get_pair_0 {
    #[inline]
    pub unsafe fn get_a9bf(__p: *mut pair_552f) -> *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        &raw mut (*__p).first
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __get_pair_1 {
    pub _empty: u8,
}

impl __get_pair_1 {
    #[inline]
    pub unsafe fn get_b06a(__p: *mut pair_552f) -> *mut *mut __tree_node_base_void_ptr { (*__p).second }
}

#[inline]
pub unsafe fn get_0_8344(__p: *mut pair_552f) -> *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    __get_pair_0::get_a9bf(__p)
}

#[inline]
pub unsafe fn get_1_a892(__p: *mut pair_552f) -> *mut *mut __tree_node_base_void_ptr { __get_pair_1::get_b06a(__p) }
