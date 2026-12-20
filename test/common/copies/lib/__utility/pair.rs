//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::include::v8_inspector::V8URLBreakpoint;
use crate::include::v8_persistent_handle::{Global_Context, Global_Module};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__filesystem::path::path;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, __wrap_iter_string_ptr};
use crate::lib::__utility::integer_sequence::{__integer_sequence_usize, __integer_sequence_usize_0};
use crate::lib::__utility::pair::{__get_pair_0, __get_pair_1, pair_c7ea, pair_const_usize_usize, pair_i32_i32};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__utility::swap::{__Cr_swap_i32_i32_ref_i32_ref_41_ae0a1, swap_u32};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::lib::tuple::{tuple, tuple_usize_ref};
use crate::lib::unordered_map::__hash_map_iterator_6810;
use crate::src::copies::lib::__utility::pair::{pair_6dbd, pair_const_u32_u32, pair_i32_u32, pair_u32_u32};
use crate::src::copies::lib::__vector::vector::__Cr_vector_u16_afb8d;
use crate::src::copies::lib::map::__map_iterator_51cf;
use crate::src::copies::lib::tuple::{
    __Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e, __Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_cb7d2,
    __Cr_get_0_usize_ref_tuple_usize_ref_ref_1086_089b0, __Cr_get_0_usize_ref_tuple_usize_ref_ref_1086_95035,
    __Cr_tuple_i32_ref_42602, __Cr_tuple_i32_ref_7cb02, __Cr_tuple_usize_ref_70780,
};
use crate::src::wasm::wasm_opcodes::WasmOpcode;
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::common::copies::include::cppgc::persistent::BasicPersistent_DevToolsSession_1dd3;
use crate::test_::common::copies::lib::__hash_table::{__hash_iterator_56b9, __hash_iterator_59ea, __hash_iterator_fa63};
use crate::test_::common::copies::lib::__iterator::reverse_iterator::reverse_iterator_TestInfo_ptr_ptr;
use crate::test_::common::copies::lib::__iterator::wrap_iter::__wrap_iter_TestInfo_ptr_ptr;
use crate::test_::common::copies::lib::__tree::{
    __tree_const_iterator_Expectation_9f63, __tree_const_iterator_bcc8, __tree_iterator_1379, __tree_iterator_3d2c,
    __tree_iterator_70c9, __tree_iterator_8063, __tree_iterator_Expectation_3c19, __tree_iterator_b0dc,
    __tree_iterator_c4b4, __tree_iterator_dac7, __tree_iterator_eaa4,
};
use crate::test_::common::copies::lib::__vector::vector::vector_Global_Context;
use crate::test_::common::copies::lib::map::{__map_iterator_87bd, map_i32_u32};
use crate::test_::common::copies::lib::source_location::__Cr_source_location___impl_value_1c18b;
use crate::test_::common::copies::lib::tuple::{
    __Cr_get_0_vector_u16_ref_tuple_vector_u16_ref_ref_1086_0c9bc,
    __Cr_get_0_vector_u16_ref_tuple_vector_u16_ref_ref_1086_c8c01, __Cr_tuple_vector_u16_ref_0ae57,
    __Cr_tuple_vector_u16_ref_1bb5f, get_0_WasmOpcode_ref, get_0_void_ptr_ref, tuple_WasmOpcode_ref,
    tuple_void_ptr_ref,
};
use crate::test_::common::copies::lib::unordered_map::__hash_map_iterator_e161;
use crate::test_::common::copies::lib::variant::variant_WasmValue_PrintSymbol;
use crate::test_::common::copies::src::heap::local_heap::LocalHeap_ExecuteWhileParked_Lambda_Lambda;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::CallReaction;
use crate::third_party::googletest::src::googlemock::src::gmock_spec_builders::MockObjectState;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{TestEventListener, TestInfo, TestSuite};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::EditType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo;
use crate::tools::wasm::module_inspector::InstructionStatistics_Entry;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_i8_ptr_ptr_i8_ptr_ptr {
    pub first: *mut *mut i8,
    pub second: *mut *mut i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_i8_const_i8_ptr {
    pub first: i8,
    pub second: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_i32_deb7 {
    pub first: i32,
    pub second: BasicPersistent_DevToolsSession_1dd3,
}

impl pair_const_i32_deb7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BasicPersistent_DevToolsSession_1dd3::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_i32_vector_Global_Context {
    pub first: i32,
    pub second: vector_Global_Context,
}

impl pair_const_i32_vector_Global_Context {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_Global_Context::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_i32_u32 {
    pub first: i32,
    pub second: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_path_ptr_const_path_ptr {
    pub first: *const path,
    pub second: *const path,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_e6a7 {
    pub first: *const pair_WasmValue_WasmValue,
    pub second: *const pair_WasmValue_WasmValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_TestSuite_ptr {
    pub first: string,
    pub second: *mut TestSuite,
}

impl pair_const_string_TestSuite_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_fc4f {
    pub first: string,
    pub second: TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
}

impl pair_const_string_fc4f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo::dtor(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_e1de {
    pub first: *const variant_WasmValue_PrintSymbol,
    pub second: *const variant_WasmValue_PrintSymbol,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_vector_u16_Global_Module {
    pub first: __Cr_vector_u16_afb8d,
    pub second: Global_Module,
}

impl pair_const_vector_u16_Global_Module {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Global_Module::dtor(&raw mut (*this).second);
        __Cr_vector_u16_afb8d::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_8827 {
    pub first: *const EditType,
    pub second: *const EditType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_usize_CallReaction {
    pub first: usize,
    pub second: CallReaction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_WasmOpcode_map_i32_u32 {
    pub first: WasmOpcode,
    pub second: map_i32_u32,
}

impl pair_const_WasmOpcode_map_i32_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { map_i32_u32::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_WasmOpcode_Entry {
    pub first: WasmOpcode,
    pub second: InstructionStatistics_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_f2ba {
    pub first: *const V8URLBreakpoint,
    pub second: *const V8URLBreakpoint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_void_ptr_MockObjectState {
    pub first: *const rt::c_void,
    pub second: MockObjectState,
}

impl pair_const_void_ptr_MockObjectState {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MockObjectState::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_i32_Lambda_ptr {
    pub first: i32,
    pub second: *mut LocalHeap_ExecuteWhileParked_Lambda_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_8b05 {
    pub first: __hash_iterator_56b9,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_31c7 {
    pub first: __hash_iterator_fa63,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_43f2 {
    pub first: __hash_iterator_59ea,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_a054 {
    pub first: __hash_map_iterator_e161,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_de10 {
    pub first: __map_iterator_87bd,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_1231 {
    pub first: __map_iterator_51cf,
    pub second: __map_iterator_51cf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_fc43 {
    pub first: __tree_const_iterator_Expectation_9f63,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_3e92 {
    pub first: __tree_const_iterator_bcc8,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_b14a {
    pub first: __tree_iterator_1379,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_2f4e {
    pub first: __tree_iterator_70c9,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_cb39 {
    pub first: __tree_iterator_b0dc,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_00ad {
    pub first: __tree_iterator_8063,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_85a7 {
    pub first: __tree_iterator_eaa4,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_e2a8 {
    pub first: __tree_iterator_3d2c,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_def4 {
    pub first: __tree_iterator_c4b4,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_19c7 {
    pub first: __tree_iterator_Expectation_3c19,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_abad {
    pub first: __tree_iterator_dac7,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_a803 {
    pub first: __wrap_iter_string_ptr,
    pub second: __wrap_iter_string_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_502c {
    pub first: __wrap_iter_TestInfo_ptr_ptr,
    pub second: __wrap_iter_TestInfo_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_pair_i32_i32_ptr_bool {
    pub first: *mut pair_i32_i32,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_pair_u32_u32_ptr_bool {
    pub first: *mut pair_u32_u32,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_f138 {
    pub first: reverse_iterator_TestInfo_ptr_ptr,
    pub second: reverse_iterator_TestInfo_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c1a4 {
    pub first: *mut *mut TestEventListener,
    pub second: *mut *mut TestEventListener,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_TestInfo_ptr_ptr_isize {
    pub first: *mut *mut TestInfo,
    pub second: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_TestInfo_ptr_ptr_c009 {
    pub first: *mut *mut TestInfo,
    pub second: *mut *mut TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_0143 {
    pub first: *mut *mut TestSuite,
    pub second: *mut *mut TestSuite,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_ea06 {
    pub first: *mut Global_Context,
    pub second: *mut Global_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Entry_ptr_bool {
    pub first: *mut InstructionStatistics_Entry,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_WasmValue_WasmValue {
    pub first: WasmValue,
    pub second: WasmValue,
}

impl pair_const_string_fc4f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*p1).first);
        TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo::internal_ctor_TypeParameterizedTestSuiteInfo_ref_2f68d(&raw mut (*this).second, &raw const (*p1).second);
    }
}

impl pair_const_string_TestSuite_ptr {
    #[inline]
    pub unsafe fn ctor_d0c5(this: *mut Self, __t1: *const string, __t2: *const *mut TestSuite) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __t1);
        (*this).second = *__t2;
    }
}

impl pair_i32_u32 {
    #[inline]
    pub unsafe fn new_0fc3(__t1: i32, __t2: u32) -> Self { Self { first: __t1, second: __t2 } }
}

impl pair_TestInfo_ptr_ptr_isize {
    #[inline]
    pub unsafe fn new_39ec(__t1: *mut *mut TestInfo, __t2: isize) -> Self { Self { first: __t1, second: __t2 } }
}

impl pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn new_1304(__t1: *const WasmValue, __t2: *const WasmValue) -> Self {
        Self { first: *__t1, second: *__t2 }
    }
}

impl pair_i8_ptr_ptr_i8_ptr_ptr {
    #[inline]
    pub unsafe fn new_i8_ptr_ptr_i8_ptr_ptr_0(__u1: *mut *mut i8, __u2: *mut *mut i8) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_i8_const_i8_ptr {
    #[inline]
    pub unsafe fn new_i8_i8_ptr_ref_0(__u1: i8, __u2: *const i8) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_const_path_ptr_const_path_ptr {
    #[inline]
    pub unsafe fn new_const_path_ptr_const_path_ptr_0(__u1: *const path, __u2: *const path) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_e6a7 {
    #[inline]
    pub unsafe fn new_0ea0(__u1: *const pair_WasmValue_WasmValue, __u2: *const pair_WasmValue_WasmValue) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_const_string_fc4f {
    #[inline]
    pub unsafe fn ctor_string_d851(
        this: *mut Self,
        __u1: *mut string,
        __u2: *mut TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo,
    ) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, __u1);
        TypeParameterizedTestSuiteRegistry_TypeParameterizedTestSuiteInfo::internal_ctor_TypeParameterizedTestSuiteInfo_ref_4cca3(&raw mut (*this).second, __u2);
    }
}

impl pair_e1de {
    #[inline]
    pub unsafe fn new_9a57(
        __u1: *const variant_WasmValue_PrintSymbol,
        __u2: *const variant_WasmValue_PrintSymbol,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_8827 {
    #[inline]
    pub unsafe fn new_a0ae(__u1: *const EditType, __u2: *const EditType) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_const_usize_usize {
    #[inline]
    pub unsafe fn new_usize_usize_0_usize_ref(__u1: usize, __u2: usize) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_f2ba {
    #[inline]
    pub unsafe fn new_c873(__u1: *const V8URLBreakpoint, __u2: *const V8URLBreakpoint) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_i32_Lambda_ptr {
    #[inline]
    pub unsafe fn new_i32_ref_Lambda_ptr_0(__u1: i32, __u2: *mut LocalHeap_ExecuteWhileParked_Lambda_Lambda) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_8b05 {
    #[inline]
    pub unsafe fn new_2360(__u1: __hash_iterator_56b9, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_31c7 {
    #[inline]
    pub unsafe fn new_ac86(__u1: __hash_iterator_fa63, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_43f2 {
    #[inline]
    pub unsafe fn new_7048(__u1: __hash_iterator_59ea, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_1231 {
    #[inline]
    pub unsafe fn new_3746(__u1: __map_iterator_51cf, __u2: __map_iterator_51cf) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_b14a {
    #[inline]
    pub unsafe fn new_0789(__u1: __tree_iterator_1379, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_2f4e {
    #[inline]
    pub unsafe fn new_3b2a(__u1: __tree_iterator_70c9, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_cb39 {
    #[inline]
    pub unsafe fn new_45c1(__u1: __tree_iterator_b0dc, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_00ad {
    #[inline]
    pub unsafe fn new_25e4(__u1: __tree_iterator_8063, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_85a7 {
    #[inline]
    pub unsafe fn new_4890(__u1: __tree_iterator_eaa4, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_e2a8 {
    #[inline]
    pub unsafe fn new_5a25(__u1: __tree_iterator_3d2c, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_def4 {
    #[inline]
    pub unsafe fn new_fab5(__u1: __tree_iterator_c4b4, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_19c7 {
    #[inline]
    pub unsafe fn new_c9cb(__u1: __tree_iterator_Expectation_3c19, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_abad {
    #[inline]
    pub unsafe fn new_359f(__u1: __tree_iterator_dac7, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_6dbd {
    #[inline]
    pub unsafe fn new_f572(__u1: __wrap_iter_const_i8_ptr, __u2: __wrap_iter_const_i8_ptr) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_2492(__u1: __wrap_iter_const_i8_ptr, __u2: __wrap_iter_const_i8_ptr) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_a803 {
    #[inline]
    pub unsafe fn new_a12d(__u1: __wrap_iter_string_ptr, __u2: __wrap_iter_string_ptr) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_502c {
    #[inline]
    pub unsafe fn new_5e7e(__u1: __wrap_iter_TestInfo_ptr_ptr, __u2: __wrap_iter_TestInfo_ptr_ptr) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_f82d(__u1: __wrap_iter_TestInfo_ptr_ptr, __u2: __wrap_iter_TestInfo_ptr_ptr) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_pair_i32_i32_ptr_bool {
    #[inline]
    pub unsafe fn new_pair_i32_i32_ptr_ref_bool_ref_0(__u1: *mut pair_i32_i32, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_pair_u32_u32_ptr_bool {
    #[inline]
    pub unsafe fn new_pair_u32_u32_ptr_ref_bool_ref_0(__u1: *mut pair_u32_u32, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_f138 {
    #[inline]
    pub unsafe fn new_14c7(__u1: reverse_iterator_TestInfo_ptr_ptr, __u2: reverse_iterator_TestInfo_ptr_ptr) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_c1a4 {
    #[inline]
    pub unsafe fn new_8fd9(__u1: *mut *mut TestEventListener, __u2: *mut *mut TestEventListener) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_TestInfo_ptr_ptr_c009 {
    #[inline]
    pub unsafe fn new_TestInfo_ptr_ptr_c91f(__u1: *mut *mut TestInfo, __u2: *mut *mut TestInfo) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_0143 {
    #[inline]
    pub unsafe fn new_93ee(__u1: *mut *mut TestSuite, __u2: *mut *mut TestSuite) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_ea06 {
    #[inline]
    pub unsafe fn new_d3fa(__u1: *mut Global_Context, __u2: *mut Global_Context) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_Entry_ptr_bool {
    #[inline]
    pub unsafe fn new_Entry_ptr_ref_bool_ref_0(__u1: *mut InstructionStatistics_Entry, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn new_WasmValue_WasmValue_0(__u1: *mut WasmValue, __u2: *mut WasmValue) -> Self {
        Self { first: *__u1, second: *__u2 }
    }
}

impl pair_i32_u32 {
    #[inline]
    pub unsafe fn new_i32_i32_0(__p: pair_i32_i32) -> Self { Self { first: __p.first, second: __p.second as u32 } }
}

impl pair_u32_u32 {
    #[inline]
    pub unsafe fn new_const_u32_u32_0(__p: pair_const_u32_u32) -> Self { Self { first: __p.first, second: __p.second } }
}

impl pair_i32_i32 {
    #[inline]
    pub unsafe fn new_i32_u32_0(__p: pair_i32_u32) -> Self { Self { first: __p.first, second: __p.second as i32 } }
}

impl pair_a054 {
    #[inline]
    pub unsafe fn new_587f(__p: pair_8b05) -> Self {
        Self { first: __hash_map_iterator_e161::new(__p.first), second: __p.second }
    }
}

impl pair_de10 {
    #[inline]
    pub unsafe fn new_5466(__p: pair_85a7) -> Self {
        Self { first: __map_iterator_87bd::new(__p.first), second: __p.second }
    }
}

impl pair_fc43 {
    #[inline]
    pub unsafe fn new_cce7(__p: pair_19c7) -> Self {
        Self { first: __tree_const_iterator_Expectation_9f63::new(__p.first), second: __p.second }
    }
}

impl pair_3e92 {
    #[inline]
    pub unsafe fn new_df25(__p: pair_abad) -> Self {
        Self { first: __tree_const_iterator_bcc8::new(__p.first), second: __p.second }
    }
}

impl pair_const_i32_deb7 {
    #[inline]
    pub unsafe fn new_i32_ref(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_i32_ref_7cb02,
        __second_args: tuple,
    ) -> Self {
        Self::new_i32_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_const_i32_vector_Global_Context {
    #[inline]
    pub unsafe fn new_i32_ref(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_i32_ref_42602,
        __second_args: tuple,
    ) -> Self {
        Self::new_i32_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_const_i32_u32 {
    #[inline]
    pub unsafe fn new_i32_ref(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_i32_ref_42602,
        __second_args: tuple,
    ) -> Self {
        Self::new_i32_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_const_vector_u16_Global_Module {
    #[inline]
    pub unsafe fn ctor_vector_u16_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_vector_u16_ref_1bb5f,
        __second_args: tuple,
    ) {
        Self::ctor_vector_u16_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn new_vector_u16_ref(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_vector_u16_ref_0ae57,
        __second_args: tuple,
    ) -> Self {
        Self::new_vector_u16_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_const_usize_CallReaction {
    #[inline]
    pub unsafe fn __Cr_new_usize_ref_piecewise_construct_t_tuple_usize_ref_tuple_213_02594(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_usize_ref,
        __second_args: tuple,
    ) -> Self {
        Self::__Cr_new_usize_ref_0_piecewise_construct_t_tuple_usize_ref_ref_tuple_500a2(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_usize_ref_piecewise_construct_t_tuple_usize_ref_tuple_213_a8fbf(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_usize_ref_70780,
        __second_args: tuple,
    ) -> Self {
        Self::__Cr_new_usize_ref_0_piecewise_construct_t_tuple_usize_ref_ref_tuple_f24f6(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_const_WasmOpcode_map_i32_u32 {
    #[inline]
    pub unsafe fn ctor_WasmOpcode_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_WasmOpcode_ref,
        __second_args: tuple,
    ) {
        Self::ctor_WasmOpcode_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_const_WasmOpcode_Entry {
    #[inline]
    pub unsafe fn new_WasmOpcode_ref(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_WasmOpcode_ref,
        __second_args: tuple,
    ) -> Self {
        Self::new_WasmOpcode_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_const_void_ptr_MockObjectState {
    #[inline]
    pub unsafe fn ctor_void_ptr_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_void_ptr_ref,
        __second_args: tuple,
    ) {
        Self::ctor_void_ptr_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_i32_i32 {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __p: *mut Self) {
        __Cr_swap_i32_i32_ref_i32_ref_41_ae0a1(&raw mut (*this).first, &raw mut (*__p).first);
        __Cr_swap_i32_i32_ref_i32_ref_41_ae0a1(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

impl pair_u32_u32 {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __p: *mut Self) {
        swap_u32(&raw mut (*this).first, &raw mut (*__p).first);
        swap_u32(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

impl pair_const_i32_deb7 {
    #[inline]
    pub unsafe fn new_i32_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_i32_ref_7cb02,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_cb7d2(__first_args),
            second: BasicPersistent_DevToolsSession_1dd3::new(SourceLocation::Current(source_location {
                __ptr_: __Cr_source_location___impl_value_1c18b.p(),
            })),
        }
    }
}

impl pair_const_i32_vector_Global_Context {
    #[inline]
    pub unsafe fn new_i32_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_i32_ref_42602,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e(__first_args),
            second: vector_Global_Context::new(),
        }
    }
}

impl pair_const_i32_u32 {
    #[inline]
    pub unsafe fn new_i32_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_i32_ref_42602,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_0_i32_ref_tuple_i32_ref_ref_1086_c0b2e(__first_args), second: 0 }
    }
}

impl pair_const_vector_u16_Global_Module {
    #[inline]
    pub unsafe fn ctor_vector_u16_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_vector_u16_ref_1bb5f,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        __Cr_vector_u16_afb8d::ctor_vector_u16_ref(
            &raw mut (*this).first,
            __Cr_get_0_vector_u16_ref_tuple_vector_u16_ref_ref_1086_0c9bc(__first_args),
        );
        (*this).second = Global_Module::new();
    }

    #[inline]
    pub unsafe fn new_vector_u16_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_vector_u16_ref_0ae57,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: __Cr_vector_u16_afb8d::new_vector_u16_ref(
                __Cr_get_0_vector_u16_ref_tuple_vector_u16_ref_ref_1086_c8c01(__first_args),
            ),
            second: Global_Module::new(),
        }
    }
}

impl pair_const_usize_CallReaction {
    #[inline]
    pub unsafe fn __Cr_new_usize_ref_0_piecewise_construct_t_tuple_usize_ref_ref_tuple_500a2(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_usize_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_0_usize_ref_tuple_usize_ref_ref_1086_95035(__first_args), second: 0 }
    }

    #[inline]
    pub unsafe fn __Cr_new_usize_ref_0_piecewise_construct_t_tuple_usize_ref_ref_tuple_f24f6(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_usize_ref_70780,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_0_usize_ref_tuple_usize_ref_ref_1086_089b0(__first_args), second: 0 }
    }
}

impl pair_const_WasmOpcode_map_i32_u32 {
    #[inline]
    pub unsafe fn ctor_WasmOpcode_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_WasmOpcode_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *get_0_WasmOpcode_ref(__first_args);
        map_i32_u32::ctor(&raw mut (*this).second);
    }
}

impl pair_const_WasmOpcode_Entry {
    #[inline]
    pub unsafe fn new_WasmOpcode_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_WasmOpcode_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *get_0_WasmOpcode_ref(__first_args), second: InstructionStatistics_Entry::new() }
    }
}

impl pair_const_void_ptr_MockObjectState {
    #[inline]
    pub unsafe fn ctor_void_ptr_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_void_ptr_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *get_0_void_ptr_ref(__first_args);
        MockObjectState::ctor(&raw mut (*this).second);
    }
}

#[inline]
pub unsafe fn swap_i32_i32_0(__x: *mut pair_i32_i32, __y: *mut pair_i32_i32) { pair_i32_i32::swap(__x, __y); }

#[inline]
pub unsafe fn swap_u32_u32_0(__x: *mut pair_u32_u32, __y: *mut pair_u32_u32) { pair_u32_u32::swap(__x, __y); }

#[inline]
pub unsafe fn make_pair_i8_i8_ptr_ref(__t1: i8, __t2: *const i8) -> pair_i8_const_i8_ptr {
    pair_i8_const_i8_ptr::new_i8_i8_ptr_ref_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_i32_ref_u32_ref(__t1: i32, __t2: u32) -> pair_i32_u32 { pair_i32_u32::new_0fc3(__t1, __t2) }

#[inline]
pub unsafe fn make_pair_e286(__t1: __wrap_iter_const_i8_ptr, __t2: __wrap_iter_const_i8_ptr) -> pair_6dbd {
    pair_6dbd::new_f572(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_6728(__t1: __wrap_iter_const_i8_ptr, __t2: __wrap_iter_const_i8_ptr) -> pair_6dbd {
    pair_6dbd::new_2492(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_b8c3(__t1: __wrap_iter_string_ptr, __t2: __wrap_iter_string_ptr) -> pair_a803 {
    pair_a803::new_a12d(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_pair_i32_i32_ptr_ref_bool_ref(
    __t1: *mut pair_i32_i32,
    __t2: bool,
) -> pair_pair_i32_i32_ptr_bool {
    pair_pair_i32_i32_ptr_bool::new_pair_i32_i32_ptr_ref_bool_ref_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_pair_u32_u32_ptr_ref_bool_ref(
    __t1: *mut pair_u32_u32,
    __t2: bool,
) -> pair_pair_u32_u32_ptr_bool {
    pair_pair_u32_u32_ptr_bool::new_pair_u32_u32_ptr_ref_bool_ref_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_Entry_ptr_ref_bool_ref(
    __t1: *mut InstructionStatistics_Entry,
    __t2: bool,
) -> pair_Entry_ptr_bool {
    pair_Entry_ptr_bool::new_Entry_ptr_ref_bool_ref_0(__t1, __t2)
}

impl __get_pair_0 {
    #[inline]
    pub unsafe fn __Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_563_20213(__p: *mut pair_i32_Lambda_ptr) -> *mut i32 {
        &raw mut (*__p).first
    }

    #[inline]
    pub unsafe fn get_81cf(__p: *mut pair_c7ea) -> *mut __hash_map_iterator_6810 { &raw mut (*__p).first }

    #[inline]
    pub unsafe fn get_WasmValue_WasmValue(__p: *const pair_WasmValue_WasmValue) -> *const WasmValue {
        &raw const (*__p).first
    }
}

impl __get_pair_1 {
    #[inline]
    pub unsafe fn __Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_586_bcdaf(
        __p: *mut pair_i32_Lambda_ptr,
    ) -> *mut *mut LocalHeap_ExecuteWhileParked_Lambda_Lambda {
        &raw mut (*__p).second
    }

    #[inline]
    pub unsafe fn get_a562(__p: *mut pair_c7ea) -> *mut bool { &raw mut (*__p).second }

    #[inline]
    pub unsafe fn get_WasmValue_WasmValue(__p: *const pair_WasmValue_WasmValue) -> *const WasmValue {
        &raw const (*__p).second
    }
}

#[inline]
pub unsafe fn get_0_i32_Lambda_ptr(__p: *mut pair_i32_Lambda_ptr) -> *mut i32 {
    __get_pair_0::__Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_563_20213(__p)
}

#[inline]
pub unsafe fn get_0_ae9a(__p: *mut pair_c7ea) -> *mut __hash_map_iterator_6810 { __get_pair_0::get_81cf(__p) }

#[inline]
pub unsafe fn get_1_i32_Lambda_ptr(
    __p: *mut pair_i32_Lambda_ptr,
) -> *mut *mut LocalHeap_ExecuteWhileParked_Lambda_Lambda {
    __get_pair_1::__Cr_get_i32_Lambda_ptr_pair_i32_Lambda_ptr_ref_586_bcdaf(__p)
}

#[inline]
pub unsafe fn get_1_7bc8(__p: *mut pair_c7ea) -> *mut bool { __get_pair_1::get_a562(__p) }

#[inline]
pub unsafe fn get_0_WasmValue_WasmValue(__p: *const pair_WasmValue_WasmValue) -> *const WasmValue {
    __get_pair_0::get_WasmValue_WasmValue(__p)
}

#[inline]
pub unsafe fn get_1_WasmValue_WasmValue(__p: *const pair_WasmValue_WasmValue) -> *const WasmValue {
    __get_pair_1::get_WasmValue_WasmValue(__p)
}
