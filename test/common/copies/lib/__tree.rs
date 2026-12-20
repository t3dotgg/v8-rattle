// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__tree

use crate::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_6bf3, __static_fancy_pointer_cast_b863, __static_fancy_pointer_cast_c4f8,
    pointer_traits_ee1e,
};
use crate::lib::__tree::{
    __tree_6eee, __tree_balance_after_insert___tree_node_base_void_ptr_ptr,
    __tree_end_node___tree_node_base_void_ptr_ptr, __tree_iterator_846b, __tree_min___tree_node_base_void_ptr_ptr,
    __tree_next_iter_70f5, __tree_node_base_void_ptr, __tree_remove___tree_node_base_void_ptr_ptr,
};
use crate::lib::__utility::pair::{get_0_8344, get_1_a892, pair_552f};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::tuple::tuple;
use crate::src::copies::lib::__memory::allocator::allocator_cae8;
use crate::src::copies::lib::__memory::allocator_traits::allocator_traits_6868;
use crate::src::copies::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_29b7, __static_fancy_pointer_cast_58f7, __static_fancy_pointer_cast_6b8d,
    __static_fancy_pointer_cast_c002,
};
use crate::src::copies::lib::__memory::unique_ptr::__Cr_unique_ptr_8323_18323;
use crate::src::copies::lib::__tree::{
    __tree_32b9, __tree_32b9___tree_deleter, __tree_iterator_ce59, __tree_node___value_type_u32_u32_void_ptr,
    __tree_node_destructor_2c43,
};
use crate::src::copies::lib::__utility::pair::pair_const_u32_u32;
use crate::src::copies::lib::__vector::vector::__Cr_vector_u16_afb8d;
use crate::src::copies::lib::tuple::{__Cr_tuple_i32_ref_42602, __Cr_tuple_i32_ref_7cb02};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::test_::common::copies::lib::__functional::operations::less_UntypedFunctionMockerBase_ptr;
use crate::test_::common::copies::lib::__memory::allocator::{
    allocator_1d31, allocator_3366, allocator_357c, allocator_6714, allocator_8e76,
    allocator___tree_node_Expectation_void_ptr, allocator_a564, allocator_a902, allocator_ce09,
};
use crate::test_::common::copies::lib::__memory::allocator_traits::{
    allocator_traits_19bc, allocator_traits_1ee9, allocator_traits_2794, allocator_traits_4285, allocator_traits_4a70,
    allocator_traits_4d0f, allocator_traits_7bf8, allocator_traits_c5f1, allocator_traits_fee0,
};
use crate::test_::common::copies::lib::__memory::construct_at::{
    __construct_at_0f9b, __construct_at_2ca5, __construct_at_478a, __construct_at_4f2b, __construct_at_5235,
    __construct_at_7ef4, __construct_at_bdf2, __construct_at_c1a2, __construct_at_cc8f, __construct_at_cf1b,
    __construct_at_f9f1,
};
use crate::test_::common::copies::lib::__memory::pointer_traits::{
    __static_fancy_pointer_cast_0375, __static_fancy_pointer_cast_0a85, __static_fancy_pointer_cast_0abb,
    __static_fancy_pointer_cast_0f17, __static_fancy_pointer_cast_2568, __static_fancy_pointer_cast_2ddc,
    __static_fancy_pointer_cast_35e2, __static_fancy_pointer_cast_38a3, __static_fancy_pointer_cast_39f3,
    __static_fancy_pointer_cast_3ffd, __static_fancy_pointer_cast_543f, __static_fancy_pointer_cast_59b5,
    __static_fancy_pointer_cast_6502, __static_fancy_pointer_cast_6962, __static_fancy_pointer_cast_8bd1,
    __static_fancy_pointer_cast_8c07, __static_fancy_pointer_cast_956c, __static_fancy_pointer_cast_97ea,
    __static_fancy_pointer_cast_9bc3, __static_fancy_pointer_cast_9d74, __static_fancy_pointer_cast_9f04,
    __static_fancy_pointer_cast_a163, __static_fancy_pointer_cast_b502, __static_fancy_pointer_cast_ba81,
    __static_fancy_pointer_cast_bc98, __static_fancy_pointer_cast_bd3b, __static_fancy_pointer_cast_c036,
    __static_fancy_pointer_cast_c1f4, __static_fancy_pointer_cast_c23a, __static_fancy_pointer_cast_cb77,
    __static_fancy_pointer_cast_d1ef, __static_fancy_pointer_cast_d371, __static_fancy_pointer_cast_d3b5,
    __static_fancy_pointer_cast_d738, __static_fancy_pointer_cast_e28d, __static_fancy_pointer_cast_f91d,
    pointer_traits_0759, pointer_traits_9184, pointer_traits_a603, pointer_traits_ad81, pointer_traits_b1ba,
    pointer_traits_const_Expectation_ptr, pointer_traits_pair_const_i32_u32_ptr,
};
use crate::test_::common::copies::lib::__memory::unique_ptr::{
    unique_ptr_0368, unique_ptr_141e, unique_ptr_179b, unique_ptr_1b56, unique_ptr_2de0, unique_ptr_32a6,
    unique_ptr_53e9, unique_ptr_abc7, unique_ptr_c0bd, unique_ptr_e074,
};
use crate::test_::common::copies::lib::__type_traits::make_transparent::{
    __as_transparent_28c2, __as_transparent_Expectation_Less_0, __as_transparent_WasmOpcode_5b14,
    __as_transparent_const_void_ptr_3dec, __as_transparent_i32_28eb, __as_transparent_i32_5aac,
    __as_transparent_i32_96f6, __as_transparent_string_9121, __as_transparent_vector_u16_1ab5,
};
use crate::test_::common::copies::lib::__utility::lazy_synth_three_way_comparator::{
    __lazy_compare_result_9e62, __lazy_compare_result_Less_Expectation_Expectation, __lazy_compare_result_less_9560,
    __lazy_compare_result_less_WasmOpcode_WasmOpcode, __lazy_compare_result_less_f322,
    __lazy_synth_three_way_comparator_Less_Expectation_Expectation, __lazy_synth_three_way_comparator_less_3c24,
};
use crate::test_::common::copies::lib::__utility::pair::{
    pair_00ad, pair_19c7, pair_2f4e, pair_85a7, pair_abad, pair_b14a, pair_cb39, pair_const_WasmOpcode_map_i32_u32,
    pair_const_i32_deb7, pair_const_i32_u32, pair_const_i32_vector_Global_Context, pair_const_string_fc4f,
    pair_const_vector_u16_Global_Module, pair_const_void_ptr_MockObjectState, pair_def4, pair_e2a8,
};
use crate::test_::common::copies::lib::__utility::try_key_extraction::{
    __try_key_extraction_Expectation_f834, __try_key_extraction_WasmOpcode_089f,
    __try_key_extraction_const_void_ptr_3d06, __try_key_extraction_e48d, __try_key_extraction_i32_Lambda_3683,
    __try_key_extraction_i32_Lambda_71fa, __try_key_extraction_i32_Lambda_a73c,
    __try_key_extraction_string_Lambda_1f4e, __try_key_extraction_vector_u16_2fe4,
    __try_key_extraction_vector_u16_f2c8,
};
use crate::test_::common::copies::lib::map::{
    __lazy_synth_three_way_comparator_6226, __lazy_synth_three_way_comparator_6e73,
    __lazy_synth_three_way_comparator_7303, __lazy_synth_three_way_comparator_b287,
    __lazy_synth_three_way_comparator_b5c0, __lazy_synth_three_way_comparator_bf2b,
    __lazy_synth_three_way_comparator_cedc, __lazy_synth_three_way_comparator_f1a0,
    __map_value_compare_WasmOpcode_aa1d, __map_value_compare_const_void_ptr_553e, __map_value_compare_i32_1221,
    __map_value_compare_i32_aee4, __map_value_compare_i32_pair_const_i32_u32_less_i32, __map_value_compare_string_f468,
    __map_value_compare_vector_u16_9a0b,
};
use crate::test_::common::copies::lib::tuple::{
    __Cr_tuple_vector_u16_ref_0ae57, __Cr_tuple_vector_u16_ref_1bb5f, tuple_WasmOpcode_ref, tuple_void_ptr_ref,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    Expectation, Expectation_Less, UntypedFunctionMockerBase,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_ae30 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_void_ptr_MockObjectState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_1b90 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_i32_deb7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_505a {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_i32_vector_Global_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node___value_type_i32_u32_void_ptr {
    pub base: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __right_: *mut __tree_node_base_void_ptr,
    pub __parent_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __is_black_: bool,
    pub __value_: pair_const_i32_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_050a {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_string_fc4f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_6795 {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_vector_u16_Global_Module,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_4bde {
    pub base: __tree_node_base_void_ptr,
    pub __value_: pair_const_WasmOpcode_map_i32_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_Expectation_void_ptr {
    pub base: __tree_node_base_void_ptr,
    pub __value_: Expectation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_a95f {
    pub base: __tree_node_base_void_ptr,
    pub __value_: *mut UntypedFunctionMockerBase,
}

impl __tree_node_ae30 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_void_ptr_MockObjectState { &raw mut (*this).__value_ }
}

impl __tree_node_1b90 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_i32_deb7 { &raw mut (*this).__value_ }
}

impl __tree_node_505a {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_i32_vector_Global_Context {
        &raw mut (*this).__value_
    }
}

impl __tree_node___value_type_i32_u32_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_i32_u32 { &raw mut (*this).__value_ }
}

impl __tree_node_050a {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_string_fc4f { &raw mut (*this).__value_ }
}

impl __tree_node_6795 {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_vector_u16_Global_Module { &raw mut (*this).__value_ }
}

impl __tree_node_4bde {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut pair_const_WasmOpcode_map_i32_u32 { &raw mut (*this).__value_ }
}

impl __tree_node_Expectation_void_ptr {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut Expectation { &raw mut (*this).__value_ }
}

impl __tree_node_a95f {
    #[inline]
    pub unsafe fn __get_value(this: *mut Self) -> *mut *mut UntypedFunctionMockerBase { &raw mut (*this).__value_ }
}

impl __tree_node_ae30 {
    #[inline]
    pub unsafe fn ctor_d3ce(
        this: *mut Self,
        __na: allocator_3366,
        __args: piecewise_construct_t,
        __args_3: tuple_void_ptr_ref,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_c5f1::construct_e6d1(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_1b90 {
    #[inline]
    pub unsafe fn ctor_5112(
        this: *mut Self,
        __na: allocator_a564,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_i32_ref_7cb02,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_1ee9::construct_4cb6(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_505a {
    #[inline]
    pub unsafe fn ctor_0be9(
        this: *mut Self,
        __na: allocator_a902,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_i32_ref_42602,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_fee0::construct_6619(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node___value_type_i32_u32_void_ptr {
    #[inline]
    pub unsafe fn ctor_a925(
        this: *mut Self,
        __na: allocator_8e76,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_i32_ref_42602,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_7bf8::construct_2564(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_050a {
    #[inline]
    pub unsafe fn ctor_7ab5(
        this: *mut Self,
        __na: allocator_6714,
        __args: *mut string,
        __args_3: *mut TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_19bc::construct_1b89(__na, Self::__get_value(this), __args, __args_3);
    }
}

impl __tree_node_6795 {
    #[inline]
    pub unsafe fn ctor_e687(
        this: *mut Self,
        __na: allocator_ce09,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_vector_u16_ref_1bb5f,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_2794::construct_1ca1(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn ctor_305e(
        this: *mut Self,
        __na: allocator_ce09,
        __args: piecewise_construct_t,
        __args_3: __Cr_tuple_vector_u16_ref_0ae57,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_2794::construct_c332(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node___value_type_u32_u32_void_ptr {
    #[inline]
    pub unsafe fn ctor_b95e(this: *mut Self, __na: allocator_cae8, __args: pair_const_u32_u32) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_6868::construct_1bbb(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_4bde {
    #[inline]
    pub unsafe fn ctor_748f(
        this: *mut Self,
        __na: allocator_357c,
        __args: piecewise_construct_t,
        __args_3: tuple_WasmOpcode_ref,
        __args_4: tuple,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_4a70::construct_ec7d(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_Expectation_void_ptr {
    #[inline]
    pub unsafe fn ctor_de5a(
        this: *mut Self,
        __na: allocator___tree_node_Expectation_void_ptr,
        __args: *const Expectation,
    ) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_4285::construct_Expectation_Expectation_ref_0(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node_a95f {
    #[inline]
    pub unsafe fn ctor_797a(this: *mut Self, __na: allocator_1d31, __args: *mut UntypedFunctionMockerBase) {
        *(this as *mut __tree_node_base_void_ptr) = __tree_node_base_void_ptr::__Cr_new_4c43c();
        allocator_traits_4d0f::construct_f6d8(__na, Self::__get_value(this), __args);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_26e6 {
    pub __na_: *mut allocator_3366,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_79b2 {
    pub __na_: *mut allocator_a564,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_a6ea {
    pub __na_: *mut allocator_a902,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_d1c4 {
    pub __na_: *mut allocator_8e76,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_f62f {
    pub __na_: *mut allocator_6714,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_593a {
    pub __na_: *mut allocator_ce09,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_2d27 {
    pub __na_: *mut allocator_357c,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_f4a5 {
    pub __na_: *mut allocator___tree_node_Expectation_void_ptr,
    pub __value_constructed: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_node_destructor_223b {
    pub __na_: *mut allocator_1d31,
    pub __value_constructed: bool,
}

impl __tree_node_destructor_26e6 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_3366, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_79b2 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_a564, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_a6ea {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_a902, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_d1c4 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_8e76, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_f62f {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_6714, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_593a {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_ce09, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_2d27 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_357c, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_f4a5 {
    #[inline]
    pub unsafe fn new(__na: *mut allocator___tree_node_Expectation_void_ptr, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_223b {
    #[inline]
    pub unsafe fn new(__na: *mut allocator_1d31, __val: bool) -> Self {
        Self { __na_: __na, __value_constructed: __val }
    }
}

impl __tree_node_destructor_26e6 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_ae30) {
        if (*this).__value_constructed {
            allocator_traits_c5f1::destroy_58ea(*(*this).__na_, __tree_node_ae30::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_c5f1::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_79b2 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_1b90) {
        if (*this).__value_constructed {
            allocator_traits_1ee9::destroy_ae03(*(*this).__na_, __tree_node_1b90::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_1ee9::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_a6ea {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_505a) {
        if (*this).__value_constructed {
            allocator_traits_fee0::destroy_e4e8(*(*this).__na_, __tree_node_505a::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_fee0::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_d1c4 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node___value_type_i32_u32_void_ptr) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_7bf8::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_f62f {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_050a) {
        if (*this).__value_constructed {
            allocator_traits_19bc::destroy_3169(*(*this).__na_, __tree_node_050a::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_19bc::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_593a {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_6795) {
        if (*this).__value_constructed {
            allocator_traits_2794::destroy_1c1c(*(*this).__na_, __tree_node_6795::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_2794::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_2d27 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_4bde) {
        if (*this).__value_constructed {
            allocator_traits_4a70::destroy_9af5(*(*this).__na_, __tree_node_4bde::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits_4a70::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_f4a5 {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_Expectation_void_ptr) {
        if (*this).__value_constructed {
            allocator_traits_4285::destroy_Expectation_0(
                *(*this).__na_,
                __tree_node_Expectation_void_ptr::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits_4285::deallocate((*this).__na_, __p, 1);
        }
    }
}

impl __tree_node_destructor_223b {
    #[inline]
    pub unsafe fn call(this: *mut Self, __p: *mut __tree_node_a95f) {
        if (*this).__value_constructed {}
        if !__p.is_null() {
            allocator_traits_4d0f::deallocate((*this).__na_, __p, 1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_1379 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_70c9 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_b0dc {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_8063 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_eaa4 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_3d2c {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_c4b4 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_Expectation_3c19 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_iterator_dac7 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

impl __tree_iterator_1379 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_void_ptr_MockObjectState {
        __tree_node_ae30::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_70c9 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_i32_deb7 {
        __tree_node_1b90::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_b0dc {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_i32_vector_Global_Context {
        __tree_node_505a::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_eaa4 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_fc4f {
        __tree_node_050a::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_c4b4 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_WasmOpcode_map_i32_u32 {
        __tree_node_4bde::__get_value(Self::__get_np(this))
    }
}

impl __tree_iterator_1379 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_void_ptr_MockObjectState {
        pointer_traits_9184::pointer_to(__tree_node_ae30::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_70c9 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_i32_deb7 {
        pointer_traits_ad81::pointer_to(__tree_node_1b90::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_b0dc {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_i32_vector_Global_Context {
        pointer_traits_a603::pointer_to(__tree_node_505a::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_8063 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_i32_u32 {
        pointer_traits_pair_const_i32_u32_ptr::pointer_to(__tree_node___value_type_i32_u32_void_ptr::__get_value(
            Self::__get_np(this),
        ))
    }
}

impl __tree_iterator_3d2c {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_vector_u16_Global_Module {
        pointer_traits_b1ba::pointer_to(__tree_node_6795::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_c4b4 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_WasmOpcode_map_i32_u32 {
        pointer_traits_0759::pointer_to(__tree_node_4bde::__get_value(Self::__get_np(this)))
    }
}

impl __tree_iterator_1379 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_70c9 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_b0dc {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_eaa4 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_3d2c {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_ce59 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_c4b4 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_iterator_dac7 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

#[inline]
pub unsafe fn op_eq___tree_iterator_dac7_ref(__x: __tree_iterator_dac7, __y: __tree_iterator_dac7) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_3d2c_ref(__x: __tree_iterator_3d2c, __y: __tree_iterator_3d2c) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_c4b4_ref(__x: __tree_iterator_c4b4, __y: __tree_iterator_c4b4) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_b0dc_ref(__x: __tree_iterator_b0dc, __y: __tree_iterator_b0dc) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_eaa4_ref(__x: __tree_iterator_eaa4, __y: __tree_iterator_eaa4) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_ce59_ref(__x: __tree_iterator_ce59, __y: __tree_iterator_ce59) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_iterator_70c9_ref(__x: __tree_iterator_70c9, __y: __tree_iterator_70c9) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq(__x: __tree_iterator_1379, __y: __tree_iterator_1379) -> bool { __x.__ptr_ == __y.__ptr_ }

#[inline]
pub unsafe fn op_ne___tree_iterator_c4b4_ref(__x: __tree_iterator_c4b4, __y: __tree_iterator_c4b4) -> bool {
    !op_eq___tree_iterator_c4b4_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_iterator_eaa4_ref(__x: __tree_iterator_eaa4, __y: __tree_iterator_eaa4) -> bool {
    !op_eq___tree_iterator_eaa4_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_iterator_ce59_ref(__x: __tree_iterator_ce59, __y: __tree_iterator_ce59) -> bool {
    !op_eq___tree_iterator_ce59_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_iterator_70c9_ref(__x: __tree_iterator_70c9, __y: __tree_iterator_70c9) -> bool {
    !op_eq___tree_iterator_70c9_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne(__x: __tree_iterator_1379, __y: __tree_iterator_1379) -> bool { !op_eq(__x, __y) }

impl __tree_iterator_1379 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_ae30) -> Self { Self { __ptr_: __static_fancy_pointer_cast_d738(__p) } }
}

impl __tree_iterator_70c9 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_1b90) -> Self { Self { __ptr_: __static_fancy_pointer_cast_c1f4(__p) } }
}

impl __tree_iterator_b0dc {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_505a) -> Self { Self { __ptr_: __static_fancy_pointer_cast_0abb(__p) } }
}

impl __tree_iterator_8063 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node___value_type_i32_u32_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_9f04(__p) }
    }
}

impl __tree_iterator_eaa4 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_050a) -> Self { Self { __ptr_: __static_fancy_pointer_cast_6502(__p) } }
}

impl __tree_iterator_3d2c {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_6795) -> Self { Self { __ptr_: __static_fancy_pointer_cast_8bd1(__p) } }
}

impl __tree_iterator_c4b4 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_4bde) -> Self { Self { __ptr_: __static_fancy_pointer_cast_6962(__p) } }
}

impl __tree_iterator_Expectation_3c19 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_Expectation_void_ptr) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_956c(__p) }
    }
}

impl __tree_iterator_dac7 {
    #[inline]
    pub unsafe fn new(__p: *mut __tree_node_a95f) -> Self { Self { __ptr_: __static_fancy_pointer_cast_ba81(__p) } }
}

impl __tree_iterator_1379 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_70c9 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_b0dc {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_eaa4 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_3d2c {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_c4b4 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_dac7 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __p }
    }
}

impl __tree_iterator_1379 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_ae30 {
        __static_fancy_pointer_cast_35e2((*this).__ptr_)
    }
}

impl __tree_iterator_70c9 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_1b90 {
        __static_fancy_pointer_cast_c036((*this).__ptr_)
    }
}

impl __tree_iterator_b0dc {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_505a {
        __static_fancy_pointer_cast_b502((*this).__ptr_)
    }
}

impl __tree_iterator_8063 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node___value_type_i32_u32_void_ptr {
        __static_fancy_pointer_cast_0a85((*this).__ptr_)
    }
}

impl __tree_iterator_eaa4 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_050a {
        __static_fancy_pointer_cast_2ddc((*this).__ptr_)
    }
}

impl __tree_iterator_3d2c {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_6795 {
        __static_fancy_pointer_cast_97ea((*this).__ptr_)
    }
}

impl __tree_iterator_c4b4 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_4bde {
        __static_fancy_pointer_cast_c23a((*this).__ptr_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_1207 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_15a6 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_adaf {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_c4c2 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_6257 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_Expectation_9f63 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_const_iterator_bcc8 {
    pub __ptr_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
}

impl __tree_const_iterator_1207 {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_1379) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_15a6 {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_70c9) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_adaf {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_b0dc) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_6257 {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_3d2c) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_Expectation_9f63 {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_Expectation_3c19) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_bcc8 {
    #[inline]
    pub unsafe fn new(__p: __tree_iterator_dac7) -> Self { Self { __ptr_: __p.__ptr_ } }
}

impl __tree_const_iterator_1207 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_void_ptr_MockObjectState {
        __tree_node_ae30::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_15a6 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_i32_deb7 {
        __tree_node_1b90::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_adaf {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_i32_vector_Global_Context {
        __tree_node_505a::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_c4c2 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_i32_u32 {
        __tree_node___value_type_i32_u32_void_ptr::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_6257 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_vector_u16_Global_Module {
        __tree_node_6795::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_Expectation_9f63 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const Expectation {
        __tree_node_Expectation_void_ptr::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_bcc8 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *const *mut UntypedFunctionMockerBase {
        __tree_node_a95f::__get_value(Self::__get_np(this))
    }
}

impl __tree_const_iterator_Expectation_9f63 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *const Expectation {
        pointer_traits_const_Expectation_ptr::pointer_to(__tree_node_Expectation_void_ptr::__get_value(Self::__get_np(
            this,
        )))
    }
}

impl __tree_const_iterator_1207 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_c4c2 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_Expectation_9f63 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

impl __tree_const_iterator_bcc8 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__ptr_ = __tree_next_iter_70f5(__static_fancy_pointer_cast_6bf3((*this).__ptr_));
        this
    }
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_1207_ref(
    __x: __tree_const_iterator_1207,
    __y: __tree_const_iterator_1207,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_Expectation_9f63_ref(
    __x: __tree_const_iterator_Expectation_9f63,
    __y: __tree_const_iterator_Expectation_9f63,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_bcc8_ref(
    __x: __tree_const_iterator_bcc8,
    __y: __tree_const_iterator_bcc8,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_eq___tree_const_iterator_c4c2_ref(
    __x: __tree_const_iterator_c4c2,
    __y: __tree_const_iterator_c4c2,
) -> bool {
    __x.__ptr_ == __y.__ptr_
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_1207_ref(
    __x: __tree_const_iterator_1207,
    __y: __tree_const_iterator_1207,
) -> bool {
    !op_eq___tree_const_iterator_1207_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_Expectation_9f63_ref(
    __x: __tree_const_iterator_Expectation_9f63,
    __y: __tree_const_iterator_Expectation_9f63,
) -> bool {
    !op_eq___tree_const_iterator_Expectation_9f63_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_bcc8_ref(
    __x: __tree_const_iterator_bcc8,
    __y: __tree_const_iterator_bcc8,
) -> bool {
    !op_eq___tree_const_iterator_bcc8_ref(__x, __y)
}

#[inline]
pub unsafe fn op_ne___tree_const_iterator_c4c2_ref(
    __x: __tree_const_iterator_c4c2,
    __y: __tree_const_iterator_c4c2,
) -> bool {
    !op_eq___tree_const_iterator_c4c2_ref(__x, __y)
}

impl __tree_const_iterator_c4c2 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_c4f8(__p) }
    }
}

impl __tree_const_iterator_Expectation_9f63 {
    #[inline]
    pub unsafe fn new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
        __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    ) -> Self {
        Self { __ptr_: __static_fancy_pointer_cast_c4f8(__p) }
    }
}

impl __tree_const_iterator_1207 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_ae30 {
        __static_fancy_pointer_cast_35e2((*this).__ptr_)
    }
}

impl __tree_const_iterator_15a6 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_1b90 {
        __static_fancy_pointer_cast_c036((*this).__ptr_)
    }
}

impl __tree_const_iterator_adaf {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_505a {
        __static_fancy_pointer_cast_b502((*this).__ptr_)
    }
}

impl __tree_const_iterator_c4c2 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node___value_type_i32_u32_void_ptr {
        __static_fancy_pointer_cast_0a85((*this).__ptr_)
    }
}

impl __tree_const_iterator_6257 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_6795 {
        __static_fancy_pointer_cast_97ea((*this).__ptr_)
    }
}

impl __tree_const_iterator_Expectation_9f63 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_Expectation_void_ptr {
        __static_fancy_pointer_cast_9bc3((*this).__ptr_)
    }
}

impl __tree_const_iterator_bcc8 {
    #[inline]
    pub unsafe fn __get_np(this: *const Self) -> *mut __tree_node_a95f {
        __static_fancy_pointer_cast_8c07((*this).__ptr_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_0d79 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_8493 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_7fba {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_7745 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_9e4a {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_3565 {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_9d5c {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_Expectation_Less_709c {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_518b {
    pub __begin_node_: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __end_node_: __tree_end_node___tree_node_base_void_ptr_ptr,
    pub __size_: usize,
}

impl __tree_0d79 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_8493 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_7fba {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_7745 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_9e4a {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_3565 {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_9d5c {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_Expectation_Less_709c {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_518b {
    #[inline]
    pub unsafe fn __end_node(this: *mut Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*this).__end_node_,
        )
    }
}

impl __tree_0d79 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_8493 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_7fba {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_7745 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_9e4a {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_3565 {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_9d5c {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_Expectation_Less_709c {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_518b {
    #[inline]
    pub unsafe fn __end_node_const(this: *const Self) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw const (*this).__end_node_ as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    }
}

impl __tree_0d79 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_3366 { this as *mut allocator_3366 }
}

impl __tree_8493 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_a564 { this as *mut allocator_a564 }
}

impl __tree_7fba {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_a902 { this as *mut allocator_a902 }
}

impl __tree_7745 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_8e76 { this as *mut allocator_8e76 }
}

impl __tree_9e4a {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_6714 { this as *mut allocator_6714 }
}

impl __tree_3565 {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_ce09 { this as *mut allocator_ce09 }
}

impl __tree_9d5c {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_357c { this as *mut allocator_357c }
}

impl __tree_Expectation_Less_709c {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator___tree_node_Expectation_void_ptr {
        this as *mut allocator___tree_node_Expectation_void_ptr
    }
}

impl __tree_518b {
    #[inline]
    pub unsafe fn __node_alloc(this: *mut Self) -> *mut allocator_1d31 { this as *mut allocator_1d31 }
}

impl __tree_32b9 {
    #[inline]
    pub unsafe fn __node_alloc_const(this: *const Self) -> *const allocator_cae8 { this as *const allocator_cae8 }
}

impl __tree_7745 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_518b {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).__size_ }
}

impl __tree_0d79 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_const_void_ptr_553e {
        this as *mut __map_value_compare_const_void_ptr_553e
    }
}

impl __tree_8493 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_i32_1221 {
        this as *mut __map_value_compare_i32_1221
    }
}

impl __tree_7fba {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_i32_aee4 {
        this as *mut __map_value_compare_i32_aee4
    }
}

impl __tree_7745 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_i32_pair_const_i32_u32_less_i32 {
        this as *mut __map_value_compare_i32_pair_const_i32_u32_less_i32
    }
}

impl __tree_9e4a {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_string_f468 {
        this as *mut __map_value_compare_string_f468
    }
}

impl __tree_3565 {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_vector_u16_9a0b {
        this as *mut __map_value_compare_vector_u16_9a0b
    }
}

impl __tree_9d5c {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut __map_value_compare_WasmOpcode_aa1d {
        this as *mut __map_value_compare_WasmOpcode_aa1d
    }
}

impl __tree_Expectation_Less_709c {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut Expectation_Less { this as *mut Expectation_Less }
}

impl __tree_518b {
    #[inline]
    pub unsafe fn value_comp(this: *mut Self) -> *mut less_UntypedFunctionMockerBase_ptr {
        this as *mut less_UntypedFunctionMockerBase_ptr
    }
}

impl __tree_0d79 {
    #[inline]
    pub unsafe fn value_comp_const(this: *const Self) -> *const __map_value_compare_const_void_ptr_553e {
        this as *const __map_value_compare_const_void_ptr_553e
    }

    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_ae30 {
        __static_fancy_pointer_cast_d371((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_8493 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_1b90 {
        __static_fancy_pointer_cast_cb77((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_7fba {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_505a {
        __static_fancy_pointer_cast_3ffd((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_7745 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node___value_type_i32_u32_void_ptr {
        __static_fancy_pointer_cast_2568((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_9e4a {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_050a {
        __static_fancy_pointer_cast_59b5((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_3565 {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_6795 {
        __static_fancy_pointer_cast_f91d((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_9d5c {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_4bde {
        __static_fancy_pointer_cast_0375((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_Expectation_Less_709c {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_Expectation_void_ptr {
        __static_fancy_pointer_cast_9d74((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_518b {
    #[inline]
    pub unsafe fn __root(this: *const Self) -> *mut __tree_node_a95f {
        __static_fancy_pointer_cast_bd3b((*Self::__end_node_const(this)).__left_)
    }
}

impl __tree_0d79 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_8493 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_7fba {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_7745 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_9e4a {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_3565 {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_9d5c {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_Expectation_Less_709c {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_518b {
    #[inline]
    pub unsafe fn __root_ptr(this: *const Self) -> *mut *mut __tree_node_base_void_ptr {
        &raw mut (*Self::__end_node_const(this)).__left_
    }
}

impl __tree_0d79 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_const_void_ptr_553e) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_8493 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_i32_1221) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_7fba {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_i32_aee4) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_7745 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_i32_pair_const_i32_u32_less_i32) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_9e4a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_string_f468) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_3565 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_vector_u16_9a0b) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_9d5c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: __map_value_compare_WasmOpcode_aa1d) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_Expectation_Less_709c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: Expectation_Less) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_518b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __comp: less_UntypedFunctionMockerBase_ptr) {
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
    }
}

impl __tree_0d79 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_8493 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_7fba {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_7745 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_9e4a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_3565 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_9d5c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_Expectation_Less_709c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_518b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::destroy(this, Self::__root(this)); }
}

impl __tree_0d79 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_1379 {
        __tree_iterator_1379::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_8493 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_70c9 {
        __tree_iterator_70c9::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_9e4a {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_eaa4 {
        __tree_iterator_eaa4::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_32b9 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_ce59 {
        __tree_iterator_ce59::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_9d5c {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_c4b4 {
        __tree_iterator_c4b4::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_518b {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __tree_iterator_dac7 {
        __tree_iterator_dac7::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_7745 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_c4c2 {
        __tree_const_iterator_c4c2::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr((*this).__begin_node_)
    }
}

impl __tree_Expectation_Less_709c {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __tree_const_iterator_Expectation_9f63 {
        __tree_const_iterator_Expectation_9f63::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            (*this).__begin_node_,
        )
    }
}

impl __tree_0d79 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_1379 {
        __tree_iterator_1379::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_8493 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_70c9 {
        __tree_iterator_70c9::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_7fba {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_b0dc {
        __tree_iterator_b0dc::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_9e4a {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_eaa4 {
        __tree_iterator_eaa4::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_3565 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_3d2c {
        __tree_iterator_3d2c::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_32b9 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_ce59 {
        __tree_iterator_ce59::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_9d5c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_c4b4 {
        __tree_iterator_c4b4::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_518b {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __tree_iterator_dac7 {
        __tree_iterator_dac7::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node(this))
    }
}

impl __tree_7745 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_c4c2 {
        __tree_const_iterator_c4c2::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(Self::__end_node_const(this))
    }
}

impl __tree_Expectation_Less_709c {
    #[inline]
    pub unsafe fn end(this: *const Self) -> __tree_const_iterator_Expectation_9f63 {
        __tree_const_iterator_Expectation_9f63::new___tree_end_node___tree_node_base_void_ptr_ptr_ptr(
            Self::__end_node_const(this),
        )
    }
}

impl __tree_0d79 {
    #[inline]
    pub unsafe fn __emplace_unique_d44a(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_void_ptr_ref,
        __args_3: *mut tuple,
    ) -> pair_b14a {
        __try_key_extraction_const_void_ptr_3d06(
            __tree_0d79___emplace_unique_d44a_Lambda_1078 { this_: this },
            __tree_0d79___emplace_unique_d44a_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_8493 {
    #[inline]
    pub unsafe fn __emplace_unique_8bc3(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_i32_ref_7cb02,
        __args_3: *mut tuple,
    ) -> pair_2f4e {
        __try_key_extraction_i32_Lambda_a73c(
            __tree_8493___emplace_unique_8bc3_Lambda_1078 { this_: this },
            __tree_8493___emplace_unique_8bc3_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_7fba {
    #[inline]
    pub unsafe fn __emplace_unique_eb7f(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_i32_ref_42602,
        __args_3: *mut tuple,
    ) -> pair_cb39 {
        __try_key_extraction_i32_Lambda_3683(
            __tree_7fba___emplace_unique_eb7f_Lambda_1078 { this_: this },
            __tree_7fba___emplace_unique_eb7f_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_7745 {
    #[inline]
    pub unsafe fn __emplace_unique_b071(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_i32_ref_42602,
        __args_3: *mut tuple,
    ) -> pair_00ad {
        __try_key_extraction_i32_Lambda_71fa(
            __tree_7745___emplace_unique_b071_Lambda_1078 { this_: this },
            __tree_7745___emplace_unique_b071_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_9e4a {
    #[inline]
    pub unsafe fn __emplace_unique_string_1af0(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
    ) -> pair_85a7 {
        __try_key_extraction_string_Lambda_1f4e(
            __tree_9e4a___emplace_unique_string_1af0_Lambda_1078 { this_: this },
            __tree_9e4a___emplace_unique_string_1af0_Lambda_1090 { this_: this },
            __args,
            __args_2,
        )
    }
}

impl __tree_3565 {
    #[inline]
    pub unsafe fn __emplace_unique_1513(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_vector_u16_ref_1bb5f,
        __args_3: *mut tuple,
    ) -> pair_e2a8 {
        __try_key_extraction_vector_u16_2fe4(
            __tree_3565___emplace_unique_1513_Lambda_1078 { this_: this },
            __tree_3565___emplace_unique_1513_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn __emplace_unique_5f6a(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_vector_u16_ref_0ae57,
        __args_3: *mut tuple,
    ) -> pair_e2a8 {
        __try_key_extraction_vector_u16_f2c8(
            __tree_3565___emplace_unique_5f6a_Lambda_1078 { this_: this },
            __tree_3565___emplace_unique_5f6a_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_9d5c {
    #[inline]
    pub unsafe fn __emplace_unique_24f8(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_WasmOpcode_ref,
        __args_3: *mut tuple,
    ) -> pair_def4 {
        __try_key_extraction_WasmOpcode_089f(
            __tree_9d5c___emplace_unique_24f8_Lambda_1078 { this_: this },
            __tree_9d5c___emplace_unique_24f8_Lambda_1090 { this_: this },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl __tree_Expectation_Less_709c {
    #[inline]
    pub unsafe fn __emplace_unique_Expectation_ref(this: *mut Self, __args: *const Expectation) -> pair_19c7 {
        __try_key_extraction_Expectation_f834(
            __tree_Expectation_Less_709c___emplace_unique_Expectation_ref_Lambda_1078 { this_: this },
            __tree_Expectation_Less_709c___emplace_unique_Expectation_ref_Lambda_1090 { this_: this },
            __args,
        )
    }
}

impl __tree_518b {
    #[inline]
    pub unsafe fn __emplace_unique_4061(this: *mut Self, __args: *const *mut UntypedFunctionMockerBase) -> pair_abad {
        __try_key_extraction_e48d(
            __tree_518b___emplace_unique_4061_Lambda_1078 { this_: this },
            __tree_518b___emplace_unique_4061_Lambda_1090 { this_: this },
            __args,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_9e4a___emplace_unique_string_1af0_Lambda_1078 {
    pub this_: *mut __tree_9e4a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_9d5c___emplace_unique_24f8_Lambda_1078 {
    pub this_: *mut __tree_9d5c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_3565___emplace_unique_1513_Lambda_1078 {
    pub this_: *mut __tree_3565,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_3565___emplace_unique_5f6a_Lambda_1078 {
    pub this_: *mut __tree_3565,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_7745___emplace_unique_b071_Lambda_1078 {
    pub this_: *mut __tree_7745,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_7fba___emplace_unique_eb7f_Lambda_1078 {
    pub this_: *mut __tree_7fba,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_Expectation_Less_709c___emplace_unique_Expectation_ref_Lambda_1078 {
    pub this_: *mut __tree_Expectation_Less_709c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_8493___emplace_unique_8bc3_Lambda_1078 {
    pub this_: *mut __tree_8493,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_518b___emplace_unique_4061_Lambda_1078 {
    pub this_: *mut __tree_518b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_0d79___emplace_unique_d44a_Lambda_1078 {
    pub this_: *mut __tree_0d79,
}

impl __tree_0d79___emplace_unique_d44a_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *const rt::c_void,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_void_ptr_ref,
        __args2_4: *mut tuple,
    ) -> pair_b14a {
        let mut parts = __tree_0d79::__find_equal_const_void_ptr((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_d371(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_0d79::__construct_node_35fa((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_0d79::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_d3b5(unique_ptr_141e::get(&raw const h)),
            );
            r = unique_ptr_141e::release(&raw mut h);
            inserted = true;
        }
        pair_b14a::new_0789(__tree_iterator_1379::new(r), inserted)
    }
}

impl __tree_8493___emplace_unique_8bc3_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const i32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_i32_ref_7cb02,
        __args2_4: *mut tuple,
    ) -> pair_2f4e {
        let mut parts = __tree_8493::__find_equal_i32((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_cb77(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_8493::__construct_node_cee4((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_8493::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_d1ef(unique_ptr_c0bd::get(&raw const h)),
            );
            r = unique_ptr_c0bd::release(&raw mut h);
            inserted = true;
        }
        pair_2f4e::new_3b2a(__tree_iterator_70c9::new(r), inserted)
    }
}

impl __tree_7fba___emplace_unique_eb7f_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const i32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_i32_ref_42602,
        __args2_4: *mut tuple,
    ) -> pair_cb39 {
        let mut parts = __tree_7fba::__find_equal_i32((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_3ffd(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_7fba::__construct_node_6c19((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_7fba::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_543f(unique_ptr_0368::get(&raw const h)),
            );
            r = unique_ptr_0368::release(&raw mut h);
            inserted = true;
        }
        pair_cb39::new_45c1(__tree_iterator_b0dc::new(r), inserted)
    }
}

impl __tree_7745___emplace_unique_b071_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const i32,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_i32_ref_42602,
        __args2_4: *mut tuple,
    ) -> pair_00ad {
        let mut parts = __tree_7745::__find_equal_i32((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_2568(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_7745::__construct_node_c35f((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_7745::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_e28d(unique_ptr_32a6::get(&raw const h)),
            );
            r = unique_ptr_32a6::release(&raw mut h);
            inserted = true;
        }
        pair_00ad::new_25e4(__tree_iterator_8063::new(r), inserted)
    }
}

impl __tree_9e4a___emplace_unique_string_1af0_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const string,
        __args2: *mut string,
        __args2_3: *mut TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
    ) -> pair_85a7 {
        let mut parts = __tree_9e4a::__find_equal_string((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_59b5(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_9e4a::__construct_node_string_4fa8((*this).this_, __args2, __args2_3);
            let ___h = rt::guard(&raw mut h);
            __tree_9e4a::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_38a3(unique_ptr_1b56::get(&raw const h)),
            );
            r = unique_ptr_1b56::release(&raw mut h);
            inserted = true;
        }
        pair_85a7::new_4890(__tree_iterator_eaa4::new(r), inserted)
    }
}

impl __tree_3565___emplace_unique_1513_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const __Cr_vector_u16_afb8d,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_vector_u16_ref_1bb5f,
        __args2_4: *mut tuple,
    ) -> pair_e2a8 {
        let mut parts = __tree_3565::__find_equal_vector_u16((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_f91d(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_3565::__construct_node_bb10((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_3565::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_39f3(unique_ptr_abc7::get(&raw const h)),
            );
            r = unique_ptr_abc7::release(&raw mut h);
            inserted = true;
        }
        pair_e2a8::new_5a25(__tree_iterator_3d2c::new(r), inserted)
    }
}

impl __tree_3565___emplace_unique_5f6a_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const __Cr_vector_u16_afb8d,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut __Cr_tuple_vector_u16_ref_0ae57,
        __args2_4: *mut tuple,
    ) -> pair_e2a8 {
        let mut parts = __tree_3565::__find_equal_vector_u16((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_f91d(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_3565::__construct_node_ffa4((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_3565::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_39f3(unique_ptr_abc7::get(&raw const h)),
            );
            r = unique_ptr_abc7::release(&raw mut h);
            inserted = true;
        }
        pair_e2a8::new_5a25(__tree_iterator_3d2c::new(r), inserted)
    }
}

impl __tree_9d5c___emplace_unique_24f8_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const WasmOpcode,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple_WasmOpcode_ref,
        __args2_4: *mut tuple,
    ) -> pair_def4 {
        let mut parts = __tree_9d5c::__find_equal_WasmOpcode((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_0375(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_9d5c::__construct_node_ab2e((*this).this_, __args2, __args2_3, __args2_4);
            let ___h = rt::guard(&raw mut h);
            __tree_9d5c::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_0f17(unique_ptr_2de0::get(&raw const h)),
            );
            r = unique_ptr_2de0::release(&raw mut h);
            inserted = true;
        }
        pair_def4::new_fab5(__tree_iterator_c4b4::new(r), inserted)
    }
}

impl __tree_Expectation_Less_709c___emplace_unique_Expectation_ref_Lambda_1078 {
    #[inline]
    pub unsafe fn call(this: *const Self, __key: *const Expectation, __args2: *const Expectation) -> pair_19c7 {
        let mut parts = __tree_Expectation_Less_709c::__find_equal_Expectation((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_9d74(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_Expectation_Less_709c::__construct_node_Expectation_ref((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_Expectation_Less_709c::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_bc98(unique_ptr_53e9::get(&raw const h)),
            );
            r = unique_ptr_53e9::release(&raw mut h);
            inserted = true;
        }
        pair_19c7::new_c9cb(__tree_iterator_Expectation_3c19::new(r), inserted)
    }
}

impl __tree_518b___emplace_unique_4061_Lambda_1078 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const *mut UntypedFunctionMockerBase,
        __args2: *const *mut UntypedFunctionMockerBase,
    ) -> pair_abad {
        let mut parts = __tree_518b::__find_equal_UntypedFunctionMockerBase_ptr((*this).this_, __key);
        let parent: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let child: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        let mut r = __static_fancy_pointer_cast_bd3b(*child);
        let mut inserted: bool = false;
        if (*child).is_null() {
            let mut h = __tree_518b::__construct_node_ce3b((*this).this_, __args2);
            let ___h = rt::guard(&raw mut h);
            __tree_518b::__insert_node_at(
                (*this).this_,
                *parent,
                child,
                __static_fancy_pointer_cast_a163(unique_ptr_e074::get(&raw const h)),
            );
            r = unique_ptr_e074::release(&raw mut h);
            inserted = true;
        }
        pair_abad::new_359f(__tree_iterator_dac7::new(r), inserted)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_9e4a___emplace_unique_string_1af0_Lambda_1090 {
    pub this_: *mut __tree_9e4a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_9d5c___emplace_unique_24f8_Lambda_1090 {
    pub this_: *mut __tree_9d5c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_3565___emplace_unique_1513_Lambda_1090 {
    pub this_: *mut __tree_3565,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_3565___emplace_unique_5f6a_Lambda_1090 {
    pub this_: *mut __tree_3565,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_7745___emplace_unique_b071_Lambda_1090 {
    pub this_: *mut __tree_7745,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_7fba___emplace_unique_eb7f_Lambda_1090 {
    pub this_: *mut __tree_7fba,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_Expectation_Less_709c___emplace_unique_Expectation_ref_Lambda_1090 {
    pub this_: *mut __tree_Expectation_Less_709c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_8493___emplace_unique_8bc3_Lambda_1090 {
    pub this_: *mut __tree_8493,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_518b___emplace_unique_4061_Lambda_1090 {
    pub this_: *mut __tree_518b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_0d79___emplace_unique_d44a_Lambda_1090 {
    pub this_: *mut __tree_0d79,
}

impl __tree_8493 {
    #[inline]
    pub unsafe fn find_i32(this: *mut Self, __key: *const i32) -> __tree_iterator_70c9 {
        let mut parts = Self::__find_equal_i32(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_70c9::new(__static_fancy_pointer_cast_cb77(*match_))
    }
}

impl __tree_7fba {
    #[inline]
    pub unsafe fn find_i32(this: *mut Self, __key: *const i32) -> __tree_iterator_b0dc {
        let mut parts = Self::__find_equal_i32(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_b0dc::new(__static_fancy_pointer_cast_3ffd(*match_))
    }
}

impl __tree_9e4a {
    #[inline]
    pub unsafe fn find_string(this: *mut Self, __key: *const string) -> __tree_iterator_eaa4 {
        let mut parts = Self::__find_equal_string(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_eaa4::new(__static_fancy_pointer_cast_59b5(*match_))
    }
}

impl __tree_6eee {
    #[inline]
    pub unsafe fn find_string(this: *mut Self, __key: *const string) -> __tree_iterator_846b {
        let mut parts = Self::__Cr___find_equal_string_string_ref_1944_2dc97(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_846b::__Cr_new___tree_node_2ade_ptr_62190(__static_fancy_pointer_cast_29b7(*match_))
    }
}

impl __tree_3565 {
    #[inline]
    pub unsafe fn find_vector_u16(this: *mut Self, __key: *const __Cr_vector_u16_afb8d) -> __tree_iterator_3d2c {
        let mut parts = Self::__find_equal_vector_u16(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_3d2c::new(__static_fancy_pointer_cast_f91d(*match_))
    }
}

impl __tree_518b {
    #[inline]
    pub unsafe fn find_UntypedFunctionMockerBase_ptr(
        this: *mut Self,
        __key: *const *mut UntypedFunctionMockerBase,
    ) -> __tree_iterator_dac7 {
        let mut parts = Self::__find_equal_UntypedFunctionMockerBase_ptr(this, __key);
        let dummy: *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr = get_0_8344(&raw mut parts);
        let match_: *mut *mut __tree_node_base_void_ptr = get_1_a892(&raw mut parts);
        if (*match_).is_null() {
            return Self::end(this);
        }
        __tree_iterator_dac7::new(__static_fancy_pointer_cast_bd3b(*match_))
    }
}

impl __tree_0d79 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_ae30) {
        __tree_0d79___tree_deleter::call(&mut __tree_0d79___tree_deleter::new(this as *mut allocator_3366), __nd);
    }
}

impl __tree_8493 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_1b90) {
        __tree_8493___tree_deleter::call(&mut __tree_8493___tree_deleter::new(this as *mut allocator_a564), __nd);
    }
}

impl __tree_7fba {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_505a) {
        __tree_7fba___tree_deleter::call(&mut __tree_7fba___tree_deleter::new(this as *mut allocator_a902), __nd);
    }
}

impl __tree_7745 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node___value_type_i32_u32_void_ptr) {
        __tree_7745___tree_deleter::call(&mut __tree_7745___tree_deleter::new(this as *mut allocator_8e76), __nd);
    }
}

impl __tree_9e4a {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_050a) {
        __tree_9e4a___tree_deleter::call(&mut __tree_9e4a___tree_deleter::new(this as *mut allocator_6714), __nd);
    }
}

impl __tree_3565 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_6795) {
        __tree_3565___tree_deleter::call(&mut __tree_3565___tree_deleter::new(this as *mut allocator_ce09), __nd);
    }
}

impl __tree_9d5c {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_4bde) {
        __tree_9d5c___tree_deleter::call(&mut __tree_9d5c___tree_deleter::new(this as *mut allocator_357c), __nd);
    }
}

impl __tree_Expectation_Less_709c {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_Expectation_void_ptr) {
        __tree_Expectation_Less_709c___tree_deleter::call(
            &mut __tree_Expectation_Less_709c___tree_deleter::new(
                this as *mut allocator___tree_node_Expectation_void_ptr,
            ),
            __nd,
        );
    }
}

impl __tree_518b {
    #[inline]
    pub unsafe fn destroy(this: *mut Self, __nd: *mut __tree_node_a95f) {
        __tree_518b___tree_deleter::call(&mut __tree_518b___tree_deleter::new(this as *mut allocator_1d31), __nd);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_0d79___tree_deleter {
    pub __alloc_: *mut allocator_3366,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_8493___tree_deleter {
    pub __alloc_: *mut allocator_a564,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_7fba___tree_deleter {
    pub __alloc_: *mut allocator_a902,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_7745___tree_deleter {
    pub __alloc_: *mut allocator_8e76,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_9e4a___tree_deleter {
    pub __alloc_: *mut allocator_6714,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_3565___tree_deleter {
    pub __alloc_: *mut allocator_ce09,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_9d5c___tree_deleter {
    pub __alloc_: *mut allocator_357c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_Expectation_Less_709c___tree_deleter {
    pub __alloc_: *mut allocator___tree_node_Expectation_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_518b___tree_deleter {
    pub __alloc_: *mut allocator_1d31,
}

impl __tree_0d79___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_3366) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_8493___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_a564) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_7fba___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_a902) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_7745___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_8e76) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_9e4a___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_6714) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_3565___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_ce09) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_9d5c___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_357c) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_Expectation_Less_709c___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator___tree_node_Expectation_void_ptr) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_518b___tree_deleter {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_1d31) -> Self { Self { __alloc_: __alloc } }
}

impl __tree_0d79___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_ae30) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_d371((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_c5f1::destroy_58ea(*(*this).__alloc_, __tree_node_ae30::__get_value(__ptr));
        allocator_traits_c5f1::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_d371(right));
    }
}

impl __tree_8493___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_1b90) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_cb77((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_1ee9::destroy_ae03(*(*this).__alloc_, __tree_node_1b90::__get_value(__ptr));
        allocator_traits_1ee9::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_cb77(right));
    }
}

impl __tree_7fba___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_505a) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_3ffd((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_fee0::destroy_e4e8(*(*this).__alloc_, __tree_node_505a::__get_value(__ptr));
        allocator_traits_fee0::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_3ffd(right));
    }
}

impl __tree_7745___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node___value_type_i32_u32_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_2568((*__ptr).base.__left_));
        let right = (*__ptr).__right_;
        allocator_traits_7bf8::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_2568(right));
    }
}

impl __tree_9e4a___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_050a) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_59b5((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_19bc::destroy_3169(*(*this).__alloc_, __tree_node_050a::__get_value(__ptr));
        allocator_traits_19bc::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_59b5(right));
    }
}

impl __tree_3565___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_6795) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_f91d((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_2794::destroy_1c1c(*(*this).__alloc_, __tree_node_6795::__get_value(__ptr));
        allocator_traits_2794::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_f91d(right));
    }
}

impl __tree_9d5c___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_4bde) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_0375((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_4a70::destroy_9af5(*(*this).__alloc_, __tree_node_4bde::__get_value(__ptr));
        allocator_traits_4a70::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_0375(right));
    }
}

impl __tree_Expectation_Less_709c___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_Expectation_void_ptr) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_9d74((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_4285::destroy_Expectation_0(
            *(*this).__alloc_,
            __tree_node_Expectation_void_ptr::__get_value(__ptr),
        );
        allocator_traits_4285::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_9d74(right));
    }
}

impl __tree_518b___tree_deleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, __ptr: *mut __tree_node_a95f) {
        if __ptr.is_null() {
            return;
        }
        Self::call(this, __static_fancy_pointer_cast_bd3b((*__ptr).base.base.__left_));
        let right = (*__ptr).base.__right_;
        allocator_traits_4d0f::deallocate((*this).__alloc_, __ptr, 1);
        Self::call(this, __static_fancy_pointer_cast_bd3b(right));
    }
}

impl __tree_32b9 {
    // This copy construction will always produce a correct red-black-tree assuming the incoming tree is correct, since we
    // copy the exact structure 1:1. Since this is for copy construction _only_ we know that we get a correct tree. If we
    // didn't get a correct tree, the invariants of __tree are broken and we have a much bigger problem than an improperly
    // balanced tree.
    #[inline]
    pub unsafe fn __construct_from_tree_Lambda(
        this: *mut Self,
        __src: *mut __tree_node___value_type_u32_u32_void_ptr,
        __construct: __tree_32b9___copy_construct_tree_Lambda,
    ) -> *mut __tree_node___value_type_u32_u32_void_ptr {
        if __src.is_null() {
            return std::ptr::null_mut::<__tree_node___value_type_u32_u32_void_ptr>();
        }
        let mut new_node = __tree_32b9___copy_construct_tree_Lambda::call(
            &raw const __construct,
            __tree_node___value_type_u32_u32_void_ptr::__get_value(__src),
        );
        let ___new_node = rt::guard(&raw mut new_node);
        let mut left = unique_ptr_179b::new___tree_deleter_0(
            Self::__construct_from_tree_Lambda(
                this,
                __static_fancy_pointer_cast_c002((*__src).base.__left_),
                __construct,
            ),
            __tree_32b9___tree_deleter::new(this as *mut allocator_cae8),
        );
        let ___left = rt::guard(&raw mut left);
        let right =
            Self::__construct_from_tree_Lambda(this, __static_fancy_pointer_cast_c002((*__src).__right_), __construct);
        let new_node_ptr = __Cr_unique_ptr_8323_18323::release(&raw mut new_node);
        (*new_node_ptr).__is_black_ = (*__src).__is_black_;
        (*new_node_ptr).base.__left_ = __static_fancy_pointer_cast_58f7(unique_ptr_179b::release(&raw mut left));
        (*new_node_ptr).__right_ = __static_fancy_pointer_cast_58f7(right);
        if !(*new_node_ptr).base.__left_.is_null() {
            (*(*new_node_ptr).base.__left_).__parent_ = __static_fancy_pointer_cast_6b8d(new_node_ptr);
        }
        if !(*new_node_ptr).__right_.is_null() {
            (*(*new_node_ptr).__right_).__parent_ = __static_fancy_pointer_cast_6b8d(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __copy_construct_tree(
        this: *mut Self,
        __src: *mut __tree_node___value_type_u32_u32_void_ptr,
    ) -> *mut __tree_node___value_type_u32_u32_void_ptr {
        Self::__construct_from_tree_Lambda(this, __src, __tree_32b9___copy_construct_tree_Lambda { this_: this })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tree_32b9___copy_construct_tree_Lambda {
    pub this_: *mut __tree_32b9,
}

impl __tree_32b9___copy_construct_tree_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, __val: *const pair_const_u32_u32) -> __Cr_unique_ptr_8323_18323 {
        __tree_32b9::__construct_node_pair_const_u32_u32_ref((*this).this_, __val)
    }
}

impl __tree_32b9 {
    pub unsafe fn ctor(this: *mut Self, __t: *const Self) {
        (*this).__begin_node_ = Self::__end_node(this);
        (*this).__end_node_ = __tree_end_node___tree_node_base_void_ptr_ptr::__Cr_new_292ee();
        _ = allocator_traits_6868::select_on_container_copy_construction_0121(*Self::__node_alloc_const(__t));
        (*this).__size_ = 0;
        _ = *Self::value_comp_const(__t);
        if Self::size(__t) == 0 {
            return;
        }
        *Self::__root_ptr(this) =
            __static_fancy_pointer_cast_58f7(Self::__copy_construct_tree(this, Self::__root(__t)));
        (*Self::__root(this)).__parent_ = Self::__end_node(this);
        (*this).__begin_node_ = __static_fancy_pointer_cast_b863(__tree_min___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
        ));
        (*this).__size_ = Self::size(__t);
    }
}

impl __tree_8493 {
    pub unsafe fn clear(this: *mut Self) {
        Self::destroy(this, Self::__root(this));
        (*this).__size_ = 0;
        (*this).__begin_node_ = Self::__end_node(this);
        (*Self::__end_node(this)).__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
    }
}

impl __tree_0d79 {
    pub unsafe fn __find_equal_const_void_ptr(this: *mut Self, __v: *const *const rt::c_void) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_const_void_ptr_3dec(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_7303::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_7303::call(&raw const comp, __v, __tree_node_ae30::__get_value(nd));
            if __lazy_compare_result_less_f322::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_d738(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_d371((*nd).base.base.__left_);
            } else if __lazy_compare_result_less_f322::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_d738(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_d371((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_d738(nd), node_ptr);
            }
        }
    }
}

impl __tree_8493 {
    pub unsafe fn __find_equal_i32(this: *mut Self, __v: *const i32) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_i32_96f6(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_b5c0::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_b5c0::call(&raw const comp, *__v, __tree_node_1b90::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_c1f4(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_cb77((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_c1f4(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_cb77((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_c1f4(nd), node_ptr);
            }
        }
    }
}

impl __tree_7fba {
    pub unsafe fn __find_equal_i32(this: *mut Self, __v: *const i32) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_i32_28eb(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_bf2b::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_bf2b::call(&raw const comp, *__v, __tree_node_505a::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_0abb(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_3ffd((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_0abb(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_3ffd((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_0abb(nd), node_ptr);
            }
        }
    }
}

impl __tree_7745 {
    pub unsafe fn __find_equal_i32(this: *mut Self, __v: *const i32) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_i32_5aac(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_cedc::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_cedc::call(
                &raw const comp,
                *__v,
                *__tree_node___value_type_i32_u32_void_ptr::__get_value(nd),
            );
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_9f04(nd), &raw mut (*nd).base.__left_);
                }
                node_ptr = &raw mut (*nd).base.__left_;
                nd = __static_fancy_pointer_cast_2568((*nd).base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_9f04(nd), &raw mut (*nd).__right_);
                }
                node_ptr = &raw mut (*nd).__right_;
                nd = __static_fancy_pointer_cast_2568((*nd).__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_9f04(nd), node_ptr);
            }
        }
    }
}

impl __tree_9e4a {
    pub unsafe fn __find_equal_string(this: *mut Self, __v: *const string) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_string_9121(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_f1a0::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_f1a0::call(&raw const comp, __v, __tree_node_050a::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_6502(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_59b5((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_6502(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_59b5((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_6502(nd), node_ptr);
            }
        }
    }
}

impl __tree_3565 {
    pub unsafe fn __find_equal_vector_u16(this: *mut Self, __v: *const __Cr_vector_u16_afb8d) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_vector_u16_1ab5(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_b287::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_b287::call(&raw const comp, __v, __tree_node_6795::__get_value(nd));
            if comp_res.__Cr___less_const_c2864() {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_8bd1(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_f91d((*nd).base.base.__left_);
            } else if comp_res.__Cr___greater_const_16437() {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_8bd1(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_f91d((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_8bd1(nd), node_ptr);
            }
        }
    }
}

impl __tree_9d5c {
    pub unsafe fn __find_equal_WasmOpcode(this: *mut Self, __v: *const WasmOpcode) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_WasmOpcode_5b14(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_6e73::new(&raw const transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_6e73::call(&raw const comp, __v, __tree_node_4bde::__get_value(nd));
            if __lazy_compare_result_less_WasmOpcode_WasmOpcode::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_6962(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_0375((*nd).base.base.__left_);
            } else if __lazy_compare_result_less_WasmOpcode_WasmOpcode::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_6962(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_0375((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_6962(nd), node_ptr);
            }
        }
    }
}

impl __tree_Expectation_Less_709c {
    pub unsafe fn __find_equal_Expectation(this: *mut Self, __v: *const Expectation) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent: *mut Expectation_Less = __as_transparent_Expectation_Less_0(Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_Less_Expectation_Expectation::new(transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_Less_Expectation_Expectation::call(
                &raw const comp,
                __v,
                __tree_node_Expectation_void_ptr::__get_value(nd),
            );
            if __lazy_compare_result_Less_Expectation_Expectation::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_956c(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_9d74((*nd).base.base.__left_);
            } else if __lazy_compare_result_Less_Expectation_Expectation::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_956c(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_9d74((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_956c(nd), node_ptr);
            }
        }
    }
}

impl __tree_518b {
    pub unsafe fn __find_equal_UntypedFunctionMockerBase_ptr(
        this: *mut Self,
        __v: *const *mut UntypedFunctionMockerBase,
    ) -> pair_552f {
        let mut nd = Self::__root(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair_552f::new_3fdd(end, &raw mut (*end).__left_);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent_28c2(*Self::value_comp(this));
        let comp = __lazy_synth_three_way_comparator_less_3c24::new(&raw const transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator_less_3c24::call(
                &raw const comp,
                __v,
                __tree_node_a95f::__get_value(nd),
            );
            if __lazy_compare_result_less_9560::__less(&raw const comp_res) {
                if (*nd).base.base.__left_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_ba81(nd), &raw mut (*nd).base.base.__left_);
                }
                node_ptr = &raw mut (*nd).base.base.__left_;
                nd = __static_fancy_pointer_cast_bd3b((*nd).base.base.__left_);
            } else if __lazy_compare_result_less_9560::__greater(&raw const comp_res) {
                if (*nd).base.__right_.is_null() {
                    return pair_552f::new_4c1f(__static_fancy_pointer_cast_ba81(nd), &raw mut (*nd).base.__right_);
                }
                node_ptr = &raw mut (*nd).base.__right_;
                nd = __static_fancy_pointer_cast_bd3b((*nd).base.__right_);
            } else {
                return pair_552f::new_4c1f(__static_fancy_pointer_cast_ba81(nd), node_ptr);
            }
        }
    }
}

impl __tree_0d79 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_8493 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_7fba {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_7745 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_9e4a {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_3565 {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_9d5c {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_Expectation_Less_709c {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_518b {
    pub unsafe fn __insert_node_at(
        this: *mut Self,
        __parent: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __child: *mut *mut __tree_node_base_void_ptr,
        __new_node: *mut __tree_node_base_void_ptr,
    ) {
        (*__new_node).base.__left_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__right_ = std::ptr::null_mut::<__tree_node_base_void_ptr>();
        (*__new_node).__parent_ = __parent;
        // __new_node->__is_black_ is initialized in __tree_balance_after_insert
        *__child = __new_node;
        if !(*(*this).__begin_node_).__left_.is_null() {
            (*this).__begin_node_ = __static_fancy_pointer_cast_b863((*(*this).__begin_node_).__left_);
        }
        __tree_balance_after_insert___tree_node_base_void_ptr_ptr((*Self::__end_node(this)).__left_, *__child);
        (*this).__size_ = (*this).__size_.wrapping_add(1);
    }
}

impl __tree_0d79 {
    pub unsafe fn __construct_node_35fa(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_void_ptr_ref,
        __args_3: *mut tuple,
    ) -> unique_ptr_141e {
        let na: *mut allocator_3366 = Self::__node_alloc(this);
        let mut h = unique_ptr_141e::new_1b73(
            allocator_traits_c5f1::allocate(na, 1),
            __tree_node_destructor_26e6::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_4f2b(unique_ptr_141e::op_deref_0b94(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_141e::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_8493 {
    pub unsafe fn __construct_node_cee4(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_i32_ref_7cb02,
        __args_3: *mut tuple,
    ) -> unique_ptr_c0bd {
        let na: *mut allocator_a564 = Self::__node_alloc(this);
        let mut h = unique_ptr_c0bd::new_ad58(
            allocator_traits_1ee9::allocate(na, 1),
            __tree_node_destructor_79b2::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_bdf2(unique_ptr_c0bd::op_deref_6637(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_c0bd::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_7fba {
    pub unsafe fn __construct_node_6c19(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_i32_ref_42602,
        __args_3: *mut tuple,
    ) -> unique_ptr_0368 {
        let na: *mut allocator_a902 = Self::__node_alloc(this);
        let mut h = unique_ptr_0368::new_f0bd(
            allocator_traits_fee0::allocate(na, 1),
            __tree_node_destructor_a6ea::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_478a(unique_ptr_0368::op_deref_340e(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_0368::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_7745 {
    pub unsafe fn __construct_node_c35f(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_i32_ref_42602,
        __args_3: *mut tuple,
    ) -> unique_ptr_32a6 {
        let na: *mut allocator_8e76 = Self::__node_alloc(this);
        let mut h = unique_ptr_32a6::new_e931(
            allocator_traits_7bf8::allocate(na, 1),
            __tree_node_destructor_d1c4::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_cf1b(unique_ptr_32a6::op_deref_77ce(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_32a6::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_9e4a {
    pub unsafe fn __construct_node_string_4fa8(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
    ) -> unique_ptr_1b56 {
        let na: *mut allocator_6714 = Self::__node_alloc(this);
        let mut h = unique_ptr_1b56::new_75ce(
            allocator_traits_19bc::allocate(na, 1),
            __tree_node_destructor_f62f::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_7ef4(unique_ptr_1b56::op_deref_244f(&raw const h), *na, __args, __args_2);
        (*unique_ptr_1b56::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_3565 {
    pub unsafe fn __construct_node_bb10(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_vector_u16_ref_1bb5f,
        __args_3: *mut tuple,
    ) -> unique_ptr_abc7 {
        let na: *mut allocator_ce09 = Self::__node_alloc(this);
        let mut h = unique_ptr_abc7::new_f775(
            allocator_traits_2794::allocate(na, 1),
            __tree_node_destructor_593a::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_0f9b(unique_ptr_abc7::op_deref_5913(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_abc7::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }

    pub unsafe fn __construct_node_ffa4(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut __Cr_tuple_vector_u16_ref_0ae57,
        __args_3: *mut tuple,
    ) -> unique_ptr_abc7 {
        let na: *mut allocator_ce09 = Self::__node_alloc(this);
        let mut h = unique_ptr_abc7::new_f775(
            allocator_traits_2794::allocate(na, 1),
            __tree_node_destructor_593a::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_c1a2(unique_ptr_abc7::op_deref_5913(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_abc7::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_32b9 {
    pub unsafe fn __construct_node_pair_const_u32_u32_ref(
        this: *mut Self,
        __args: *const pair_const_u32_u32,
    ) -> __Cr_unique_ptr_8323_18323 {
        let na: *mut allocator_cae8 = Self::__node_alloc(this);
        let mut h = __Cr_unique_ptr_8323_18323::new_cb1f(
            allocator_traits_6868::allocate(na, 1),
            __tree_node_destructor_2c43::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_2ca5(__Cr_unique_ptr_8323_18323::op_deref_3f6e(&raw const h), *na, *__args);
        (*__Cr_unique_ptr_8323_18323::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_9d5c {
    pub unsafe fn __construct_node_ab2e(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_WasmOpcode_ref,
        __args_3: *mut tuple,
    ) -> unique_ptr_2de0 {
        let na: *mut allocator_357c = Self::__node_alloc(this);
        let mut h = unique_ptr_2de0::new_cd6e(
            allocator_traits_4a70::allocate(na, 1),
            __tree_node_destructor_2d27::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_5235(unique_ptr_2de0::op_deref_e393(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_2de0::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_Expectation_Less_709c {
    pub unsafe fn __construct_node_Expectation_ref(this: *mut Self, __args: *const Expectation) -> unique_ptr_53e9 {
        let na: *mut allocator___tree_node_Expectation_void_ptr = Self::__node_alloc(this);
        let mut h = unique_ptr_53e9::new_633f(
            allocator_traits_4285::allocate(na, 1),
            __tree_node_destructor_f4a5::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_f9f1(unique_ptr_53e9::op_deref_5ebc(&raw const h), *na, __args);
        (*unique_ptr_53e9::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_518b {
    pub unsafe fn __construct_node_ce3b(
        this: *mut Self,
        __args: *const *mut UntypedFunctionMockerBase,
    ) -> unique_ptr_e074 {
        let na: *mut allocator_1d31 = Self::__node_alloc(this);
        let mut h = unique_ptr_e074::new_0cce(
            allocator_traits_4d0f::allocate(na, 1),
            __tree_node_destructor_223b::new(na, false),
        );
        let ___h = rt::guard(&raw mut h);
        __construct_at_cc8f(unique_ptr_e074::op_deref_edb5(&raw const h), *na, *__args);
        (*unique_ptr_e074::get_deleter(&raw mut h)).__value_constructed = true;
        ___h.forget();
        h
    }
}

impl __tree_0d79 {
    pub unsafe fn __remove_node_pointer(this: *mut Self, __ptr: *mut __tree_node_ae30) -> __tree_iterator_1379 {
        let mut r = __tree_iterator_1379::new(__ptr);
        __tree_iterator_1379::op_inc(&raw mut r);
        if (*this).__begin_node_ == __ptr as *mut __tree_end_node___tree_node_base_void_ptr_ptr {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
            __static_fancy_pointer_cast_d3b5(__ptr),
        );
        r
    }
}

impl __tree_8493 {
    pub unsafe fn __remove_node_pointer(this: *mut Self, __ptr: *mut __tree_node_1b90) -> __tree_iterator_70c9 {
        let mut r = __tree_iterator_70c9::new(__ptr);
        __tree_iterator_70c9::op_inc(&raw mut r);
        if (*this).__begin_node_ == &raw mut (*__ptr).base.base {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
            __static_fancy_pointer_cast_d1ef(__ptr),
        );
        r
    }
}

impl __tree_7fba {
    pub unsafe fn __remove_node_pointer(this: *mut Self, __ptr: *mut __tree_node_505a) -> __tree_iterator_b0dc {
        let mut r = __tree_iterator_b0dc::new(__ptr);
        __tree_iterator_b0dc::op_inc(&raw mut r);
        if (*this).__begin_node_ == &raw mut (*__ptr).base.base {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
            __static_fancy_pointer_cast_543f(__ptr),
        );
        r
    }
}

impl __tree_3565 {
    pub unsafe fn __remove_node_pointer(this: *mut Self, __ptr: *mut __tree_node_6795) -> __tree_iterator_3d2c {
        let mut r = __tree_iterator_3d2c::new(__ptr);
        __tree_iterator_3d2c::op_inc(&raw mut r);
        if (*this).__begin_node_ == &raw mut (*__ptr).base.base {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
            __static_fancy_pointer_cast_39f3(__ptr),
        );
        r
    }
}

impl __tree_518b {
    pub unsafe fn __remove_node_pointer(this: *mut Self, __ptr: *mut __tree_node_a95f) -> __tree_iterator_dac7 {
        let mut r = __tree_iterator_dac7::new(__ptr);
        __tree_iterator_dac7::op_inc(&raw mut r);
        if (*this).__begin_node_ == &raw mut (*__ptr).base.base {
            (*this).__begin_node_ = r.__ptr_;
        }
        (*this).__size_ = (*this).__size_.wrapping_sub(1);
        __tree_remove___tree_node_base_void_ptr_ptr(
            (*Self::__end_node(this)).__left_,
            __static_fancy_pointer_cast_a163(__ptr),
        );
        r
    }
}

impl __tree_0d79 {
    pub unsafe fn erase(this: *mut Self, __p: __tree_const_iterator_1207) -> __tree_iterator_1379 {
        let np = __tree_const_iterator_1207::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut allocator_3366 = Self::__node_alloc(this);
        allocator_traits_c5f1::destroy_58ea(
            *na,
            __tree_const_iterator_1207::op_deref(&raw const __p) as *mut pair_const_void_ptr_MockObjectState,
        );
        allocator_traits_c5f1::deallocate(na, np, 1);
        r
    }
}

impl __tree_8493 {
    pub unsafe fn erase(this: *mut Self, __p: __tree_const_iterator_15a6) -> __tree_iterator_70c9 {
        let np = __tree_const_iterator_15a6::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut allocator_a564 = Self::__node_alloc(this);
        allocator_traits_1ee9::destroy_ae03(
            *na,
            __tree_const_iterator_15a6::op_deref(&raw const __p) as *mut pair_const_i32_deb7,
        );
        allocator_traits_1ee9::deallocate(na, np, 1);
        r
    }
}

impl __tree_7fba {
    pub unsafe fn erase(this: *mut Self, __p: __tree_const_iterator_adaf) -> __tree_iterator_b0dc {
        let np = __tree_const_iterator_adaf::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut allocator_a902 = Self::__node_alloc(this);
        allocator_traits_fee0::destroy_e4e8(
            *na,
            __tree_const_iterator_adaf::op_deref(&raw const __p) as *mut pair_const_i32_vector_Global_Context,
        );
        allocator_traits_fee0::deallocate(na, np, 1);
        r
    }
}

impl __tree_3565 {
    pub unsafe fn erase(this: *mut Self, __p: __tree_const_iterator_6257) -> __tree_iterator_3d2c {
        let np = __tree_const_iterator_6257::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut allocator_ce09 = Self::__node_alloc(this);
        allocator_traits_2794::destroy_1c1c(
            *na,
            __tree_const_iterator_6257::op_deref(&raw const __p) as *mut pair_const_vector_u16_Global_Module,
        );
        allocator_traits_2794::deallocate(na, np, 1);
        r
    }
}

impl __tree_518b {
    pub unsafe fn erase(this: *mut Self, __p: __tree_const_iterator_bcc8) -> __tree_iterator_dac7 {
        let np = __tree_const_iterator_bcc8::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na: *mut allocator_1d31 = Self::__node_alloc(this);
        allocator_traits_4d0f::deallocate(na, np, 1);
        r
    }
}

impl __tree_3565 {
    pub unsafe fn __erase_unique_vector_u16(this: *mut Self, __k: *const __Cr_vector_u16_afb8d) -> usize {
        let i = Self::find_vector_u16(this, __k);
        if op_eq___tree_iterator_3d2c_ref(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, __tree_const_iterator_6257::new(i));
        1
    }
}

impl __tree_518b {
    pub unsafe fn __erase_unique_UntypedFunctionMockerBase_ptr(
        this: *mut Self,
        __k: *const *mut UntypedFunctionMockerBase,
    ) -> usize {
        let i = Self::find_UntypedFunctionMockerBase_ptr(this, __k);
        if op_eq___tree_iterator_dac7_ref(i, Self::end(this)) {
            return 0;
        }
        Self::erase(this, __tree_const_iterator_bcc8::new(i));
        1
    }
}

impl __tree_0d79 {
    pub unsafe fn __count_unique_const_void_ptr(this: *const Self, __k: *const *const rt::c_void) -> usize {
        let mut rt_ = Self::__root(this);
        let comp = __lazy_synth_three_way_comparator_6226::new(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res =
                __lazy_synth_three_way_comparator_6226::call(&raw const comp, __k, __tree_node_ae30::__get_value(rt_));
            if __lazy_compare_result_9e62::__less(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast_d371((*rt_).base.base.__left_);
            } else if __lazy_compare_result_9e62::__greater(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast_d371((*rt_).base.__right_);
            } else {
                return 1;
            }
        }
        0
    }
}
