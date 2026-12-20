// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/pointer_traits.h

use crate::include::v8_inspector::V8URLBreakpoint;
use crate::include::v8_persistent_handle::Global_Context;
use crate::lib::__filesystem::path::path;
use crate::lib::__hash_table::{__hash_node_5ff8, __hash_node_base_5e66, __hash_node_string_void_ptr};
use crate::lib::__memory::pointer_traits::{
    pointer_traits_69d0, pointer_traits___tree_node_base_void_ptr_ptr, pointer_traits_ee1e,
};
use crate::lib::__tree::{__tree_end_node___tree_node_base_void_ptr_ptr, __tree_node_base_void_ptr};
use crate::lib::__utility::pair::{pair_i32_i32, pair_usize_usize};
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_pair_i32_i32_ptr, __wrap_iter_pair_u32_u32_ptr};
use crate::src::copies::lib::__memory::pointer_traits::{__to_address_pair_i32_i32, __to_address_pair_u32_u32};
use crate::src::copies::lib::__utility::pair::pair_u32_u32;
use crate::src::copies::lib::__vector::vector::vector_f64;
use crate::test_::common::copies::lib::__hash_table::{
    __hash_node_b3e6, __hash_node_base_0a3e, __hash_node_base_1805, __hash_node_base_d262,
};
use crate::test_::common::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Entry_ptr, __wrap_iter_Global_Context_ptr, __wrap_iter_TestInfo_ptr_ptr, __wrap_iter_TestProperty_ptr,
};
use crate::test_::common::copies::lib::__memory::shared_ptr::{
    __shared_ptr_emplace_FuncData_allocator_FuncData, __shared_ptr_emplace_ManagedData_b81a,
    __shared_ptr_emplace_TestResolver_7f9d, __shared_ptr_emplace_ddb2, __shared_ptr_pointer_Expectation_ptr_f419,
    __shared_ptr_pointer_f09c, shared_ptr_ExpectationBase,
};
use crate::test_::common::copies::lib::__memory::unique_ptr::{
    unique_ptr_ExportType_destroyer, unique_ptr_ExternType_destroyer, unique_ptr_Extern_destroyer,
    unique_ptr_Frame_destroyer, unique_ptr_FuncType_destroyer, unique_ptr_GlobalType_destroyer,
    unique_ptr_ImportType_destroyer, unique_ptr_MemoryType_destroyer, unique_ptr_SetupGlobalTask,
    unique_ptr_TableType_destroyer, unique_ptr_ValType_destroyer,
};
use crate::test_::common::copies::lib::__tree::{
    __tree_node_050a, __tree_node_1b90, __tree_node_4bde, __tree_node_505a, __tree_node_6795,
    __tree_node_Expectation_void_ptr, __tree_node___value_type_i32_u32_void_ptr, __tree_node_a95f, __tree_node_ae30,
};
use crate::test_::common::copies::lib::__utility::pair::{
    pair_WasmValue_WasmValue, pair_const_WasmOpcode_Entry, pair_const_WasmOpcode_map_i32_u32, pair_const_i32_deb7,
    pair_const_i32_u32, pair_const_i32_vector_Global_Context, pair_const_string_TestSuite_ptr, pair_const_string_fc4f,
    pair_const_usize_CallReaction, pair_const_vector_u16_Global_Module, pair_const_void_ptr_MockObjectState,
    pair_i8_const_i8_ptr,
};
use crate::test_::common::copies::lib::__vector::vector::vector_EditType;
use crate::test_::common::copies::lib::list::{
    __list_node_base_pair_i8_const_i8_ptr_void_ptr, __list_node_base_vector_u16_void_ptr,
    __list_node_pair_i8_const_i8_ptr_void_ptr, __list_node_vector_u16_void_ptr,
};
use crate::test_::common::copies::lib::variant::variant_WasmValue_PrintSymbol;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{Expectation, ExpectationBase};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Environment, TestEventListener, TestInfo, TestProperty, TestSuite,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::EditType;
use crate::third_party::googletest::src::googletest::src::gtest_internal::TraceInfo;
use crate::third_party::wasm_api::wasm::{Extern, Val};
use crate::tools::wasm::module_inspector::InstructionStatistics_Entry;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_pair_i8_const_i8_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c1df {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_const_Expectation_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f08e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_362a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b663 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_92e8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_21a8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_4c6e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_fc47 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_af34 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_45c8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c78a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_3537 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9e68 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f2c8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c98a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6b82 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_58e0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_6c0a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9112 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c0bc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_c770 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_2ee1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_f2e4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_ad81 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_a603 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_i32_u32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_24e4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b754 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_b1ba {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_59e4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_0759 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_pair_const_WasmOpcode_Entry_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pointer_traits_9184 {
    pub _empty: u8,
}

impl pointer_traits_const_pair_i8_const_i8_ptr_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const pair_i8_const_i8_ptr) -> *const pair_i8_const_i8_ptr { __r }
}

impl pointer_traits_c1df {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *const pair_const_void_ptr_MockObjectState,
    ) -> *const pair_const_void_ptr_MockObjectState {
        __r
    }
}

impl pointer_traits_const_Expectation_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *const Expectation) -> *const Expectation { __r }
}

impl pointer_traits_f08e {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_1805) -> *mut __hash_node_base_1805 { __r }
}

impl pointer_traits_69d0 {
    #[inline]
    pub unsafe fn __Cr_pointer_to___hash_node_base_5e66_ref_dba6c(
        __r: *mut __hash_node_base_5e66,
    ) -> *mut __hash_node_base_5e66 {
        __r
    }
}

impl pointer_traits_362a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_0a3e) -> *mut __hash_node_base_0a3e { __r }
}

impl pointer_traits_b663 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __hash_node_base_d262) -> *mut __hash_node_base_d262 { __r }
}

impl pointer_traits_92e8 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __list_node_pair_i8_const_i8_ptr_void_ptr,
    ) -> *mut __list_node_pair_i8_const_i8_ptr_void_ptr {
        __r
    }
}

impl pointer_traits_21a8 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __list_node_vector_u16_void_ptr) -> *mut __list_node_vector_u16_void_ptr { __r }
}

impl pointer_traits_4c6e {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __list_node_base_pair_i8_const_i8_ptr_void_ptr,
    ) -> *mut __list_node_base_pair_i8_const_i8_ptr_void_ptr {
        __r
    }
}

impl pointer_traits_fc47 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __list_node_base_vector_u16_void_ptr,
    ) -> *mut __list_node_base_vector_u16_void_ptr {
        __r
    }
}

impl pointer_traits_af34 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_emplace_ddb2) -> *mut __shared_ptr_emplace_ddb2 { __r }
}

impl pointer_traits_45c8 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_TestResolver_7f9d,
    ) -> *mut __shared_ptr_emplace_TestResolver_7f9d {
        __r
    }
}

impl pointer_traits_c78a {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_FuncData_allocator_FuncData,
    ) -> *mut __shared_ptr_emplace_FuncData_allocator_FuncData {
        __r
    }
}

impl pointer_traits_3537 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_emplace_ManagedData_b81a,
    ) -> *mut __shared_ptr_emplace_ManagedData_b81a {
        __r
    }
}

impl pointer_traits_9e68 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __shared_ptr_pointer_f09c) -> *mut __shared_ptr_pointer_f09c { __r }
}

impl pointer_traits_f2c8 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __shared_ptr_pointer_Expectation_ptr_f419,
    ) -> *mut __shared_ptr_pointer_Expectation_ptr_f419 {
        __r
    }
}

impl pointer_traits_c98a {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_ae30) -> *mut __tree_node_ae30 { __r }
}

impl pointer_traits_6b82 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_1b90) -> *mut __tree_node_1b90 { __r }
}

impl pointer_traits_58e0 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_505a) -> *mut __tree_node_505a { __r }
}

impl pointer_traits_6c0a {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut __tree_node___value_type_i32_u32_void_ptr,
    ) -> *mut __tree_node___value_type_i32_u32_void_ptr {
        __r
    }
}

impl pointer_traits_9112 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_050a) -> *mut __tree_node_050a { __r }
}

impl pointer_traits_c0bc {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_6795) -> *mut __tree_node_6795 { __r }
}

impl pointer_traits_c770 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_4bde) -> *mut __tree_node_4bde { __r }
}

impl pointer_traits_2ee1 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_Expectation_void_ptr) -> *mut __tree_node_Expectation_void_ptr {
        __r
    }
}

impl pointer_traits_f2e4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut __tree_node_a95f) -> *mut __tree_node_a95f { __r }
}

impl pointer_traits_ad81 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_deb7) -> *mut pair_const_i32_deb7 { __r }
}

impl pointer_traits_a603 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_i32_vector_Global_Context,
    ) -> *mut pair_const_i32_vector_Global_Context {
        __r
    }
}

impl pointer_traits_pair_const_i32_u32_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_i32_u32) -> *mut pair_const_i32_u32 { __r }
}

impl pointer_traits_24e4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_TestSuite_ptr) -> *mut pair_const_string_TestSuite_ptr { __r }
}

impl pointer_traits_b754 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_string_fc4f) -> *mut pair_const_string_fc4f { __r }
}

impl pointer_traits_b1ba {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_vector_u16_Global_Module,
    ) -> *mut pair_const_vector_u16_Global_Module {
        __r
    }
}

impl pointer_traits_59e4 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_usize_CallReaction) -> *mut pair_const_usize_CallReaction { __r }
}

impl pointer_traits_0759 {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_WasmOpcode_map_i32_u32) -> *mut pair_const_WasmOpcode_map_i32_u32 {
        __r
    }
}

impl pointer_traits_pair_const_WasmOpcode_Entry_ptr {
    #[inline]
    pub unsafe fn pointer_to(__r: *mut pair_const_WasmOpcode_Entry) -> *mut pair_const_WasmOpcode_Entry { __r }
}

impl pointer_traits_9184 {
    #[inline]
    pub unsafe fn pointer_to(
        __r: *mut pair_const_void_ptr_MockObjectState,
    ) -> *mut pair_const_void_ptr_MockObjectState {
        __r
    }
}

#[inline]
pub unsafe fn __to_address_const_isize(__p: *const isize) -> *const isize { __p }

#[inline]
pub unsafe fn __to_address_const_path(__p: *const path) -> *const path { __p }

#[inline]
pub unsafe fn __to_address_const_pair_usize_usize(__p: *const pair_usize_usize) -> *const pair_usize_usize { __p }

#[inline]
pub unsafe fn __to_address_const_pair_WasmValue_WasmValue(
    __p: *const pair_WasmValue_WasmValue,
) -> *const pair_WasmValue_WasmValue {
    __p
}

#[inline]
pub unsafe fn __to_address_const_shared_ptr_ExpectationBase(
    __p: *const shared_ptr_ExpectationBase,
) -> *const shared_ptr_ExpectationBase {
    __p
}

#[inline]
pub unsafe fn __to_address_a5e6(__p: *const variant_WasmValue_PrintSymbol) -> *const variant_WasmValue_PrintSymbol {
    __p
}

#[inline]
pub unsafe fn __to_address_const_ExpectationBase_ptr(__p: *mut *const ExpectationBase) -> *mut *const ExpectationBase {
    __p
}

#[inline]
pub unsafe fn __to_address_const_EditType(__p: *const EditType) -> *const EditType { __p }

#[inline]
pub unsafe fn __to_address_const_V8URLBreakpoint(__p: *const V8URLBreakpoint) -> *const V8URLBreakpoint { __p }

#[inline]
pub unsafe fn __to_address_9a28(__p: *mut __hash_node_b3e6) -> *mut __hash_node_b3e6 { __p }

#[inline]
pub unsafe fn __to_address_d6cb(__p: *mut __hash_node_5ff8) -> *mut __hash_node_5ff8 { __p }

#[inline]
pub unsafe fn __to_address___hash_node_string_void_ptr(
    __p: *mut __hash_node_string_void_ptr,
) -> *mut __hash_node_string_void_ptr {
    __p
}

#[inline]
pub unsafe fn __to_address_19fc(__p: *mut *mut __hash_node_base_1805) -> *mut *mut __hash_node_base_1805 { __p }

#[inline]
pub unsafe fn __to_address_7b98(__p: *mut *mut __hash_node_base_0a3e) -> *mut *mut __hash_node_base_0a3e { __p }

#[inline]
pub unsafe fn __to_address_8f45(__p: *mut *mut __hash_node_base_d262) -> *mut *mut __hash_node_base_d262 { __p }

#[inline]
pub unsafe fn __to_address_ce9e(__p: *mut __shared_ptr_emplace_ddb2) -> *mut __shared_ptr_emplace_ddb2 { __p }

#[inline]
pub unsafe fn __to_address_92e5(
    __p: *mut __shared_ptr_emplace_TestResolver_7f9d,
) -> *mut __shared_ptr_emplace_TestResolver_7f9d {
    __p
}

#[inline]
pub unsafe fn __to_address_cfcb(
    __p: *mut __shared_ptr_emplace_FuncData_allocator_FuncData,
) -> *mut __shared_ptr_emplace_FuncData_allocator_FuncData {
    __p
}

#[inline]
pub unsafe fn __to_address_6f18(
    __p: *mut __shared_ptr_emplace_ManagedData_b81a,
) -> *mut __shared_ptr_emplace_ManagedData_b81a {
    __p
}

#[inline]
pub unsafe fn __to_address_path(__p: *mut path) -> *mut path { __p }

#[inline]
pub unsafe fn __to_address_pair_WasmValue_WasmValue(
    __p: *mut pair_WasmValue_WasmValue,
) -> *mut pair_WasmValue_WasmValue {
    __p
}

#[inline]
pub unsafe fn __to_address_shared_ptr_ExpectationBase(
    __p: *mut shared_ptr_ExpectationBase,
) -> *mut shared_ptr_ExpectationBase {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_SetupGlobalTask(
    __p: *mut unique_ptr_SetupGlobalTask,
) -> *mut unique_ptr_SetupGlobalTask {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_ExportType_destroyer(
    __p: *mut unique_ptr_ExportType_destroyer,
) -> *mut unique_ptr_ExportType_destroyer {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_Extern_destroyer(
    __p: *mut unique_ptr_Extern_destroyer,
) -> *mut unique_ptr_Extern_destroyer {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_ExternType_destroyer(
    __p: *mut unique_ptr_ExternType_destroyer,
) -> *mut unique_ptr_ExternType_destroyer {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_Frame_destroyer(
    __p: *mut unique_ptr_Frame_destroyer,
) -> *mut unique_ptr_Frame_destroyer {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_FuncType_destroyer(
    __p: *mut unique_ptr_FuncType_destroyer,
) -> *mut unique_ptr_FuncType_destroyer {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_GlobalType_destroyer(
    __p: *mut unique_ptr_GlobalType_destroyer,
) -> *mut unique_ptr_GlobalType_destroyer {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_ImportType_destroyer(
    __p: *mut unique_ptr_ImportType_destroyer,
) -> *mut unique_ptr_ImportType_destroyer {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_MemoryType_destroyer(
    __p: *mut unique_ptr_MemoryType_destroyer,
) -> *mut unique_ptr_MemoryType_destroyer {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_TableType_destroyer(
    __p: *mut unique_ptr_TableType_destroyer,
) -> *mut unique_ptr_TableType_destroyer {
    __p
}

#[inline]
pub unsafe fn __to_address_unique_ptr_ValType_destroyer(
    __p: *mut unique_ptr_ValType_destroyer,
) -> *mut unique_ptr_ValType_destroyer {
    __p
}

#[inline]
pub unsafe fn __to_address_variant_WasmValue_PrintSymbol(
    __p: *mut variant_WasmValue_PrintSymbol,
) -> *mut variant_WasmValue_PrintSymbol {
    __p
}

#[inline]
pub unsafe fn __to_address_vector_f64(__p: *mut vector_f64) -> *mut vector_f64 { __p }

#[inline]
pub unsafe fn __to_address_vector_EditType(__p: *mut vector_EditType) -> *mut vector_EditType { __p }

#[inline]
pub unsafe fn __to_address_Environment_ptr(__p: *mut *mut Environment) -> *mut *mut Environment { __p }

#[inline]
pub unsafe fn __to_address_TestEventListener_ptr(__p: *mut *mut TestEventListener) -> *mut *mut TestEventListener {
    __p
}

#[inline]
pub unsafe fn __to_address_TestInfo_ptr(__p: *mut *mut TestInfo) -> *mut *mut TestInfo { __p }

#[inline]
pub unsafe fn __to_address_TestPartResult(__p: *mut TestPartResult) -> *mut TestPartResult { __p }

#[inline]
pub unsafe fn __to_address_TestProperty(__p: *mut TestProperty) -> *mut TestProperty { __p }

#[inline]
pub unsafe fn __to_address_TestSuite_ptr(__p: *mut *mut TestSuite) -> *mut *mut TestSuite { __p }

#[inline]
pub unsafe fn __to_address_ExpectationBase_ptr(__p: *mut *mut ExpectationBase) -> *mut *mut ExpectationBase { __p }

#[inline]
pub unsafe fn __to_address_TraceInfo(__p: *mut TraceInfo) -> *mut TraceInfo { __p }

#[inline]
pub unsafe fn __to_address_EditType(__p: *mut EditType) -> *mut EditType { __p }

#[inline]
pub unsafe fn __to_address_Global_Context(__p: *mut Global_Context) -> *mut Global_Context { __p }

#[inline]
pub unsafe fn __to_address_Entry(__p: *mut InstructionStatistics_Entry) -> *mut InstructionStatistics_Entry { __p }

#[inline]
pub unsafe fn __to_address_V8URLBreakpoint(__p: *mut V8URLBreakpoint) -> *mut V8URLBreakpoint { __p }

#[inline]
pub unsafe fn __to_address_Extern_ptr(__p: *mut *mut Extern) -> *mut *mut Extern { __p }

#[inline]
pub unsafe fn __to_address_Val(__p: *mut Val) -> *mut Val { __p }

#[inline]
pub unsafe fn __to_address___wrap_iter_pair_i32_i32_ptr_0(__p: __wrap_iter_pair_i32_i32_ptr) -> *mut pair_i32_i32 {
    __to_address_pair_i32_i32(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_pair_u32_u32_ptr_0(__p: __wrap_iter_pair_u32_u32_ptr) -> *mut pair_u32_u32 {
    __to_address_pair_u32_u32(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_TestInfo_ptr_ptr_0(__p: __wrap_iter_TestInfo_ptr_ptr) -> *mut *mut TestInfo {
    __to_address_TestInfo_ptr(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_TestProperty_ptr_0(__p: __wrap_iter_TestProperty_ptr) -> *mut TestProperty {
    __to_address_TestProperty(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Global_Context_ptr_0(
    __p: __wrap_iter_Global_Context_ptr,
) -> *mut Global_Context {
    __to_address_Global_Context(__p.op_arrow())
}

#[inline]
pub unsafe fn __to_address___wrap_iter_Entry_ptr_0(__p: __wrap_iter_Entry_ptr) -> *mut InstructionStatistics_Entry {
    __to_address_Entry(__p.op_arrow())
}

// This function ensures safe conversions between fancy pointers at compile-time, where we avoid casts from/to
// `__void_pointer` by obtaining the underlying raw pointer from the fancy pointer using `std::to_address`,
// then dereferencing it to retrieve the pointed-to object, and finally constructing the target fancy pointer
// to that object using the `std::pointer_traits<>::pointer_to` function.
#[inline]
pub unsafe fn __static_fancy_pointer_cast_d738(
    __p: *mut __tree_node_ae30,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c1f4(
    __p: *mut __tree_node_1b90,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0abb(
    __p: *mut __tree_node_505a,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9f04(
    __p: *mut __tree_node___value_type_i32_u32_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6502(
    __p: *mut __tree_node_050a,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            __p as *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8bd1(
    __p: *mut __tree_node_6795,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_6962(
    __p: *mut __tree_node_4bde,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_956c(
    __p: *mut __tree_node_Expectation_void_ptr,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_ba81(
    __p: *mut __tree_node_a95f,
) -> *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    if !__p.is_null() {
        pointer_traits_ee1e::__Cr_pointer_to___tree_end_node___tree_node_base_void_ptr_ptr_r_c0aec(
            &raw mut (*__p).base.base,
        )
    } else {
        std::ptr::null_mut::<__tree_end_node___tree_node_base_void_ptr_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_35e2(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_ae30 {
    if !__p.is_null() {
        pointer_traits_c98a::pointer_to(__p as *mut __tree_node_ae30)
    } else {
        std::ptr::null_mut::<__tree_node_ae30>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d371(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_ae30 {
    if !__p.is_null() {
        pointer_traits_c98a::pointer_to(__p as *mut __tree_node_ae30)
    } else {
        std::ptr::null_mut::<__tree_node_ae30>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c036(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_1b90 {
    if !__p.is_null() {
        pointer_traits_6b82::pointer_to(__p as *mut __tree_node_1b90)
    } else {
        std::ptr::null_mut::<__tree_node_1b90>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_cb77(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_1b90 {
    if !__p.is_null() {
        pointer_traits_6b82::pointer_to(__p as *mut __tree_node_1b90)
    } else {
        std::ptr::null_mut::<__tree_node_1b90>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_b502(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_505a {
    if !__p.is_null() {
        pointer_traits_58e0::pointer_to(__p as *mut __tree_node_505a)
    } else {
        std::ptr::null_mut::<__tree_node_505a>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_3ffd(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_505a {
    if !__p.is_null() {
        pointer_traits_58e0::pointer_to(__p as *mut __tree_node_505a)
    } else {
        std::ptr::null_mut::<__tree_node_505a>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0a85(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node___value_type_i32_u32_void_ptr {
    if !__p.is_null() {
        pointer_traits_6c0a::pointer_to(__p as *mut __tree_node___value_type_i32_u32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_i32_u32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2568(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node___value_type_i32_u32_void_ptr {
    if !__p.is_null() {
        pointer_traits_6c0a::pointer_to(__p as *mut __tree_node___value_type_i32_u32_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node___value_type_i32_u32_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_2ddc(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_050a {
    if !__p.is_null() {
        pointer_traits_9112::pointer_to(__p as *mut __tree_node_050a)
    } else {
        std::ptr::null_mut::<__tree_node_050a>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_59b5(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_050a {
    if !__p.is_null() {
        pointer_traits_9112::pointer_to(__p as *mut __tree_node_050a)
    } else {
        std::ptr::null_mut::<__tree_node_050a>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_97ea(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_6795 {
    if !__p.is_null() {
        pointer_traits_c0bc::pointer_to(__p as *mut __tree_node_6795)
    } else {
        std::ptr::null_mut::<__tree_node_6795>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_f91d(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_6795 {
    if !__p.is_null() {
        pointer_traits_c0bc::pointer_to(__p as *mut __tree_node_6795)
    } else {
        std::ptr::null_mut::<__tree_node_6795>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_c23a(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_4bde {
    if !__p.is_null() {
        pointer_traits_c770::pointer_to(__p as *mut __tree_node_4bde)
    } else {
        std::ptr::null_mut::<__tree_node_4bde>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0375(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_4bde {
    if !__p.is_null() {
        pointer_traits_c770::pointer_to(__p as *mut __tree_node_4bde)
    } else {
        std::ptr::null_mut::<__tree_node_4bde>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9bc3(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_Expectation_void_ptr {
    if !__p.is_null() {
        pointer_traits_2ee1::pointer_to(__p as *mut __tree_node_Expectation_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Expectation_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_9d74(
    __p: *mut __tree_node_base_void_ptr,
) -> *mut __tree_node_Expectation_void_ptr {
    if !__p.is_null() {
        pointer_traits_2ee1::pointer_to(__p as *mut __tree_node_Expectation_void_ptr)
    } else {
        std::ptr::null_mut::<__tree_node_Expectation_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_8c07(
    __p: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
) -> *mut __tree_node_a95f {
    if !__p.is_null() {
        pointer_traits_f2e4::pointer_to(__p as *mut __tree_node_a95f)
    } else {
        std::ptr::null_mut::<__tree_node_a95f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bd3b(__p: *mut __tree_node_base_void_ptr) -> *mut __tree_node_a95f {
    if !__p.is_null() {
        pointer_traits_f2e4::pointer_to(__p as *mut __tree_node_a95f)
    } else {
        std::ptr::null_mut::<__tree_node_a95f>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d3b5(__p: *mut __tree_node_ae30) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_d1ef(__p: *mut __tree_node_1b90) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_543f(__p: *mut __tree_node_505a) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_e28d(
    __p: *mut __tree_node___value_type_i32_u32_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_38a3(__p: *mut __tree_node_050a) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_39f3(__p: *mut __tree_node_6795) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_0f17(__p: *mut __tree_node_4bde) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_bc98(
    __p: *mut __tree_node_Expectation_void_ptr,
) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}

#[inline]
pub unsafe fn __static_fancy_pointer_cast_a163(__p: *mut __tree_node_a95f) -> *mut __tree_node_base_void_ptr {
    if !__p.is_null() {
        pointer_traits___tree_node_base_void_ptr_ptr::__Cr_pointer_to___tree_node_base_void_ptr_ref_859bf(
            __p as *mut __tree_node_base_void_ptr,
        )
    } else {
        std::ptr::null_mut::<__tree_node_base_void_ptr>()
    }
}
