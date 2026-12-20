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
use crate::lib::__hash_table::{
    __hash_const_iterator_d6d5, __hash_iterator_3a45, __hash_table_67aa, __hash_table_9907, __hash_table_c4d3,
};
use crate::lib::__memory::pointer_traits::{
    pointer_traits_1a38, pointer_traits_pair_const_string_usize_ptr, pointer_traits_pair_const_usize_usize_ptr,
};
use crate::lib::__utility::pair::{
    pair_c7ea, pair_const_string_string, pair_const_string_usize, pair_const_usize_usize, pair_usize_usize,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::string::{__string_hash_i8_allocator_i8, hash_string, string};
use crate::lib::unordered_map::{
    __hash_map_const_iterator_1177, __hash_map_iterator_6810, __unordered_map_equal_string_4cc3,
    __unordered_map_equal_string_e87e, __unordered_map_equal_usize_b1d6, __unordered_map_hasher_string_3c4e,
    __unordered_map_hasher_string_aebe, __unordered_map_hasher_usize_4400, unordered_map_string_string,
    unordered_map_string_usize, unordered_map_usize_usize,
};
use crate::src::torque::ast::{Expression, Identifier};
use crate::src::torque::copies::lib::__functional::hash::{
    hash_Callable_ptr, hash_const_ClassType_ptr, hash_const_Declarable_ptr, hash_const_Expression_ptr,
    hash_const_Field_ptr, hash_const_Value_ptr,
};
use crate::src::torque::copies::lib::__functional::operations::{
    equal_to_Callable_ptr, equal_to_const_ClassType_ptr, equal_to_const_Declarable_ptr, equal_to_const_Expression_ptr,
    equal_to_const_Field_ptr, equal_to_const_Value_ptr, equal_to_vector_const_Type_ptr,
};
use crate::src::torque::copies::lib::__hash_table::{
    __hash_const_iterator_1842, __hash_const_iterator_2558, __hash_const_iterator_2c4c, __hash_const_iterator_5cea,
    __hash_const_iterator_78ab, __hash_const_iterator_8e26, __hash_const_iterator_b2c8, __hash_const_iterator_e0e9,
    __hash_iterator_0631, __hash_iterator_6f78, __hash_iterator_7c45, __hash_iterator_8302, __hash_iterator_95b4,
    __hash_iterator_e2d2, __hash_table_05a1, __hash_table_179b, __hash_table_251f, __hash_table_29a1,
    __hash_table_46de, __hash_table_4eec, __hash_table_5868, __hash_table_5d2b, __hash_table_95e2, __hash_table_9e14,
    __hash_table_adc8, __hash_table_caa5, __hash_table_d359, op_eq___hash_const_iterator_5cea_ref,
    op_eq___hash_const_iterator_78ab_ref, op_eq___hash_const_iterator_8e26_ref, op_eq___hash_const_iterator_e0e9_ref,
    op_eq___hash_iterator_3a45_ref, op_eq___hash_iterator_6f78_ref, op_eq___hash_iterator_7c45_ref,
    op_eq___hash_iterator_8302_ref, op_eq___hash_iterator_95b4_ref, op_eq___hash_iterator_e2d2_ref,
};
use crate::src::torque::copies::lib::__memory::pointer_traits::{
    pointer_traits_1109, pointer_traits_47b4, pointer_traits_4d51, pointer_traits_59fd, pointer_traits_a4c3,
    pointer_traits_pair_const_Field_ptr_usize_ptr, pointer_traits_pair_const_Value_ptr_usize_ptr,
    pointer_traits_pair_const_string_bool_ptr,
};
use crate::src::torque::copies::lib::__optional::optional::{
    optional_Binding_LocalLabel_ptr, optional_Binding_LocalValue_ptr,
};
use crate::src::torque::copies::lib::__utility::pair::{
    __Cr_pair_const_Declarable_ptr_usize_3b261, __Cr_pair_const_Declarable_ptr_usize_df493,
    __Cr_pair_const_Field_ptr_usize_5a304, __Cr_pair_const_Field_ptr_usize_6cb85,
    __Cr_pair_const_Value_ptr_usize_4884e, __Cr_pair_const_Value_ptr_usize_c6b82, pair_0c4a, pair_53d5, pair_774d,
    pair_Callable_ptr_usize, pair_a1ab, pair_b889, pair_const_Callable_ptr_usize, pair_const_string_0af9,
    pair_const_string_5287, pair_const_string_b4f6, pair_const_string_bool, pair_e235, pair_f69b, pair_ff8d,
};
use crate::src::torque::copies::lib::__vector::vector::{vector_Declarable_ptr, vector_const_Type_ptr};
use crate::src::torque::copies::lib::initializer_list::initializer_list_pair_const_string_string;
use crate::src::torque::copies::lib::tuple::{
    forward_as_tuple, forward_as_tuple_ClassType_ptr_ref, forward_as_tuple_Expression_ptr_ref,
    forward_as_tuple_const_Expression_ptr, forward_as_tuple_string, forward_as_tuple_string_ref,
    forward_as_tuple_vector_const_Type_ptr_ref,
};
use crate::src::torque::copies::src::base::hashing::hash_vector_const_Type_ptr;
use crate::src::torque::declarable::{Callable, Declarable, Value};
use crate::src::torque::instance_type_generator::InstanceTypeTree;
use crate::src::torque::types::{ClassType, Field, Type};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_12fa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_de6b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_70f9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_const_Field_ptr_1ba6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_const_Field_ptr_3a25 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_const_Value_ptr_2b17 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_string_1461 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_string_1a24 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_string_f69d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_string_9f9b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_f8db {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_3f56 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_Callable_ptr_2295 {
    pub _empty: u8,
}

impl __unordered_map_hasher_12fa {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_de6b {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_70f9 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_const_Field_ptr_1ba6 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_const_Field_ptr_3a25 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_const_Value_ptr_2b17 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_string_1461 {
    #[inline]
    pub unsafe fn __Cr_new_cbc9a() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_string_1a24 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_string_f69d {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_string_aebe {
    #[inline]
    pub unsafe fn __Cr_new_05513() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_string_9f9b {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_f8db {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_3f56 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_usize_4400 {
    #[inline]
    pub unsafe fn __Cr_new_8b63b() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_Callable_ptr_2295 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_string_3c4e {
    #[inline]
    pub unsafe fn new_hash_string_ref(__h: hash_string) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_hasher_12fa {
    #[inline]
    pub unsafe fn call(mut self, __x: *const ClassType) -> usize {
        (*(&raw mut self as *const hash_const_ClassType_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_de6b {
    #[inline]
    pub unsafe fn call(mut self, __x: *const Declarable) -> usize {
        (*(&raw mut self as *const hash_const_Declarable_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_70f9 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const Expression) -> usize {
        (*(&raw mut self as *const hash_const_Expression_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_const_Field_ptr_3a25 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const Field) -> usize {
        (*(&raw mut self as *const hash_const_Field_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_const_Value_ptr_2b17 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const Value) -> usize {
        (*(&raw mut self as *const hash_const_Value_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_string_1461 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const string) -> usize {
        (*(&raw mut self as *const __string_hash_i8_allocator_i8)).call(__x)
    }
}

impl __unordered_map_hasher_string_1a24 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const string) -> usize {
        (*(&raw mut self as *const __string_hash_i8_allocator_i8)).call(__x)
    }
}

impl __unordered_map_hasher_string_f69d {
    #[inline]
    pub unsafe fn call(mut self, __x: *const string) -> usize {
        (*(&raw mut self as *const __string_hash_i8_allocator_i8)).call(__x)
    }
}

impl __unordered_map_hasher_string_aebe {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_const_aba0f(mut self, __x: *const string) -> usize {
        (*(&raw mut self as *const __string_hash_i8_allocator_i8)).call(__x)
    }
}

impl __unordered_map_hasher_string_9f9b {
    #[inline]
    pub unsafe fn call(mut self, __x: *const string) -> usize {
        (*(&raw mut self as *const __string_hash_i8_allocator_i8)).call(__x)
    }
}

impl __unordered_map_hasher_string_3c4e {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_const_a60fd(mut self, __x: *const string) -> usize {
        (*(&raw mut self as *const __string_hash_i8_allocator_i8)).call(__x)
    }
}

impl __unordered_map_hasher_f8db {
    #[inline]
    pub unsafe fn call(mut self, __x: *const vector_const_Type_ptr) -> usize {
        (*(&raw mut self as *const hash_vector_const_Type_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_3f56 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const vector_const_Type_ptr) -> usize {
        (*(&raw mut self as *const hash_vector_const_Type_ptr)).call(__x)
    }
}

impl __unordered_map_hasher_usize_4400 {
    #[inline]
    pub unsafe fn __Cr_call_usize_ref_const_f9895(mut self, __x: usize) -> usize {
        (*(&raw mut self as *const __hash_impl_usize)).__Cr_call_usize_const_17b44(__x)
    }
}

impl __unordered_map_hasher_Callable_ptr_2295 {
    #[inline]
    pub unsafe fn call(mut self, __x: *mut Callable) -> usize {
        (*(&raw mut self as *const hash_Callable_ptr)).call(__x)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_5ded {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_bdea {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_ea7d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_const_Field_ptr_e234 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_const_Field_ptr_d8f8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_const_Value_ptr_fff4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_string_7c9c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_string_0676 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_string_b90f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_string_7e8d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_3836 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_b715 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_Callable_ptr_b6aa {
    pub _empty: u8,
}

impl __unordered_map_equal_5ded {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_bdea {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_ea7d {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_const_Field_ptr_e234 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_const_Field_ptr_d8f8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_const_Value_ptr_fff4 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_string_7c9c {
    #[inline]
    pub unsafe fn __Cr_new_c45ab() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_string_0676 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_string_b90f {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_string_4cc3 {
    #[inline]
    pub unsafe fn __Cr_new_2fa92() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_string_7e8d {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_3836 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_b715 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_usize_b1d6 {
    #[inline]
    pub unsafe fn __Cr_new_34a48() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_Callable_ptr_b6aa {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_string_e87e {
    #[inline]
    pub unsafe fn new_equal_to_string_ref(__p: equal_to_string) -> Self { Self { _empty: 0 } }
}

impl __unordered_map_equal_5ded {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_0c4a, __y: *const ClassType) -> bool {
        (*(&raw mut self as *const equal_to_const_ClassType_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_bdea {
    #[inline]
    pub unsafe fn call(mut self, __x: __Cr_pair_const_Declarable_ptr_usize_3b261, __y: *const Declarable) -> bool {
        (*(&raw mut self as *const equal_to_const_Declarable_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_ea7d {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_a1ab, __y: *const Expression) -> bool {
        (*(&raw mut self as *const equal_to_const_Expression_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_const_Field_ptr_d8f8 {
    #[inline]
    pub unsafe fn call(mut self, __x: __Cr_pair_const_Field_ptr_usize_6cb85, __y: *const Field) -> bool {
        (*(&raw mut self as *const equal_to_const_Field_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_const_Value_ptr_fff4 {
    #[inline]
    pub unsafe fn call(mut self, __x: __Cr_pair_const_Value_ptr_usize_c6b82, __y: *const Value) -> bool {
        (*(&raw mut self as *const equal_to_const_Value_ptr)).call(__x.first, __y)
    }
}

impl __unordered_map_equal_string_7c9c {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_string_bool, __y: *const string) -> bool {
        (*(&raw mut self as *const equal_to_string))
            .__Cr_call_string_ref_string_ref_const_42fcf(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_string_0676 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_string_5287, __y: *const string) -> bool {
        (*(&raw mut self as *const equal_to_string))
            .__Cr_call_string_ref_string_ref_const_42fcf(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_string_b90f {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_string_0af9, __y: *const string) -> bool {
        (*(&raw mut self as *const equal_to_string))
            .__Cr_call_string_ref_string_ref_const_42fcf(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_string_4cc3 {
    #[inline]
    pub unsafe fn __Cr_call_pair_const_string_string_ref_string_ref_const_efb36(
        mut self,
        __x: *const pair_const_string_string,
        __y: *const string,
    ) -> bool {
        (*(&raw mut self as *const equal_to_string))
            .__Cr_call_string_ref_string_ref_const_42fcf(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_string_7e8d {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_string_b4f6, __y: *const string) -> bool {
        (*(&raw mut self as *const equal_to_string))
            .__Cr_call_string_ref_string_ref_const_42fcf(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_string_e87e {
    #[inline]
    pub unsafe fn __Cr_call_pair_const_string_usize_ref_string_ref_const_696c0(
        mut self,
        __x: *const pair_const_string_usize,
        __y: *const string,
    ) -> bool {
        (*(&raw mut self as *const equal_to_string))
            .__Cr_call_string_ref_string_ref_const_42fcf(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_3836 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_b889, __y: *const vector_const_Type_ptr) -> bool {
        (*(&raw mut self as *const equal_to_vector_const_Type_ptr)).call(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_b715 {
    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_f69b, __y: *const vector_const_Type_ptr) -> bool {
        (*(&raw mut self as *const equal_to_vector_const_Type_ptr)).call(&raw const (*__x).first, __y)
    }
}

impl __unordered_map_equal_usize_b1d6 {
    #[inline]
    pub unsafe fn __Cr_call_pair_const_usize_usize_ref_usize_ref_const_cf95f(
        mut self,
        __x: pair_const_usize_usize,
        __y: usize,
    ) -> bool {
        (*(&raw mut self as *const equal_to_usize)).__Cr_call_usize_ref_usize_ref_const_75cf3(__x.first, __y)
    }
}

impl __unordered_map_equal_Callable_ptr_b6aa {
    #[inline]
    pub unsafe fn call(mut self, __x: pair_const_Callable_ptr_usize, __y: *mut Callable) -> bool {
        (*(&raw mut self as *const equal_to_Callable_ptr)).call(__x.first, __y)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_6826 {
    pub __i_: __hash_iterator_7c45,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_7da3 {
    pub __i_: __hash_iterator_e2d2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_ec17 {
    pub __i_: __hash_iterator_6f78,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_d263 {
    pub __i_: __hash_iterator_8302,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_8d45 {
    pub __i_: __hash_iterator_0631,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_4d12 {
    pub __i_: __hash_iterator_95b4,
}

impl __hash_map_iterator_6826 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_7c45) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_7da3 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_e2d2) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_ec17 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_6f78) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_d263 {
    #[inline]
    pub unsafe fn __Cr_new___hash_iterator_8302_18004(__i: __hash_iterator_8302) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_8d45 {
    #[inline]
    pub unsafe fn __Cr_new___hash_iterator_0631_5b97f(__i: __hash_iterator_0631) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_6810 {
    #[inline]
    pub unsafe fn __Cr_new___hash_iterator_3a45_2e67c(__i: __hash_iterator_3a45) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_4d12 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_95b4) -> Self { Self { __i_: __i } }
}

impl __hash_map_iterator_6826 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut __Cr_pair_const_Declarable_ptr_usize_3b261 {
        pointer_traits_1109::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_7da3 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut __Cr_pair_const_Field_ptr_usize_6cb85 {
        pointer_traits_pair_const_Field_ptr_usize_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_ec17 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut __Cr_pair_const_Value_ptr_usize_c6b82 {
        pointer_traits_pair_const_Value_ptr_usize_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_d263 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_string_bool {
        pointer_traits_pair_const_string_bool_ptr::pointer_to(self.__i_.op_deref())
    }
}

impl __hash_map_iterator_8d45 {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_7619c(self) -> *mut pair_const_string_usize {
        pointer_traits_pair_const_string_usize_ptr::__Cr_pointer_to_pair_const_string_usize_ref_c6216(
            self.__i_.__Cr_op_deref_const_c7424(),
        )
    }
}

impl __hash_map_iterator_6810 {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_1a086(self) -> *mut pair_const_usize_usize {
        pointer_traits_pair_const_usize_usize_ptr::__Cr_pointer_to_pair_const_usize_usize_ref_9bceb(
            self.__i_.__Cr_op_deref_const_d1482(),
        )
    }
}

impl __hash_map_iterator_4d12 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_Callable_ptr_usize {
        pointer_traits_59fd::pointer_to(self.__i_.op_deref())
    }
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_6826_ref(__x: __hash_map_iterator_6826, __y: __hash_map_iterator_6826) -> bool {
    op_eq___hash_iterator_7c45_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_ec17_ref(__x: __hash_map_iterator_ec17, __y: __hash_map_iterator_ec17) -> bool {
    op_eq___hash_iterator_6f78_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_7da3_ref(__x: __hash_map_iterator_7da3, __y: __hash_map_iterator_7da3) -> bool {
    op_eq___hash_iterator_e2d2_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_6810_ref(__x: __hash_map_iterator_6810, __y: __hash_map_iterator_6810) -> bool {
    op_eq___hash_iterator_3a45_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_d263_ref(__x: __hash_map_iterator_d263, __y: __hash_map_iterator_d263) -> bool {
    op_eq___hash_iterator_8302_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq(__x: __hash_map_iterator_4d12, __y: __hash_map_iterator_4d12) -> bool {
    op_eq___hash_iterator_95b4_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_iterator_8d45_ref(__x: __hash_map_iterator_8d45, __y: __hash_map_iterator_8d45) -> bool {
    crate::src::torque::copies::lib::__hash_table::op_eq(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_eb97 {
    pub __i_: __hash_const_iterator_1842,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_9ba8 {
    pub __i_: __hash_const_iterator_78ab,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_438d {
    pub __i_: __hash_const_iterator_2558,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_170e {
    pub __i_: __hash_const_iterator_b2c8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_a900 {
    pub __i_: __hash_const_iterator_5cea,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_f381 {
    pub __i_: __hash_const_iterator_e0e9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_d2b3 {
    pub __i_: __hash_const_iterator_8e26,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_5b8c {
    pub __i_: __hash_const_iterator_2c4c,
}

impl __hash_map_const_iterator_9ba8 {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_78ab) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_a900 {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_5cea) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_f381 {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_e0e9) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_d2b3 {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_8e26) -> Self { Self { __i_: __i } }
}

impl __hash_map_const_iterator_eb97 {
    #[inline]
    pub unsafe fn new(__i: __hash_map_iterator_6826) -> Self {
        Self { __i_: __hash_const_iterator_1842::new(__i.__i_) }
    }
}

impl __hash_map_const_iterator_438d {
    #[inline]
    pub unsafe fn new(__i: __hash_map_iterator_7da3) -> Self {
        Self { __i_: __hash_const_iterator_2558::new(__i.__i_) }
    }
}

impl __hash_map_const_iterator_170e {
    #[inline]
    pub unsafe fn new(__i: __hash_map_iterator_ec17) -> Self {
        Self { __i_: __hash_const_iterator_b2c8::new(__i.__i_) }
    }
}

impl __hash_map_const_iterator_1177 {
    #[inline]
    pub unsafe fn new(__i: __hash_map_iterator_6810) -> Self {
        Self { __i_: __hash_const_iterator_d6d5::__Cr_new___hash_iterator_3a45_ref_c4e20(__i.__i_) }
    }
}

impl __hash_map_const_iterator_5b8c {
    #[inline]
    pub unsafe fn new(__i: __hash_map_iterator_4d12) -> Self {
        Self { __i_: __hash_const_iterator_2c4c::new(__i.__i_) }
    }
}

impl __hash_map_const_iterator_9ba8 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_a1ab { pointer_traits_4d51::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_const_iterator_a900 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_string_string {
        pointer_traits_1a38::__Cr_pointer_to_pair_const_string_string_ref_524c0(self.__i_.op_deref())
    }
}

impl __hash_map_const_iterator_f381 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_b889 { pointer_traits_a4c3::pointer_to(self.__i_.op_deref()) }
}

impl __hash_map_const_iterator_d2b3 {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_f69b { pointer_traits_47b4::pointer_to(self.__i_.op_deref()) }
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_f381_ref(
    __x: __hash_map_const_iterator_f381,
    __y: __hash_map_const_iterator_f381,
) -> bool {
    op_eq___hash_const_iterator_e0e9_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_9ba8_ref(
    __x: __hash_map_const_iterator_9ba8,
    __y: __hash_map_const_iterator_9ba8,
) -> bool {
    op_eq___hash_const_iterator_78ab_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_a900_ref(
    __x: __hash_map_const_iterator_a900,
    __y: __hash_map_const_iterator_a900,
) -> bool {
    op_eq___hash_const_iterator_5cea_ref(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_d2b3_ref(
    __x: __hash_map_const_iterator_d2b3,
    __y: __hash_map_const_iterator_d2b3,
) -> bool {
    op_eq___hash_const_iterator_8e26_ref(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_1b46 {
    pub __table_: __hash_table_adc8,
}

impl rt::Destroy for unordered_map_1b46 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_1b46) { unordered_map_1b46::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_const_Declarable_ptr_usize {
    pub __table_: __hash_table_d359,
}

impl rt::Destroy for unordered_map_const_Declarable_ptr_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_const_Declarable_ptr_usize) {
        unordered_map_const_Declarable_ptr_usize::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_9a6c {
    pub __table_: __hash_table_9e14,
}

impl rt::Destroy for unordered_map_9a6c {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_9a6c) { unordered_map_9a6c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_const_Field_ptr_5242 {
    pub __table_: __hash_table_95e2,
}

impl rt::Destroy for unordered_map_const_Field_ptr_5242 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_const_Field_ptr_5242) { unordered_map_const_Field_ptr_5242::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_const_Field_ptr_usize {
    pub __table_: __hash_table_caa5,
}

impl rt::Destroy for unordered_map_const_Field_ptr_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_const_Field_ptr_usize) {
        unordered_map_const_Field_ptr_usize::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_const_Value_ptr_usize {
    pub __table_: __hash_table_179b,
}

impl rt::Destroy for unordered_map_const_Value_ptr_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_const_Value_ptr_usize) {
        unordered_map_const_Value_ptr_usize::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_string_bool {
    pub __table_: __hash_table_29a1,
}

impl rt::Destroy for unordered_map_string_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_string_bool) { unordered_map_string_bool::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_string_e2d2 {
    pub __table_: __hash_table_5d2b,
}

impl rt::Destroy for unordered_map_string_e2d2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_string_e2d2) { unordered_map_string_e2d2::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_string_06d4 {
    pub __table_: __hash_table_05a1,
}

impl rt::Destroy for unordered_map_string_06d4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_string_06d4) { unordered_map_string_06d4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_string_vector_Declarable_ptr {
    pub __table_: __hash_table_46de,
}

impl rt::Destroy for unordered_map_string_vector_Declarable_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_string_vector_Declarable_ptr) {
        unordered_map_string_vector_Declarable_ptr::dtor(this)
    }
}

impl rt::Destroy for unordered_map_string_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_string_usize) { unordered_map_string_usize::__Cr_dtor_8f1c1(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_3528 {
    pub __table_: __hash_table_5868,
}

impl rt::Destroy for unordered_map_3528 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_3528) { unordered_map_3528::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_2366 {
    pub __table_: __hash_table_251f,
}

impl rt::Destroy for unordered_map_2366 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_2366) { unordered_map_2366::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_Callable_ptr_usize {
    pub __table_: __hash_table_4eec,
}

impl rt::Destroy for unordered_map_Callable_ptr_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_Callable_ptr_usize) { unordered_map_Callable_ptr_usize::dtor(this) }
}

impl unordered_map_1b46 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_adc8::new() } }
}

impl unordered_map_const_Declarable_ptr_usize {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_d359::new() } }
}

impl unordered_map_9a6c {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_9e14::new() } }
}

impl unordered_map_const_Field_ptr_5242 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_95e2::new() } }
}

impl unordered_map_const_Field_ptr_usize {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_caa5::new() } }
}

impl unordered_map_const_Value_ptr_usize {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_179b::new() } }
}

impl unordered_map_string_bool {
    #[inline]
    pub unsafe fn __Cr_new_82995() -> Self { Self { __table_: __hash_table_29a1::__Cr_new_cbf1b() } }
}

impl unordered_map_string_e2d2 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_5d2b::new() } }
}

impl unordered_map_string_06d4 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_05a1::new() } }
}

impl unordered_map_string_vector_Declarable_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_46de::new() } }
}

impl unordered_map_3528 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_5868::new() } }
}

impl unordered_map_2366 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_251f::new() } }
}

impl unordered_map_usize_usize {
    #[inline]
    pub unsafe fn __Cr_new_a1439() -> Self { Self { __table_: __hash_table_c4d3::__Cr_new_e40bc() } }
}

impl unordered_map_Callable_ptr_usize {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_4eec::new() } }
}

impl unordered_map_1b46 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_adc8::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_const_Declarable_ptr_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_d359::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_9a6c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_9e14::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_const_Field_ptr_5242 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_95e2::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_const_Field_ptr_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_caa5::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_const_Value_ptr_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_179b::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_string_bool {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_29a1::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_string_e2d2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_5d2b::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_string_06d4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_05a1::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_string_vector_Declarable_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_46de::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_string_usize {
    #[inline]
    pub unsafe fn __Cr_dtor_8f1c1(this: *mut Self) { __hash_table_9907::__Cr_dtor_52833(&raw mut (*this).__table_); }
}

impl unordered_map_3528 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_5868::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_2366 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_251f::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_Callable_ptr_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_4eec::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_const_Declarable_ptr_usize {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_6826 {
        __hash_map_iterator_6826::new(__hash_table_d359::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_const_Field_ptr_usize {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_7da3 {
        __hash_map_iterator_7da3::new(__hash_table_caa5::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_const_Value_ptr_usize {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_ec17 {
        __hash_map_iterator_ec17::new(__hash_table_179b::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_string_bool {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_d263 {
        __hash_map_iterator_d263::__Cr_new___hash_iterator_8302_18004(__hash_table_29a1::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_string_usize {
    #[inline]
    pub unsafe fn __Cr_end_dab40(this: *mut Self) -> __hash_map_iterator_8d45 {
        __hash_map_iterator_8d45::__Cr_new___hash_iterator_0631_5b97f(__hash_table_9907::__Cr_end_0e209(
            &raw mut (*this).__table_,
        ))
    }
}

impl unordered_map_usize_usize {
    #[inline]
    pub unsafe fn __Cr_end_15a65(this: *mut Self) -> __hash_map_iterator_6810 {
        __hash_map_iterator_6810::__Cr_new___hash_iterator_3a45_2e67c(__hash_table_c4d3::__Cr_end_80e9b(
            &raw mut (*this).__table_,
        ))
    }
}

impl unordered_map_Callable_ptr_usize {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_4d12 {
        __hash_map_iterator_4d12::new(__hash_table_4eec::end(&raw mut (*this).__table_))
    }
}

impl unordered_map_9a6c {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_map_const_iterator_9ba8 {
        __hash_map_const_iterator_9ba8::new(__hash_table_9e14::end(&raw const (*this).__table_))
    }
}

impl unordered_map_string_string {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_map_const_iterator_a900 {
        __hash_map_const_iterator_a900::new(__hash_table_67aa::end_const(&raw const (*this).__table_))
    }
}

impl unordered_map_3528 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_map_const_iterator_f381 {
        __hash_map_const_iterator_f381::new(__hash_table_5868::end(&raw const (*this).__table_))
    }
}

impl unordered_map_2366 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __hash_map_const_iterator_d2b3 {
        __hash_map_const_iterator_d2b3::new(__hash_table_251f::end(&raw const (*this).__table_))
    }
}

impl unordered_map_const_Declarable_ptr_usize {
    #[inline]
    pub unsafe fn insert_b9be(this: *mut Self, __x: *mut __Cr_pair_const_Declarable_ptr_usize_df493) -> pair_53d5 {
        pair_53d5::new_f33b(__hash_table_d359::__emplace_unique_pair_const_Declarable_ptr_usize(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_map_const_Field_ptr_usize {
    #[inline]
    pub unsafe fn insert_pair_const_Field_ptr_usize_0(
        this: *mut Self,
        __x: *mut __Cr_pair_const_Field_ptr_usize_5a304,
    ) -> pair_774d {
        pair_774d::new_f1f4(__hash_table_caa5::__emplace_unique_pair_const_Field_ptr_usize(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_map_const_Value_ptr_usize {
    #[inline]
    pub unsafe fn insert_pair_const_Value_ptr_usize_0(
        this: *mut Self,
        __x: *mut __Cr_pair_const_Value_ptr_usize_4884e,
    ) -> pair_ff8d {
        pair_ff8d::new_a040(__hash_table_179b::__emplace_unique_pair_const_Value_ptr_usize(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_map_usize_usize {
    #[inline]
    pub unsafe fn insert_pair_usize_usize_0(this: *mut Self, __x: *mut pair_usize_usize) -> pair_c7ea {
        pair_c7ea::new_46c6(__hash_table_c4d3::__emplace_unique_pair_usize_usize(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_Callable_ptr_usize {
    #[inline]
    pub unsafe fn insert_pair_Callable_ptr_usize_0(this: *mut Self, __x: *mut pair_Callable_ptr_usize) -> pair_e235 {
        pair_e235::new_c8a9(__hash_table_4eec::__emplace_unique_pair_Callable_ptr_usize(&raw mut (*this).__table_, __x))
    }
}

impl unordered_map_const_Declarable_ptr_usize {
    #[inline]
    pub unsafe fn insert_7a18(
        this: *mut Self,
        p1: __hash_map_const_iterator_eb97,
        __x: *mut __Cr_pair_const_Declarable_ptr_usize_df493,
    ) -> __hash_map_iterator_6826 {
        Self::insert_b9be(this, __x).first
    }
}

impl unordered_map_const_Field_ptr_usize {
    #[inline]
    pub unsafe fn insert_pair_const_Field_ptr_usize_0___hash_map_const_iterator_438d(
        this: *mut Self,
        p1: __hash_map_const_iterator_438d,
        __x: *mut __Cr_pair_const_Field_ptr_usize_5a304,
    ) -> __hash_map_iterator_7da3 {
        Self::insert_pair_const_Field_ptr_usize_0(this, __x).first
    }
}

impl unordered_map_const_Value_ptr_usize {
    #[inline]
    pub unsafe fn insert_pair_const_Value_ptr_usize_0___hash_map_const_iterator_170e(
        this: *mut Self,
        p1: __hash_map_const_iterator_170e,
        __x: *mut __Cr_pair_const_Value_ptr_usize_4884e,
    ) -> __hash_map_iterator_ec17 {
        Self::insert_pair_const_Value_ptr_usize_0(this, __x).first
    }
}

impl unordered_map_usize_usize {
    #[inline]
    pub unsafe fn insert_pair_usize_usize_0___hash_map_const_iterator_1177(
        this: *mut Self,
        p1: __hash_map_const_iterator_1177,
        __x: *mut pair_usize_usize,
    ) -> __hash_map_iterator_6810 {
        Self::insert_pair_usize_usize_0(this, __x).first
    }
}

impl unordered_map_Callable_ptr_usize {
    #[inline]
    pub unsafe fn insert_pair_Callable_ptr_usize_0___hash_map_const_iterator_5b8c(
        this: *mut Self,
        p1: __hash_map_const_iterator_5b8c,
        __x: *mut pair_Callable_ptr_usize,
    ) -> __hash_map_iterator_4d12 {
        Self::insert_pair_Callable_ptr_usize_0(this, __x).first
    }
}

impl unordered_map_const_Declarable_ptr_usize {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *const Declarable) -> __hash_map_iterator_6826 {
        __hash_map_iterator_6826::new(__hash_table_d359::find_const_Declarable_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_const_Field_ptr_usize {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *const Field) -> __hash_map_iterator_7da3 {
        __hash_map_iterator_7da3::new(__hash_table_caa5::find_const_Field_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_const_Value_ptr_usize {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *const Value) -> __hash_map_iterator_ec17 {
        __hash_map_iterator_ec17::new(__hash_table_179b::find_const_Value_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_string_bool {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const string) -> __hash_map_iterator_d263 {
        __hash_map_iterator_d263::__Cr_new___hash_iterator_8302_18004(__hash_table_29a1::find_string(
            &raw mut (*this).__table_,
            __k,
        ))
    }
}

impl unordered_map_string_usize {
    #[inline]
    pub unsafe fn __Cr_find_string_ref_c82a7(this: *mut Self, __k: *const string) -> __hash_map_iterator_8d45 {
        __hash_map_iterator_8d45::__Cr_new___hash_iterator_0631_5b97f(
            __hash_table_9907::__Cr_find_string_string_ref_1792_438fc(&raw mut (*this).__table_, __k),
        )
    }
}

impl unordered_map_usize_usize {
    #[inline]
    pub unsafe fn __Cr_find_usize_ref_7f858(this: *mut Self, __k: *const usize) -> __hash_map_iterator_6810 {
        __hash_map_iterator_6810::__Cr_new___hash_iterator_3a45_2e67c(
            __hash_table_c4d3::__Cr_find_usize_usize_ref_1792_e3552(&raw mut (*this).__table_, __k),
        )
    }
}

impl unordered_map_Callable_ptr_usize {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut Callable) -> __hash_map_iterator_4d12 {
        __hash_map_iterator_4d12::new(__hash_table_4eec::find_Callable_ptr(&raw mut (*this).__table_, __k))
    }
}

impl unordered_map_9a6c {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const *const Expression) -> __hash_map_const_iterator_9ba8 {
        __hash_map_const_iterator_9ba8::new(__hash_table_9e14::find_const_Expression_ptr(
            &raw const (*this).__table_,
            __k,
        ))
    }
}

impl unordered_map_string_string {
    #[inline]
    pub unsafe fn find_const(this: *const Self, __k: *const string) -> __hash_map_const_iterator_a900 {
        __hash_map_const_iterator_a900::new(__hash_table_67aa::find_string_const(&raw const (*this).__table_, __k))
    }
}

impl unordered_map_3528 {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const vector_const_Type_ptr) -> __hash_map_const_iterator_f381 {
        __hash_map_const_iterator_f381::new(__hash_table_5868::find_vector_const_Type_ptr(
            &raw const (*this).__table_,
            __k,
        ))
    }
}

impl unordered_map_2366 {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const vector_const_Type_ptr) -> __hash_map_const_iterator_d2b3 {
        __hash_map_const_iterator_d2b3::new(__hash_table_251f::find_vector_const_Type_ptr(
            &raw const (*this).__table_,
            __k,
        ))
    }
}

impl unordered_map_string_usize {
    pub unsafe fn ctor(this: *mut Self, __n: usize, __hf: hash_string, __eql: equal_to_string) {
        (*this).__table_ = __hash_table_9907::new___unordered_map_hasher_string_3c4e_ref(
            &__unordered_map_hasher_string_3c4e::new_hash_string_ref(__hf),
            &__unordered_map_equal_string_e87e::new_equal_to_string_ref(__eql),
        );
        __hash_table_9907::__Cr___rehash_unique_usize_db7ce(&raw mut (*this).__table_, __n);
    }
}

impl unordered_map_string_string {
    pub unsafe fn ctor(this: *mut Self, __il: initializer_list_pair_const_string_string) {
        (*this).__table_ = __hash_table_67aa::__Cr_new_ca757();
        Self::insert_ea69(this, __il.begin(), __il.end());
    }

    #[inline]
    pub unsafe fn insert_ea69(
        this: *mut Self,
        mut __first: *const pair_const_string_string,
        __last: *const pair_const_string_string,
    ) {
        while __first != __last {
            __hash_table_67aa::__emplace_unique_pair_const_string_string_ref(&raw mut (*this).__table_, __first);
            __first = __first.add(1);
        }
    }
}

impl unordered_map_1b46 {
    pub unsafe fn op_index(this: *mut Self, __k: *const *const ClassType) -> *mut *mut InstanceTypeTree {
        &raw mut (*__hash_table_adc8::__emplace_unique_4f94(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_ClassType_ptr_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_9a6c {
    pub unsafe fn __Cr_op_index_Expression_ptr_ref_02e07(
        this: *mut Self,
        __k: *const *const Expression,
    ) -> *mut *const Identifier {
        &raw mut (*__hash_table_9e14::__emplace_unique_038b(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_Expression_ptr_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_string_e2d2 {
    pub unsafe fn op_index(this: *mut Self, __k: *const string) -> *mut optional_Binding_LocalLabel_ptr {
        &raw mut (*__hash_table_5d2b::__emplace_unique_3f14(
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

impl unordered_map_string_06d4 {
    pub unsafe fn op_index(this: *mut Self, __k: *const string) -> *mut optional_Binding_LocalValue_ptr {
        &raw mut (*__hash_table_05a1::__emplace_unique_bb12(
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

impl unordered_map_string_vector_Declarable_ptr {
    pub unsafe fn op_index(this: *mut Self, __k: *const string) -> *mut vector_Declarable_ptr {
        &raw mut (*__hash_table_46de::__emplace_unique_39e7(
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

impl unordered_map_string_usize {
    pub unsafe fn op_index(this: *mut Self, __k: *const string) -> *mut usize {
        &raw mut (*__hash_table_9907::__emplace_unique_43a4(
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

impl unordered_map_3528 {
    pub unsafe fn op_index(this: *mut Self, __k: *const vector_const_Type_ptr) -> *mut *const Type {
        &raw mut (*__hash_table_5868::__emplace_unique_c034(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_vector_const_Type_ptr_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_2366 {
    pub unsafe fn op_index(this: *mut Self, __k: *const vector_const_Type_ptr) -> *mut *mut Callable {
        &raw mut (*__hash_table_251f::__emplace_unique_b820(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_vector_const_Type_ptr_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_9a6c {
    pub unsafe fn __Cr_op_index_Expression_ptr_ref_e19a7(
        this: *mut Self,
        __k: *mut *const Expression,
    ) -> *mut *const Identifier {
        &raw mut (*__hash_table_9e14::__emplace_unique_1449(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_const_Expression_ptr(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

impl unordered_map_string_bool {
    pub unsafe fn op_index(this: *mut Self, __k: *mut string) -> *mut bool {
        &raw mut (*__hash_table_29a1::__emplace_unique_e4f5(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_string(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}
