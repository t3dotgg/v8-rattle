//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::include::v8_inspector::V8URLBreakpoint;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local_Context;
use crate::include::v8_persistent_handle::Global_Context;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143};
use crate::lib::__filesystem::path::path;
use crate::lib::__iterator::distance::distance___wrap_iter_const_string_ptr;
use crate::lib::__iterator::istreambuf_iterator::istreambuf_iterator_i8;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_string_ptr, __wrap_iter_string_ptr};
use crate::lib::__memory::allocator_traits::{allocator_traits_allocator_i8, allocator_traits_allocator_usize};
use crate::lib::__memory::temp_value::__temp_value_string_allocator_string;
use crate::lib::__split_buffer::__split_buffer_string_a8b6;
use crate::lib::__type_traits::integral_constant::true_type;
use crate::lib::__utility::pair::pair_usize_usize;
use crate::lib::__vector::layout::{__vector_layout_string_allocator_string, __vector_layout_usize_allocator_usize};
use crate::lib::__vector::vector::{
    vector_string, vector_string__ConstructTransaction, vector_string___destroy_vector, vector_usize,
};
use crate::lib::stdexcept::{__Cr___throw_length_error_i8_ptr_ab1ed, __Cr___throw_out_of_range_i8_ptr_e8486};
use crate::lib::string::string;
use crate::src::codegen::signature::FunctionSig;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_u16_ptr_b8fd7, __wrap_iter_const_WasmFunction_ptr, __wrap_iter_pair_u32_u32_ptr,
    op_sub_string_ptr___wrap_iter_const_string_ptr_ref,
};
use crate::src::copies::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_allocator_u16_78224, allocator_traits_allocator_GlobalTraceEntry,
    allocator_traits_allocator_LabelInfo, allocator_traits_allocator_MemoryTraceEntry,
    allocator_traits_allocator_TypeDefinition, allocator_traits_allocator_V8URLBreakpoint,
    allocator_traits_allocator_WasmDataSegment, allocator_traits_allocator_WasmTag, allocator_traits_allocator_f64,
    allocator_traits_allocator_i32, allocator_traits_allocator_u8,
};
use crate::src::copies::lib::__split_buffer::{
    __split_buffer_LabelInfo_964a, __split_buffer_TypeDefinition_cd49, __split_buffer_WasmDataSegment_eb5c,
    __split_buffer_WasmFunction_e879, __split_buffer_WasmTag_c2cf, __split_buffer_size_layout_0a93,
    __split_buffer_size_layout_68b8, __split_buffer_size_layout_a902, __split_buffer_size_layout_c7cd,
    __split_buffer_size_layout_d89d, __split_buffer_u8_allocator_u8_5b3f,
};
use crate::src::copies::lib::__utility::exception_guard::{
    __Cr___exception_guard_noexceptions___destroy_vector_48bb5,
    __Cr___exception_guard_noexceptions___destroy_vector_675dd,
    __Cr___exception_guard_noexceptions___destroy_vector_7df6d,
    __Cr___exception_guard_noexceptions___destroy_vector_b4a1f,
    __Cr___exception_guard_noexceptions___destroy_vector_eae69,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_062e2,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_0794b,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_1fa9c,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_33d17,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_505c8,
};
use crate::src::copies::lib::__vector::layout::{
    __Cr___vector_layout_u16_allocator_u16_7021b, __vector_layout_GlobalTraceEntry_813c,
    __vector_layout_LabelInfo_allocator_LabelInfo, __vector_layout_MemoryTraceEntry_2cb3,
    __vector_layout_TypeDefinition_c199, __vector_layout_V8URLBreakpoint_7452, __vector_layout_WasmDataSegment_3388,
    __vector_layout_WasmFunction_c549, __vector_layout_WasmTag_allocator_WasmTag, __vector_layout_f64_allocator_f64,
    __vector_layout_i32_allocator_i32, __vector_layout_i8_allocator_i8, __vector_layout_pair_u32_u32_a58c,
    __vector_layout_pair_usize_usize_8f97, __vector_layout_u8_allocator_u8,
};
use crate::src::copies::lib::__vector::vector::{
    GlobalTrace, MemoryTrace, __Cr_vector_u16_afb8d, vector_LabelInfo, vector_LabelInfo__ConstructTransaction,
    vector_TypeDefinition, vector_TypeDefinition__ConstructTransaction, vector_V8URLBreakpoint,
    vector_V8URLBreakpoint___destroy_vector, vector_WasmDataSegment, vector_WasmDataSegment__ConstructTransaction,
    vector_WasmFunction, vector_WasmTag, vector_WasmTag__ConstructTransaction, vector_f64,
    vector_f64__ConstructTransaction, vector_f64___destroy_vector, vector_i32, vector_i8,
    vector_i8__ConstructTransaction, vector_i8___destroy_vector, vector_pair_u32_u32,
    vector_pair_u32_u32__ConstructTransaction, vector_pair_u32_u32___destroy_vector, vector_pair_usize_usize,
    vector_u8, vector_u8__ConstructTransaction, vector_u8___destroy_vector,
};
use crate::src::copies::lib::map::__map_iterator_51cf;
use crate::src::wasm::string_builder_multiline::LabelInfo;
use crate::src::wasm::value_type::ModuleTypeIndex;
use crate::src::wasm::wasm_module::{TypeDefinition, WasmDataSegment, WasmTag};
use crate::src::wasm::wasm_tracing::{GlobalTraceEntry, MemoryTraceEntry};
use crate::src::wasm::wasm_value::WasmValue;
use crate::test_::common::copies::lib::__algorithm::fill_n::fill_n_i8_ptr_usize_i8;
use crate::test_::common::copies::lib::__algorithm::move_::{move__8684, move__a37a};
use crate::test_::common::copies::lib::__algorithm::move_backward::move_backward_3f48;
use crate::test_::common::copies::lib::__iterator::distance::{distance_1190, distance_const_i8_ptr_ptr};
use crate::test_::common::copies::lib::__iterator::istreambuf_iterator::op_eq_i8_char_traits_i8;
use crate::test_::common::copies::lib::__iterator::reverse_iterator::{
    reverse_iterator___wrap_iter_Environment_ptr_ptr, reverse_iterator___wrap_iter_TestSuite_ptr_ptr,
};
use crate::test_::common::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_ExpectationBase_ptr_ptr_84665, __Cr___wrap_iter_ExpectationBase_ptr_ptr_93d6c, __wrap_iter_013b,
    __wrap_iter_55e8, __wrap_iter_EditType_ptr, __wrap_iter_Entry_ptr, __wrap_iter_Environment_ptr_ptr,
    __wrap_iter_Global_Context_ptr, __wrap_iter_TestEventListener_ptr_ptr, __wrap_iter_TestInfo_ptr_ptr,
    __wrap_iter_TestPartResult_ptr, __wrap_iter_TestProperty_ptr, __wrap_iter_TestSuite_ptr_ptr,
    __wrap_iter_TraceInfo_ptr, __wrap_iter_TypeDefinition_ptr, __wrap_iter_const_EditType_ptr,
    __wrap_iter_const_Environment_ptr_ptr, __wrap_iter_const_Global_Context_ptr,
    __wrap_iter_const_TestEventListener_ptr_ptr, __wrap_iter_const_TestInfo_ptr_ptr,
    __wrap_iter_const_TestPartResult_ptr, __wrap_iter_const_TestSuite_ptr_ptr, __wrap_iter_const_TypeDefinition_ptr,
    __wrap_iter_const_pair_usize_usize_ptr, __wrap_iter_pair_WasmValue_WasmValue_ptr, __wrap_iter_path_ptr,
    __wrap_iter_shared_ptr_ExpectationBase_ptr, __wrap_iter_unique_ptr_SetupGlobalTask_ptr,
    __wrap_iter_variant_i32_string_ptr, op_cmp_const_Global_Context_ptr, op_eq_TestEventListener_ptr_ptr,
    op_eq___wrap_iter_const_Global_Context_ptr_ref, op_sub_Global_Context_ptr, op_sub_TestSuite_ptr_ptr,
    op_sub_const_Global_Context_ptr, op_sub_const_TestEventListener_ptr_ptr,
};
use crate::test_::common::copies::lib::__memory::allocate_at_least::{
    __allocate_at_least_1735, __allocate_at_least_1b95, __allocate_at_least_6619, __allocate_at_least_78fe,
    __allocate_at_least_7e04, __allocate_at_least_7f03, __allocate_at_least_a4bd,
    __allocate_at_least_allocator_path_bee5, __allocate_at_least_e995,
};
use crate::test_::common::copies::lib::__memory::allocator::{op_eq_b580, op_eq_string_string};
use crate::test_::common::copies::lib::__memory::allocator_traits::{
    allocator_traits_1adb, allocator_traits_49ff, allocator_traits_5655, allocator_traits_allocator_EditType,
    allocator_traits_allocator_Entry, allocator_traits_allocator_Environment_ptr,
    allocator_traits_allocator_ExpectationBase_ptr, allocator_traits_allocator_Global_Context,
    allocator_traits_allocator_TestEventListener_ptr, allocator_traits_allocator_TestInfo_ptr,
    allocator_traits_allocator_TestPartResult, allocator_traits_allocator_TestProperty,
    allocator_traits_allocator_TestSuite_ptr, allocator_traits_allocator_TraceInfo,
    allocator_traits_allocator_const_void_ptr, allocator_traits_allocator_path,
    allocator_traits_allocator_variant_i32_string, allocator_traits_allocator_vector_EditType,
    allocator_traits_allocator_vector_f64, allocator_traits_d4f3, allocator_traits_dcf4, allocator_traits_fe66,
};
use crate::test_::common::copies::lib::__memory::shared_ptr::shared_ptr_ExpectationBase;
use crate::test_::common::copies::lib::__memory::temp_value::__temp_value_TestSuite_ptr_a8e1;
use crate::test_::common::copies::lib::__memory::uninitialized_algorithms::{
    __uninitialized_allocator_copy_161c, __uninitialized_allocator_copy_575d, __uninitialized_allocator_copy_6e7b,
    __uninitialized_allocator_copy_9f9a, __uninitialized_allocator_copy_aceb,
    __uninitialized_allocator_copy_allocator_path_5d47, __uninitialized_allocator_copy_allocator_string_4723,
};
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_SetupGlobalTask;
use crate::test_::common::copies::lib::__split_buffer::{
    __split_buffer_0811, __split_buffer_12d3, __split_buffer_76a6, __split_buffer_9f40, __split_buffer_EditType_5ba2,
    __split_buffer_Entry_2b20, __split_buffer_Environment_ptr_971a, __split_buffer_Global_Context_4c27,
    __split_buffer_TestInfo_ptr_630a, __split_buffer_TestPartResult_3a62, __split_buffer_TestProperty_77d8,
    __split_buffer_TestSuite_ptr_357c, __split_buffer_TraceInfo_ef8f, __split_buffer_V8URLBreakpoint_eb6d,
    __split_buffer_b02f, __split_buffer_b10f, __split_buffer_ea67, __split_buffer_path_62d1,
    __split_buffer_size_layout_123a, __split_buffer_size_layout_1cef, __split_buffer_size_layout_21e4,
    __split_buffer_size_layout_3311, __split_buffer_size_layout_4e20, __split_buffer_size_layout_5d90,
    __split_buffer_size_layout_61b9, __split_buffer_size_layout_6d6d, __split_buffer_size_layout_7588,
    __split_buffer_size_layout_7e8f, __split_buffer_size_layout_8155, __split_buffer_size_layout_8acc,
    __split_buffer_size_layout_a9dd, __split_buffer_size_layout_ac8c, __split_buffer_size_layout_b65a,
    __split_buffer_size_layout_d2d1, __split_buffer_size_layout_f5c7, __split_buffer_size_layout_fbce,
};
use crate::test_::common::copies::lib::__utility::exception_guard::{
    __Cr___exception_guard_noexceptions___destroy_vector_0d4d3,
    __Cr___exception_guard_noexceptions___destroy_vector_26741,
    __Cr___exception_guard_noexceptions___destroy_vector_2f85f,
    __Cr___exception_guard_noexceptions___destroy_vector_310a4,
    __Cr___exception_guard_noexceptions___destroy_vector_5d2ce,
    __Cr___exception_guard_noexceptions___destroy_vector_6106d,
    __Cr___exception_guard_noexceptions___destroy_vector_88420,
    __Cr___exception_guard_noexceptions___destroy_vector_b4e1f,
    __Cr___exception_guard_noexceptions___destroy_vector_c49c4,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_1840e,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_1f15d,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_4e53d,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_4f15c,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_5ce4e,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_6bbaf,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_6e3f7,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_85ffc,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_9ecc1,
};
use crate::test_::common::copies::lib::__utility::pair::pair_WasmValue_WasmValue;
use crate::test_::common::copies::lib::__vector::layout::{
    __vector_layout_0ef9, __vector_layout_10d5, __vector_layout_1546, __vector_layout_1e46, __vector_layout_3f63,
    __vector_layout_4809, __vector_layout_67a1, __vector_layout_71b6, __vector_layout_9320,
    __vector_layout_EditType_allocator_EditType, __vector_layout_Entry_allocator_Entry,
    __vector_layout_Environment_ptr_8859, __vector_layout_Global_Context_b81b, __vector_layout_TestInfo_ptr_7931,
    __vector_layout_TestPartResult_2622, __vector_layout_TestProperty_a912, __vector_layout_TestSuite_ptr_2896,
    __vector_layout_TraceInfo_allocator_TraceInfo, __vector_layout_const_void_ptr_6d95, __vector_layout_db6b,
    __vector_layout_dcd4, __vector_layout_fd13, __vector_layout_path_allocator_path,
    __vector_layout_vector_EditType_b2d1, __vector_layout_vector_f64_allocator_vector_f64,
};
use crate::test_::common::copies::lib::initializer_list::{
    initializer_list_pair_WasmValue_WasmValue, initializer_list_variant_WasmValue_PrintSymbol,
};
use crate::test_::common::copies::lib::variant::{variant_WasmValue_PrintSymbol, variant_i32_string};
use crate::test_::inspector::inspector_test::{
    ConsoleExtension, GlobalToStringTagExtension, InspectorExtension, UtilsExtension,
};
use crate::test_::inspector::tasks::SetTimeoutExtension;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::ExpectationBase;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Environment, TestEventListener, TestInfo, TestProperty, TestSuite,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherDescriberInterface;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::EditType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::ParameterizedTestSuiteInfoBase;
use crate::third_party::googletest::src::googletest::src::gtest_internal::TraceInfo;
use crate::tools::wasm::module_inspector::InstructionStatistics_Entry;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_b99f {
    pub __layout_: __vector_layout_9320,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_const_ExpectationBase_ptr {
    pub __layout_: __vector_layout_3f63,
}

impl rt::Destroy for vector_const_ExpectationBase_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_ExpectationBase_ptr) { vector_const_ExpectationBase_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_const_void_ptr {
    pub __layout_: __vector_layout_const_void_ptr_6d95,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_path {
    pub __layout_: __vector_layout_path_allocator_path,
}

impl rt::Destroy for vector_path {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_path) { vector_path::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_pair_WasmValue_WasmValue {
    pub __layout_: __vector_layout_67a1,
}

impl rt::Destroy for vector_pair_WasmValue_WasmValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_WasmValue_WasmValue) { vector_pair_WasmValue_WasmValue::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_shared_ptr_ExpectationBase {
    pub __layout_: __vector_layout_71b6,
}

impl rt::Destroy for vector_shared_ptr_ExpectationBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_shared_ptr_ExpectationBase) { vector_shared_ptr_ExpectationBase::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_SetupGlobalTask {
    pub __layout_: __vector_layout_0ef9,
}

impl rt::Destroy for vector_unique_ptr_SetupGlobalTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_SetupGlobalTask) { vector_unique_ptr_SetupGlobalTask::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_WasmFunctionCompiler {
    pub __layout_: __vector_layout_dcd4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_variant_i32_string {
    pub __layout_: __vector_layout_fd13,
}

impl rt::Destroy for vector_variant_i32_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_variant_i32_string) { vector_variant_i32_string::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_variant_WasmValue_PrintSymbol {
    pub __layout_: __vector_layout_10d5,
}

impl rt::Destroy for vector_variant_WasmValue_PrintSymbol {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_variant_WasmValue_PrintSymbol) {
        vector_variant_WasmValue_PrintSymbol::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_vector_f64 {
    pub __layout_: __vector_layout_vector_f64_allocator_vector_f64,
}

impl rt::Destroy for vector_vector_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_f64) { vector_vector_f64::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_vector_EditType {
    pub __layout_: __vector_layout_vector_EditType_b2d1,
}

impl rt::Destroy for vector_vector_EditType {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_EditType) { vector_vector_EditType::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Environment_ptr {
    pub __layout_: __vector_layout_Environment_ptr_8859,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TestEventListener_ptr {
    pub __layout_: __vector_layout_4809,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TestInfo_ptr {
    pub __layout_: __vector_layout_TestInfo_ptr_7931,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TestPartResult {
    pub __layout_: __vector_layout_TestPartResult_2622,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TestProperty {
    pub __layout_: __vector_layout_TestProperty_a912,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TestSuite_ptr {
    pub __layout_: __vector_layout_TestSuite_ptr_2896,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_ExpectationBase_ptr {
    pub __layout_: __vector_layout_1546,
}

impl rt::Destroy for vector_ExpectationBase_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ExpectationBase_ptr) { vector_ExpectationBase_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_4200 {
    pub __layout_: __vector_layout_db6b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TraceInfo {
    pub __layout_: __vector_layout_TraceInfo_allocator_TraceInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_EditType {
    pub __layout_: __vector_layout_EditType_allocator_EditType,
}

impl rt::Destroy for vector_EditType {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_EditType) { vector_EditType::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Global_Context {
    pub __layout_: __vector_layout_Global_Context_b81b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_DirectHandleUnchecked_JSFunction {
    pub __layout_: __vector_layout_1e46,
}

impl rt::Destroy for GlobalTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut GlobalTrace) { GlobalTrace::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Entry {
    pub __layout_: __vector_layout_Entry_allocator_Entry,
}

impl rt::Destroy for vector_Entry {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Entry) { vector_Entry::dtor(this) }
}

impl rt::Destroy for MemoryTrace {
    #[inline(always)]
    unsafe fn destroy(this: *mut MemoryTrace) { MemoryTrace::dtor(this) }
}

impl vector_const_void_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_const_void_ptr_6d95::new() } }
}

impl vector_path {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_path_allocator_path::new() } }
}

impl vector_shared_ptr_ExpectationBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_71b6::new() } }
}

impl vector_unique_ptr_SetupGlobalTask {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_0ef9::new() } }
}

impl vector_variant_i32_string {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_fd13::new() } }
}

impl vector_Environment_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_Environment_ptr_8859::new() } }
}

impl vector_TestEventListener_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_4809::new() } }
}

impl vector_TestInfo_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_TestInfo_ptr_7931::new() } }
}

impl vector_TestPartResult {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_TestPartResult_2622::new() } }
}

impl vector_TestProperty {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_TestProperty_a912::new() } }
}

impl vector_TestSuite_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_TestSuite_ptr_2896::new() } }
}

impl vector_4200 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_db6b::new() } }
}

impl vector_TraceInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_TraceInfo_allocator_TraceInfo::new() } }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_EditType_allocator_EditType::new() } }
}

impl vector_Global_Context {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_Global_Context_b81b::new() } }
}

impl vector_Entry {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_Entry_allocator_Entry::new() } }
}

impl vector_f64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_f64_allocator_f64::new();
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_675dd);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_33d17(
            &raw mut guard,
            vector_f64___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end(this, __n);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_675dd::__complete(&raw mut guard);
    }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_EditType_allocator_EditType::new();
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_88420);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_1840e(
            &raw mut guard,
            vector_EditType___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end(this, __n);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_88420::__complete(&raw mut guard);
    }
}

impl vector_u8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_u8_allocator_u8::new();
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_eae69);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_062e2(
            &raw mut guard,
            vector_u8___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end(this, __n);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_eae69::__complete(&raw mut guard);
    }
}

impl vector_i8 {
    #[inline]
    pub unsafe fn ctor_i8_ref(this: *mut Self, __n: usize, __x: *const i8) {
        (*this).__layout_ = __vector_layout_i8_allocator_i8::new();
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_48bb5);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_1fa9c(
            &raw mut guard,
            vector_i8___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_i8_ref(this, __n, __x);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_48bb5::__complete(&raw mut guard);
    }
}

impl vector_const_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __n: usize, __x: *const *const ExpectationBase) {
        (*this).__layout_ = __vector_layout_3f63::new();
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_0d4d3);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_9ecc1(
            &raw mut guard,
            vector_const_ExpectationBase_ptr___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end(this, __n, __x);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_0d4d3::__complete(&raw mut guard);
    }
}

impl vector_vector_f64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __n: usize, __x: *const vector_f64) {
        (*this).__layout_ = __vector_layout_vector_f64_allocator_vector_f64::new();
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_2f85f);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_4f15c(
            &raw mut guard,
            vector_vector_f64___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end(this, __n, __x);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_2f85f::__complete(&raw mut guard);
    }
}

impl vector_vector_EditType {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __n: usize, __x: *const vector_EditType) {
        (*this).__layout_ = __vector_layout_vector_EditType_b2d1::new();
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_5d2ce);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_4e53d(
            &raw mut guard,
            vector_vector_EditType___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end(this, __n, __x);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_5d2ce::__complete(&raw mut guard);
    }
}

impl vector_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __n: usize, __x: *const *mut ExpectationBase) {
        (*this).__layout_ = __vector_layout_1546::new();
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_c49c4);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_1f15d(
            &raw mut guard,
            vector_ExpectationBase_ptr___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end(this, __n, __x);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_c49c4::__complete(&raw mut guard);
    }
}

impl vector_u8 {
    #[inline]
    pub unsafe fn ctor_istreambuf_iterator_i8_0(
        this: *mut Self,
        __first: istreambuf_iterator_i8,
        __last: istreambuf_iterator_i8,
    ) {
        (*this).__layout_ = __vector_layout_u8_allocator_u8::new();
        Self::__init_with_sentinel_0b96(this, __first, __last);
    }
}

impl vector_pair_u32_u32 {
    #[inline]
    pub unsafe fn ctor_4c32(this: *mut Self, __first: __map_iterator_51cf, __last: __map_iterator_51cf) {
        (*this).__layout_ = __vector_layout_pair_u32_u32_a58c::new();
        let n = distance_1190(__first, __last) as usize;
        Self::__init_with_size_6e11(this, __first, __last, n);
    }
}

impl vector_string {
    #[inline]
    pub unsafe fn ctor_const_i8_ptr_ptr_0(this: *mut Self, __first: *const *const i8, __last: *const *const i8) {
        (*this).__layout_ = __vector_layout_string_allocator_string::__Cr_new_38f3a();
        let n = distance_const_i8_ptr_ptr(__first, __last) as usize;
        Self::__init_with_size_const_i8_ptr_ptr_de8a(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___wrap_iter_const_string_ptr_0___wrap_iter_const_string_ptr___wrap_iter_const__d0983(
        this: *mut Self,
        __first: __wrap_iter_const_string_ptr,
        __last: __wrap_iter_const_string_ptr,
    ) {
        (*this).__layout_ = __vector_layout_string_allocator_string::__Cr_new_38f3a();
        let n = distance___wrap_iter_const_string_ptr(__first, __last) as usize;
        Self::__init_with_size_1b83(this, __first, __last, n);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_const_ExpectationBase_ptr___destroy_vector {
    pub __vec_: *mut vector_const_ExpectationBase_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_const_void_ptr___destroy_vector {
    pub __vec_: *mut vector_const_void_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_path___destroy_vector {
    pub __vec_: *mut vector_path,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_pair_WasmValue_WasmValue___destroy_vector {
    pub __vec_: *mut vector_pair_WasmValue_WasmValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_shared_ptr_ExpectationBase___destroy_vector {
    pub __vec_: *mut vector_shared_ptr_ExpectationBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_SetupGlobalTask___destroy_vector {
    pub __vec_: *mut vector_unique_ptr_SetupGlobalTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_variant_i32_string___destroy_vector {
    pub __vec_: *mut vector_variant_i32_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_variant_WasmValue_PrintSymbol___destroy_vector {
    pub __vec_: *mut vector_variant_WasmValue_PrintSymbol,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_vector_f64___destroy_vector {
    pub __vec_: *mut vector_vector_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_vector_EditType___destroy_vector {
    pub __vec_: *mut vector_vector_EditType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Environment_ptr___destroy_vector {
    pub __vec_: *mut vector_Environment_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TestEventListener_ptr___destroy_vector {
    pub __vec_: *mut vector_TestEventListener_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TestInfo_ptr___destroy_vector {
    pub __vec_: *mut vector_TestInfo_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TestPartResult___destroy_vector {
    pub __vec_: *mut vector_TestPartResult,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TestProperty___destroy_vector {
    pub __vec_: *mut vector_TestProperty,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TestSuite_ptr___destroy_vector {
    pub __vec_: *mut vector_TestSuite_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_ExpectationBase_ptr___destroy_vector {
    pub __vec_: *mut vector_ExpectationBase_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_4200___destroy_vector {
    pub __vec_: *mut vector_4200,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TraceInfo___destroy_vector {
    pub __vec_: *mut vector_TraceInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_EditType___destroy_vector {
    pub __vec_: *mut vector_EditType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Global_Context___destroy_vector {
    pub __vec_: *mut vector_Global_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalTrace___destroy_vector {
    pub __vec_: *mut GlobalTrace,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Entry___destroy_vector {
    pub __vec_: *mut vector_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryTrace___destroy_vector {
    pub __vec_: *mut MemoryTrace,
}

impl vector_const_ExpectationBase_ptr___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_const_ExpectationBase_ptr) -> Self { Self { __vec_: __vec } }
}

impl vector_const_void_ptr___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_const_void_ptr) -> Self { Self { __vec_: __vec } }
}

impl vector_path___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_path) -> Self { Self { __vec_: __vec } }
}

impl vector_pair_WasmValue_WasmValue___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_pair_WasmValue_WasmValue) -> Self { Self { __vec_: __vec } }
}

impl vector_shared_ptr_ExpectationBase___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_shared_ptr_ExpectationBase) -> Self { Self { __vec_: __vec } }
}

impl vector_unique_ptr_SetupGlobalTask___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_unique_ptr_SetupGlobalTask) -> Self { Self { __vec_: __vec } }
}

impl vector_variant_i32_string___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_variant_i32_string) -> Self { Self { __vec_: __vec } }
}

impl vector_variant_WasmValue_PrintSymbol___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_variant_WasmValue_PrintSymbol) -> Self { Self { __vec_: __vec } }
}

impl vector_vector_f64___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_vector_f64) -> Self { Self { __vec_: __vec } }
}

impl vector_vector_EditType___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_vector_EditType) -> Self { Self { __vec_: __vec } }
}

impl vector_Environment_ptr___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_Environment_ptr) -> Self { Self { __vec_: __vec } }
}

impl vector_TestEventListener_ptr___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_TestEventListener_ptr) -> Self { Self { __vec_: __vec } }
}

impl vector_TestInfo_ptr___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_TestInfo_ptr) -> Self { Self { __vec_: __vec } }
}

impl vector_TestPartResult___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_TestPartResult) -> Self { Self { __vec_: __vec } }
}

impl vector_TestProperty___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_TestProperty) -> Self { Self { __vec_: __vec } }
}

impl vector_TestSuite_ptr___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_TestSuite_ptr) -> Self { Self { __vec_: __vec } }
}

impl vector_ExpectationBase_ptr___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_ExpectationBase_ptr) -> Self { Self { __vec_: __vec } }
}

impl vector_4200___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_4200) -> Self { Self { __vec_: __vec } }
}

impl vector_TraceInfo___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_TraceInfo) -> Self { Self { __vec_: __vec } }
}

impl vector_EditType___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_EditType) -> Self { Self { __vec_: __vec } }
}

impl vector_Global_Context___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_Global_Context) -> Self { Self { __vec_: __vec } }
}

impl GlobalTrace___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut GlobalTrace) -> Self { Self { __vec_: __vec } }
}

impl vector_Entry___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_Entry) -> Self { Self { __vec_: __vec } }
}

impl MemoryTrace___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut MemoryTrace) -> Self { Self { __vec_: __vec } }
}

impl vector_const_ExpectationBase_ptr___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_3f63::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_const_ExpectationBase_ptr::clear((*this).__vec_);
            allocator_traits_dcf4::deallocate(
                __vector_layout_3f63::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_3f63::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_const_ExpectationBase_ptr::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_const_void_ptr___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_const_void_ptr_6d95::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_const_void_ptr::clear((*this).__vec_);
            allocator_traits_allocator_const_void_ptr::deallocate(
                __vector_layout_const_void_ptr_6d95::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_const_void_ptr_6d95::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_const_void_ptr::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_path___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_path_allocator_path::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_path::clear((*this).__vec_);
            allocator_traits_allocator_path::deallocate(
                __vector_layout_path_allocator_path::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_path_allocator_path::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_path::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_pair_WasmValue_WasmValue___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_67a1::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_pair_WasmValue_WasmValue::clear((*this).__vec_);
            allocator_traits_1adb::deallocate(
                __vector_layout_67a1::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_67a1::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_pair_WasmValue_WasmValue::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_shared_ptr_ExpectationBase___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_71b6::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_shared_ptr_ExpectationBase::clear((*this).__vec_);
            allocator_traits_d4f3::deallocate(
                __vector_layout_71b6::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_71b6::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_shared_ptr_ExpectationBase::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_SetupGlobalTask___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_0ef9::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_SetupGlobalTask::clear((*this).__vec_);
            allocator_traits_5655::deallocate(
                __vector_layout_0ef9::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_0ef9::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_SetupGlobalTask::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_variant_i32_string___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_fd13::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_variant_i32_string::clear((*this).__vec_);
            allocator_traits_allocator_variant_i32_string::deallocate(
                __vector_layout_fd13::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_fd13::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_variant_i32_string::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_variant_WasmValue_PrintSymbol___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_10d5::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_variant_WasmValue_PrintSymbol::clear((*this).__vec_);
            allocator_traits_49ff::deallocate(
                __vector_layout_10d5::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_10d5::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_variant_WasmValue_PrintSymbol::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_vector_f64___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_vector_f64_allocator_vector_f64::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null()
        {
            vector_vector_f64::clear((*this).__vec_);
            allocator_traits_allocator_vector_f64::deallocate(
                __vector_layout_vector_f64_allocator_vector_f64::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_vector_f64_allocator_vector_f64::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_vector_f64::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_vector_EditType___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_vector_EditType_b2d1::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_vector_EditType::clear((*this).__vec_);
            allocator_traits_allocator_vector_EditType::deallocate(
                __vector_layout_vector_EditType_b2d1::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_vector_EditType_b2d1::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_vector_EditType::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_Environment_ptr___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_Environment_ptr_8859::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_Environment_ptr::clear((*this).__vec_);
            allocator_traits_allocator_Environment_ptr::deallocate(
                __vector_layout_Environment_ptr_8859::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_Environment_ptr_8859::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_Environment_ptr::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_TestEventListener_ptr___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_4809::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_TestEventListener_ptr::clear((*this).__vec_);
            allocator_traits_allocator_TestEventListener_ptr::deallocate(
                __vector_layout_4809::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_4809::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_TestEventListener_ptr::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_TestInfo_ptr___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_TestInfo_ptr_7931::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_TestInfo_ptr::clear((*this).__vec_);
            allocator_traits_allocator_TestInfo_ptr::deallocate(
                __vector_layout_TestInfo_ptr_7931::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_TestInfo_ptr_7931::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_TestInfo_ptr::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_TestPartResult___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_TestPartResult_2622::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_TestPartResult::clear((*this).__vec_);
            allocator_traits_allocator_TestPartResult::deallocate(
                __vector_layout_TestPartResult_2622::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_TestPartResult_2622::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_TestPartResult::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_TestProperty___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_TestProperty_a912::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_TestProperty::clear((*this).__vec_);
            allocator_traits_allocator_TestProperty::deallocate(
                __vector_layout_TestProperty_a912::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_TestProperty_a912::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_TestProperty::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_TestSuite_ptr___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_TestSuite_ptr_2896::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_TestSuite_ptr::clear((*this).__vec_);
            allocator_traits_allocator_TestSuite_ptr::deallocate(
                __vector_layout_TestSuite_ptr_2896::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_TestSuite_ptr_2896::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_TestSuite_ptr::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_ExpectationBase_ptr___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_1546::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_ExpectationBase_ptr::clear((*this).__vec_);
            allocator_traits_allocator_ExpectationBase_ptr::deallocate(
                __vector_layout_1546::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_1546::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_ExpectationBase_ptr::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_4200___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_db6b::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_4200::clear((*this).__vec_);
            allocator_traits_fe66::deallocate(
                __vector_layout_db6b::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_db6b::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_4200::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_TraceInfo___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_TraceInfo_allocator_TraceInfo::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_TraceInfo::clear((*this).__vec_);
            allocator_traits_allocator_TraceInfo::deallocate(
                __vector_layout_TraceInfo_allocator_TraceInfo::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_TraceInfo_allocator_TraceInfo::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_TraceInfo::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_EditType___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_EditType_allocator_EditType::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_EditType::clear((*this).__vec_);
            allocator_traits_allocator_EditType::deallocate(
                __vector_layout_EditType_allocator_EditType::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_EditType_allocator_EditType::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_EditType::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_Global_Context___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_Global_Context_b81b::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_Global_Context::clear((*this).__vec_);
            allocator_traits_allocator_Global_Context::deallocate(
                __vector_layout_Global_Context_b81b::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_Global_Context_b81b::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_Global_Context::capacity((*this).__vec_),
            );
        }
    }
}

impl GlobalTrace___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_GlobalTraceEntry_813c::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            GlobalTrace::clear((*this).__vec_);
            allocator_traits_allocator_GlobalTraceEntry::deallocate(
                __vector_layout_GlobalTraceEntry_813c::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_GlobalTraceEntry_813c::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                GlobalTrace::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_Entry___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_Entry_allocator_Entry::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_Entry::clear((*this).__vec_);
            allocator_traits_allocator_Entry::deallocate(
                __vector_layout_Entry_allocator_Entry::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_Entry_allocator_Entry::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_Entry::capacity((*this).__vec_),
            );
        }
    }
}

impl MemoryTrace___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_MemoryTraceEntry_2cb3::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            MemoryTrace::clear((*this).__vec_);
            allocator_traits_allocator_MemoryTraceEntry::deallocate(
                __vector_layout_MemoryTraceEntry_2cb3::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_MemoryTraceEntry_2cb3::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                MemoryTrace::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_const_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_const_ExpectationBase_ptr___destroy_vector::call(
            &mut vector_const_ExpectationBase_ptr___destroy_vector::new(this),
        );
    }
}

impl vector_const_void_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_const_void_ptr___destroy_vector::call(&mut vector_const_void_ptr___destroy_vector::new(this));
    }
}

impl vector_path {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_path___destroy_vector::call(&mut vector_path___destroy_vector::new(this));
    }
}

impl vector_pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_pair_WasmValue_WasmValue___destroy_vector::call(
            &mut vector_pair_WasmValue_WasmValue___destroy_vector::new(this),
        );
    }
}

impl vector_shared_ptr_ExpectationBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_shared_ptr_ExpectationBase___destroy_vector::call(
            &mut vector_shared_ptr_ExpectationBase___destroy_vector::new(this),
        );
    }
}

impl vector_unique_ptr_SetupGlobalTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_unique_ptr_SetupGlobalTask___destroy_vector::call(
            &mut vector_unique_ptr_SetupGlobalTask___destroy_vector::new(this),
        );
    }
}

impl vector_variant_i32_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_variant_i32_string___destroy_vector::call(&mut vector_variant_i32_string___destroy_vector::new(this));
    }
}

impl vector_variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_variant_WasmValue_PrintSymbol___destroy_vector::call(
            &mut vector_variant_WasmValue_PrintSymbol___destroy_vector::new(this),
        );
    }
}

impl vector_vector_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_vector_f64___destroy_vector::call(&mut vector_vector_f64___destroy_vector::new(this));
    }
}

impl vector_vector_EditType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_vector_EditType___destroy_vector::call(&mut vector_vector_EditType___destroy_vector::new(this));
    }
}

impl vector_Environment_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_Environment_ptr___destroy_vector::call(&mut vector_Environment_ptr___destroy_vector::new(this));
    }
}

impl vector_TestEventListener_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_TestEventListener_ptr___destroy_vector::call(&mut vector_TestEventListener_ptr___destroy_vector::new(
            this,
        ));
    }
}

impl vector_TestInfo_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_TestInfo_ptr___destroy_vector::call(&mut vector_TestInfo_ptr___destroy_vector::new(this));
    }
}

impl vector_TestPartResult {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_TestPartResult___destroy_vector::call(&mut vector_TestPartResult___destroy_vector::new(this));
    }
}

impl vector_TestProperty {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_TestProperty___destroy_vector::call(&mut vector_TestProperty___destroy_vector::new(this));
    }
}

impl vector_TestSuite_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_TestSuite_ptr___destroy_vector::call(&mut vector_TestSuite_ptr___destroy_vector::new(this));
    }
}

impl vector_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_ExpectationBase_ptr___destroy_vector::call(&mut vector_ExpectationBase_ptr___destroy_vector::new(this));
    }
}

impl vector_4200 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_4200___destroy_vector::call(&mut vector_4200___destroy_vector::new(this));
    }
}

impl vector_TraceInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_TraceInfo___destroy_vector::call(&mut vector_TraceInfo___destroy_vector::new(this));
    }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_EditType___destroy_vector::call(&mut vector_EditType___destroy_vector::new(this));
    }
}

impl vector_Global_Context {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_Global_Context___destroy_vector::call(&mut vector_Global_Context___destroy_vector::new(this));
    }
}

impl GlobalTrace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        GlobalTrace___destroy_vector::call(&mut GlobalTrace___destroy_vector::new(this));
    }
}

impl vector_Entry {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_Entry___destroy_vector::call(&mut vector_Entry___destroy_vector::new(this));
    }
}

impl MemoryTrace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MemoryTrace___destroy_vector::call(&mut MemoryTrace___destroy_vector::new(this));
    }
}

impl vector_f64 {
    #[inline]
    pub unsafe fn ctor_vector_f64_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_f64_allocator_f64::new_allocator_f64_ref(
            allocator_traits_allocator_f64::select_on_container_copy_construction_allocator_f64_0(
                *__vector_layout_f64_allocator_f64::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_const_f64_ptr_const_f64_ptr(
            this,
            __vector_layout_f64_allocator_f64::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_f64_allocator_f64::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }
}

impl vector_path {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_path_allocator_path::new_allocator_path_ref(
            allocator_traits_allocator_path::select_on_container_copy_construction_allocator_path_0(
                *__vector_layout_path_allocator_path::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_const_path_ptr_const_path_ptr(
            this,
            __vector_layout_path_allocator_path::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_path_allocator_path::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn ctor_vector_EditType_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_EditType_allocator_EditType::new_allocator_EditType_ref(
            allocator_traits_allocator_EditType::select_on_container_copy_construction_allocator_EditType_0(
                *__vector_layout_EditType_allocator_EditType::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_b39e(
            this,
            __vector_layout_EditType_allocator_EditType::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_EditType_allocator_EditType::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }
}

impl vector_usize {
    #[inline]
    pub unsafe fn ctor_vector_usize_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_usize_allocator_usize::new_allocator_usize_ref(
            allocator_traits_allocator_usize::select_on_container_copy_construction_allocator_usize_0(
                *__vector_layout_usize_allocator_usize::__Cr___alloc_const_d7259(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_const_usize_ptr_const_usize_ptr(
            this,
            __vector_layout_usize_allocator_usize::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_usize_allocator_usize::__end_ptr_const(&raw const (*__x).__layout_),
            Self::__Cr_size_const_9a6d6(__x),
        );
    }
}

impl vector_V8URLBreakpoint {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_V8URLBreakpoint_7452::new_allocator_V8URLBreakpoint_ref(allocator_traits_allocator_V8URLBreakpoint::select_on_container_copy_construction_allocator_V8URLBreakpoint_0(*__vector_layout_V8URLBreakpoint_7452::__alloc_const(&raw const (*__x).__layout_)));
        Self::__init_with_size_63ac(
            this,
            __vector_layout_V8URLBreakpoint_7452::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_V8URLBreakpoint_7452::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }
}

impl vector_pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __il: initializer_list_pair_WasmValue_WasmValue) {
        (*this).__layout_ = __vector_layout_67a1::new();
        Self::__init_with_size_7d50(this, __il.begin(), __il.end(), __il.size());
    }
}

impl vector_variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __il: initializer_list_variant_WasmValue_PrintSymbol) {
        (*this).__layout_ = __vector_layout_10d5::new();
        Self::__init_with_size_5cc0(this, __il.begin(), __il.end(), __il.size());
    }
}

impl vector_i32 {
    #[inline]
    pub unsafe fn __Cr_op_assign_vector_i32_ref_ff64a(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign(this, __x, rt::zeroed!(true_type));
        this
    }
}

impl vector_path {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign(this, __x, rt::zeroed!(true_type));
        this
    }
}

impl __Cr_vector_u16_afb8d {
    #[inline]
    pub unsafe fn __Cr_op_assign_vector_u16_ref_f2823(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign(this, __x, rt::zeroed!(true_type));
        this
    }
}

impl vector_path {
    //
    // Iterators
    //
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_path_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_path_ptr_0(__vector_layout_path_allocator_path::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_pair_u32_u32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_pair_u32_u32_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_pair_u32_u32_ptr_0(__vector_layout_pair_u32_u32_a58c::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_shared_ptr_ExpectationBase {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_shared_ptr_ExpectationBase_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_shared_ptr_ExpectationBase_ptr_0(__vector_layout_71b6::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_unique_ptr_SetupGlobalTask {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_unique_ptr_SetupGlobalTask_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_unique_ptr_SetupGlobalTask_ptr_0(__vector_layout_0ef9::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_Environment_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_Environment_ptr_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_Environment_ptr_ptr_0(__vector_layout_Environment_ptr_8859::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_TestEventListener_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_TestEventListener_ptr_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_TestEventListener_ptr_ptr_0(__vector_layout_4809::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_TestInfo_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_TestInfo_ptr_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_TestInfo_ptr_ptr_0(__vector_layout_TestInfo_ptr_7931::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_TestProperty {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_TestProperty_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_TestProperty_ptr_0(__vector_layout_TestProperty_a912::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_TestSuite_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_TestSuite_ptr_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_TestSuite_ptr_ptr_0(__vector_layout_TestSuite_ptr_2896::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_4200 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_55e8 {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_a677(__vector_layout_db6b::__begin_ptr(&raw mut (*this).__layout_)),
        )
    }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_EditType_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_EditType_ptr_0(__vector_layout_EditType_allocator_EditType::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_Global_Context {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_Global_Context_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_Global_Context_ptr_0(__vector_layout_Global_Context_b81b::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_Entry {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_Entry_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_Entry_ptr_0(__vector_layout_Entry_allocator_Entry::__begin_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_pair_usize_usize {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __wrap_iter_const_pair_usize_usize_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_pair_usize_usize_ptr_0(
                __vector_layout_pair_usize_usize_8f97::__begin_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl vector_Environment_ptr {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __wrap_iter_const_Environment_ptr_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_Environment_ptr_ptr_0(
                __vector_layout_Environment_ptr_8859::__begin_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl vector_TestEventListener_ptr {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __wrap_iter_const_TestEventListener_ptr_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_5e03(__vector_layout_4809::__begin_ptr_const(
                &raw const (*this).__layout_,
            )),
        )
    }
}

impl vector_TestInfo_ptr {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __wrap_iter_const_TestInfo_ptr_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_TestInfo_ptr_ptr_0(
                __vector_layout_TestInfo_ptr_7931::__begin_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl vector_TestPartResult {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_TestPartResult_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_TestPartResult_ptr_0(
                __vector_layout_TestPartResult_2622::__begin_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl vector_TestSuite_ptr {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __wrap_iter_const_TestSuite_ptr_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_TestSuite_ptr_ptr_0(
                __vector_layout_TestSuite_ptr_2896::__begin_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __wrap_iter_const_EditType_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_EditType_ptr_0(
                __vector_layout_EditType_allocator_EditType::__begin_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl __Cr_vector_u16_afb8d {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __Cr___wrap_iter_const_u16_ptr_b8fd7 {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_u16_ptr_0(
                __Cr___vector_layout_u16_allocator_u16_7021b::__begin_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl vector_TypeDefinition {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_TypeDefinition_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_TypeDefinition_ptr_0(
                __vector_layout_TypeDefinition_c199::__begin_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl vector_WasmFunction {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_WasmFunction_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_WasmFunction_ptr_0(
                __vector_layout_WasmFunction_c549::__begin_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl vector_const_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __Cr___wrap_iter_ExpectationBase_ptr_ptr_93d6c {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_ExpectationBase_ptr_ptr_0(__vector_layout_3f63::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_path {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_path_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_path_ptr_0(__vector_layout_path_allocator_path::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_pair_WasmValue_WasmValue_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_pair_WasmValue_WasmValue_ptr_0(__vector_layout_67a1::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_shared_ptr_ExpectationBase {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_shared_ptr_ExpectationBase_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_shared_ptr_ExpectationBase_ptr_0(__vector_layout_71b6::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_unique_ptr_SetupGlobalTask {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_unique_ptr_SetupGlobalTask_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_unique_ptr_SetupGlobalTask_ptr_0(__vector_layout_0ef9::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_variant_i32_string {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_variant_i32_string_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_variant_i32_string_ptr_0(__vector_layout_fd13::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_013b {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_7623(__vector_layout_10d5::__end_ptr(&raw mut (*this).__layout_)),
        )
    }
}

impl vector_Environment_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_Environment_ptr_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_Environment_ptr_ptr_0(__vector_layout_Environment_ptr_8859::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_TestEventListener_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_TestEventListener_ptr_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_TestEventListener_ptr_ptr_0(__vector_layout_4809::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_TestInfo_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_TestInfo_ptr_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_TestInfo_ptr_ptr_0(__vector_layout_TestInfo_ptr_7931::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_TestPartResult {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_TestPartResult_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_TestPartResult_ptr_0(__vector_layout_TestPartResult_2622::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_TestProperty {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_TestProperty_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_TestProperty_ptr_0(__vector_layout_TestProperty_a912::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_TestSuite_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_TestSuite_ptr_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_TestSuite_ptr_ptr_0(__vector_layout_TestSuite_ptr_2896::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __Cr___wrap_iter_ExpectationBase_ptr_ptr_84665 {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_ExpectationBase_ptr_ptr_0(__vector_layout_1546::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_4200 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_55e8 {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_a677(__vector_layout_db6b::__end_ptr(&raw mut (*this).__layout_)),
        )
    }
}

impl vector_TraceInfo {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_TraceInfo_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_TraceInfo_ptr_0(__vector_layout_TraceInfo_allocator_TraceInfo::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_EditType_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_EditType_ptr_0(__vector_layout_EditType_allocator_EditType::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_Global_Context {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_Global_Context_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_Global_Context_ptr_0(__vector_layout_Global_Context_b81b::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_Entry {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_Entry_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_Entry_ptr_0(__vector_layout_Entry_allocator_Entry::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_TypeDefinition {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_TypeDefinition_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_TypeDefinition_ptr_0(__vector_layout_TypeDefinition_c199::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_pair_usize_usize {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter_const_pair_usize_usize_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_pair_usize_usize_ptr_0(
                __vector_layout_pair_usize_usize_8f97::__end_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl vector_Environment_ptr {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter_const_Environment_ptr_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_Environment_ptr_ptr_0(
                __vector_layout_Environment_ptr_8859::__end_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl vector_TestEventListener_ptr {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter_const_TestEventListener_ptr_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_5e03(__vector_layout_4809::__end_ptr_const(&raw const (*this).__layout_)),
        )
    }
}

impl vector_TestInfo_ptr {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter_const_TestInfo_ptr_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_TestInfo_ptr_ptr_0(
                __vector_layout_TestInfo_ptr_7931::__end_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl vector_TestPartResult {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter_const_TestPartResult_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_TestPartResult_ptr_0(
                __vector_layout_TestPartResult_2622::__end_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl vector_TestSuite_ptr {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter_const_TestSuite_ptr_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_TestSuite_ptr_ptr_0(
                __vector_layout_TestSuite_ptr_2896::__end_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter_const_EditType_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_EditType_ptr_0(
                __vector_layout_EditType_allocator_EditType::__end_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl __Cr_vector_u16_afb8d {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __Cr___wrap_iter_const_u16_ptr_b8fd7 {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_u16_ptr_0(
                __Cr___vector_layout_u16_allocator_u16_7021b::__end_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl vector_TypeDefinition {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter_const_TypeDefinition_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_const_TypeDefinition_ptr_0(
                __vector_layout_TypeDefinition_c199::__end_ptr_const(&raw const (*this).__layout_),
            ),
        )
    }
}

impl vector_Environment_ptr {
    #[inline]
    pub unsafe fn rbegin(this: *mut Self) -> reverse_iterator___wrap_iter_Environment_ptr_ptr {
        reverse_iterator___wrap_iter_Environment_ptr_ptr::new(Self::end(this))
    }
}

impl vector_TestSuite_ptr {
    #[inline]
    pub unsafe fn rbegin(this: *mut Self) -> reverse_iterator___wrap_iter_TestSuite_ptr_ptr {
        reverse_iterator___wrap_iter_TestSuite_ptr_ptr::new(Self::end(this))
    }
}

impl vector_Environment_ptr {
    #[inline]
    pub unsafe fn rend(this: *mut Self) -> reverse_iterator___wrap_iter_Environment_ptr_ptr {
        reverse_iterator___wrap_iter_Environment_ptr_ptr::new(Self::begin(this))
    }
}

impl vector_TestEventListener_ptr {
    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> __wrap_iter_const_TestEventListener_ptr_ptr { Self::begin_const(this) }
}

impl vector_b99f {
    //
    // [vector.capacity], capacity
    //
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_9320::__size(&raw const (*this).__layout_) }
}

impl vector_const_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_3f63::__size(&raw const (*this).__layout_) }
}

impl vector_const_void_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_const_void_ptr_6d95::__size(&raw const (*this).__layout_)
    }
}

impl vector_path {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_path_allocator_path::__size(&raw const (*this).__layout_)
    }
}

impl vector_pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_67a1::__size(&raw const (*this).__layout_) }
}

impl vector_shared_ptr_ExpectationBase {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_71b6::__size(&raw const (*this).__layout_) }
}

impl vector_unique_ptr_SetupGlobalTask {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_0ef9::__size(&raw const (*this).__layout_) }
}

impl vector_variant_i32_string {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_fd13::__size(&raw const (*this).__layout_) }
}

impl vector_variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_10d5::__size(&raw const (*this).__layout_) }
}

impl vector_vector_f64 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_vector_f64_allocator_vector_f64::__size(&raw const (*this).__layout_)
    }
}

impl vector_vector_EditType {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_vector_EditType_b2d1::__size(&raw const (*this).__layout_)
    }
}

impl vector_Environment_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_Environment_ptr_8859::__size(&raw const (*this).__layout_)
    }
}

impl vector_TestEventListener_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_4809::__size(&raw const (*this).__layout_) }
}

impl vector_TestInfo_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_TestInfo_ptr_7931::__size(&raw const (*this).__layout_)
    }
}

impl vector_TestPartResult {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_TestPartResult_2622::__size(&raw const (*this).__layout_)
    }
}

impl vector_TestProperty {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_TestProperty_a912::__size(&raw const (*this).__layout_)
    }
}

impl vector_TestSuite_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_TestSuite_ptr_2896::__size(&raw const (*this).__layout_)
    }
}

impl vector_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_1546::__size(&raw const (*this).__layout_) }
}

impl vector_4200 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_db6b::__size(&raw const (*this).__layout_) }
}

impl vector_TraceInfo {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_TraceInfo_allocator_TraceInfo::__size(&raw const (*this).__layout_)
    }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_EditType_allocator_EditType::__size(&raw const (*this).__layout_)
    }
}

impl vector_Global_Context {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_Global_Context_b81b::__size(&raw const (*this).__layout_)
    }
}

impl vector_Entry {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_Entry_allocator_Entry::__size(&raw const (*this).__layout_)
    }
}

impl vector_const_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_3f63::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_const_void_ptr {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_const_void_ptr_6d95::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_path {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_path_allocator_path::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_67a1::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_shared_ptr_ExpectationBase {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_71b6::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_unique_ptr_SetupGlobalTask {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_0ef9::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_variant_i32_string {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_fd13::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_10d5::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_vector_f64 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_vector_f64_allocator_vector_f64::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_vector_EditType {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_vector_EditType_b2d1::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_Environment_ptr {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_Environment_ptr_8859::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_TestEventListener_ptr {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_4809::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_TestInfo_ptr {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_TestInfo_ptr_7931::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_TestPartResult {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_TestPartResult_2622::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_TestProperty {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_TestProperty_a912::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_TestSuite_ptr {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_TestSuite_ptr_2896::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_1546::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_4200 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_db6b::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_TraceInfo {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_TraceInfo_allocator_TraceInfo::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_EditType_allocator_EditType::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_Global_Context {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_Global_Context_b81b::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_Entry {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_Entry_allocator_Entry::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_b99f {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_9320::__empty(&raw const (*this).__layout_) }
}

impl vector_const_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_3f63::__empty(&raw const (*this).__layout_) }
}

impl vector_path {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_path_allocator_path::__empty(&raw const (*this).__layout_)
    }
}

impl vector_pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_67a1::__empty(&raw const (*this).__layout_) }
}

impl vector_unique_ptr_SetupGlobalTask {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_0ef9::__empty(&raw const (*this).__layout_) }
}

impl vector_variant_i32_string {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_fd13::__empty(&raw const (*this).__layout_) }
}

impl vector_variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_10d5::__empty(&raw const (*this).__layout_) }
}

impl vector_Environment_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_Environment_ptr_8859::__empty(&raw const (*this).__layout_)
    }
}

impl vector_TestEventListener_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_4809::__empty(&raw const (*this).__layout_) }
}

impl vector_TestInfo_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_TestInfo_ptr_7931::__empty(&raw const (*this).__layout_)
    }
}

impl vector_TestPartResult {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_TestPartResult_2622::__empty(&raw const (*this).__layout_)
    }
}

impl vector_TestProperty {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_TestProperty_a912::__empty(&raw const (*this).__layout_)
    }
}

impl vector_TestSuite_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_TestSuite_ptr_2896::__empty(&raw const (*this).__layout_)
    }
}

impl vector_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_1546::__empty(&raw const (*this).__layout_) }
}

impl vector_TraceInfo {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_TraceInfo_allocator_TraceInfo::__empty(&raw const (*this).__layout_)
    }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_EditType_allocator_EditType::__empty(&raw const (*this).__layout_)
    }
}

impl vector_Global_Context {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_Global_Context_b81b::__empty(&raw const (*this).__layout_)
    }
}

impl vector_Entry {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_Entry_allocator_Entry::__empty(&raw const (*this).__layout_)
    }
}

impl vector_TypeDefinition {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_TypeDefinition_c199::__empty(&raw const (*this).__layout_)
    }
}

impl vector_V8URLBreakpoint {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_V8URLBreakpoint_7452::__empty(&raw const (*this).__layout_)
    }
}

impl vector_const_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_dcf4::max_size_4521(*__vector_layout_3f63::__alloc_const(&raw const (*this).__layout_))
            .min(isize::MAX as usize)
    }
}

impl vector_path {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_path::max_size_allocator_path_0(*__vector_layout_path_allocator_path::__alloc_const(
            &raw const (*this).__layout_,
        ))
        .min(isize::MAX as usize)
    }
}

impl vector_pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_1adb::max_size_bb5e(*__vector_layout_67a1::__alloc_const(&raw const (*this).__layout_))
            .min(isize::MAX as usize)
    }
}

impl vector_unique_ptr_SetupGlobalTask {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_5655::max_size_82b1(*__vector_layout_0ef9::__alloc_const(&raw const (*this).__layout_))
            .min(isize::MAX as usize)
    }
}

impl vector_variant_i32_string {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_variant_i32_string::max_size_allocator_variant_i32_string_0(
            *__vector_layout_fd13::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_49ff::max_size_6552(*__vector_layout_10d5::__alloc_const(&raw const (*this).__layout_))
            .min(isize::MAX as usize)
    }
}

impl vector_vector_f64 {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_vector_f64::max_size_allocator_vector_f64_0(
            *__vector_layout_vector_f64_allocator_vector_f64::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_vector_EditType {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_vector_EditType::max_size_allocator_vector_EditType_0(
            *__vector_layout_vector_EditType_b2d1::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_Environment_ptr {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_Environment_ptr::max_size_allocator_Environment_ptr_0(
            *__vector_layout_Environment_ptr_8859::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_TestEventListener_ptr {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_TestEventListener_ptr::max_size_05bc(*__vector_layout_4809::__alloc_const(
            &raw const (*this).__layout_,
        ))
        .min(isize::MAX as usize)
    }
}

impl vector_TestInfo_ptr {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_TestInfo_ptr::max_size_allocator_TestInfo_ptr_0(
            *__vector_layout_TestInfo_ptr_7931::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_TestPartResult {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_TestPartResult::max_size_allocator_TestPartResult_0(
            *__vector_layout_TestPartResult_2622::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_TestProperty {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_TestProperty::max_size_allocator_TestProperty_0(
            *__vector_layout_TestProperty_a912::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_TestSuite_ptr {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_TestSuite_ptr::max_size_allocator_TestSuite_ptr_0(
            *__vector_layout_TestSuite_ptr_2896::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_ExpectationBase_ptr::max_size_allocator_ExpectationBase_ptr_0(
            *__vector_layout_1546::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_TraceInfo {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_TraceInfo::max_size_allocator_TraceInfo_0(
            *__vector_layout_TraceInfo_allocator_TraceInfo::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_EditType::max_size_allocator_EditType_0(
            *__vector_layout_EditType_allocator_EditType::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_Global_Context {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_Global_Context::max_size_allocator_Global_Context_0(
            *__vector_layout_Global_Context_b81b::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_Entry {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_Entry::max_size_allocator_Entry_0(
            *__vector_layout_Entry_allocator_Entry::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_V8URLBreakpoint {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_V8URLBreakpoint::max_size_allocator_V8URLBreakpoint_0(
            *__vector_layout_V8URLBreakpoint_7452::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_pair_usize_usize {
    //
    // element access
    //
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut pair_usize_usize {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_pair_usize_usize_8f97::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_variant_i32_string {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut variant_i32_string {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_fd13::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_vector_f64 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut vector_f64 {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_vector_f64_allocator_vector_f64::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_vector_EditType {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut vector_EditType {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_vector_EditType_b2d1::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_TestEventListener_ptr {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut *mut TestEventListener {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_4809::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_TestInfo_ptr {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut *mut TestInfo {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_TestInfo_ptr_7931::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_TestSuite_ptr {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut *mut TestSuite {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_TestSuite_ptr_2896::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_TraceInfo {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut TraceInfo {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_TraceInfo_allocator_TraceInfo::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut EditType {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_EditType_allocator_EditType::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_Entry {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __n: usize) -> *mut InstructionStatistics_Entry {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:415: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_Entry_allocator_Entry::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }
}

impl vector_b99f {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const *const MatcherDescriberInterface {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:420: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_9320::__begin_ptr_const(&raw const (*this).__layout_).add(__n)
    }
}

impl vector_TestInfo_ptr {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const *mut TestInfo {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:420: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_TestInfo_ptr_7931::__begin_ptr_const(&raw const (*this).__layout_).add(__n)
    }
}

impl vector_TestPartResult {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const TestPartResult {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:420: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_TestPartResult_2622::__begin_ptr_const(&raw const (*this).__layout_).add(__n)
    }
}

impl vector_TestSuite_ptr {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const *mut TestSuite {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:420: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_TestSuite_ptr_2896::__begin_ptr_const(&raw const (*this).__layout_).add(__n)
    }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __n: usize) -> *const EditType {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:420: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_EditType_allocator_EditType::__begin_ptr_const(&raw const (*this).__layout_).add(__n)
    }
}

impl GlobalTrace {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const GlobalTraceEntry {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:420: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_GlobalTraceEntry_813c::__begin_ptr_const(&raw const (*this).__layout_).add(__n)
    }
}

impl MemoryTrace {
    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const MemoryTraceEntry {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:420: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_MemoryTraceEntry_2cb3::__begin_ptr_const(&raw const (*this).__layout_).add(__n)
    }
}

impl vector_TestPartResult {
    #[inline]
    pub unsafe fn at(this: *const Self, __n: usize) -> *const TestPartResult {
        if __n >= Self::size(this) {
            Self::__throw_out_of_range();
        }
        __vector_layout_TestPartResult_2622::__begin_ptr_const(&raw const (*this).__layout_).add(__n)
    }
}

impl vector_TestProperty {
    #[inline]
    pub unsafe fn at(this: *const Self, __n: usize) -> *const TestProperty {
        if __n >= Self::size(this) {
            Self::__throw_out_of_range();
        }
        __vector_layout_TestProperty_a912::__begin_ptr_const(&raw const (*this).__layout_).add(__n)
    }
}

impl vector_string {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut string {
        rt::check!(
            !Self::__Cr_empty_const_18faa(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:435: libc++ Hardening assertion !empty() failed: front() called on an empty vector\n"
                    .as_ptr()
            )
        );
        __vector_layout_string_allocator_string::__Cr___begin_ptr_2b3a1(&raw mut (*this).__layout_)
    }
}

impl vector_const_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *const ExpectationBase {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_path {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut path {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut pair_WasmValue_WasmValue {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_unique_ptr_SetupGlobalTask {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut unique_ptr_SetupGlobalTask {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_variant_i32_string {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut variant_i32_string {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut variant_WasmValue_PrintSymbol {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_Environment_ptr {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut Environment {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_TestEventListener_ptr {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut TestEventListener {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_TestInfo_ptr {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut TestInfo {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_TestPartResult {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut TestPartResult {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_TestProperty {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut TestProperty {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_TestSuite_ptr {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut TestSuite {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut ExpectationBase {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_TraceInfo {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut TraceInfo {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut EditType {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_Global_Context {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut Global_Context {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_Entry {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut InstructionStatistics_Entry {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_TypeDefinition {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut TypeDefinition {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_V8URLBreakpoint {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut V8URLBreakpoint {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl __Cr_vector_u16_afb8d {
    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const u16 {
        __Cr___vector_layout_u16_allocator_u16_7021b::__data_const(&raw const (*this).__layout_)
    }
}

impl vector_const_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *const *const ExpectationBase) {
        Self::emplace_back_ExpectationBase_ptr_ref(this, __x);
    }
}

impl vector_path {
    #[inline]
    pub unsafe fn __Cr_push_back_path_ref_ae2ab(this: *mut Self, __x: *const path) {
        Self::emplace_back_path_ref(this, __x);
    }
}

impl vector_Environment_ptr {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *const *mut Environment) {
        Self::emplace_back_Environment_ptr_ref(this, __x);
    }
}

impl vector_TestEventListener_ptr {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *const *mut TestEventListener) {
        Self::emplace_back_TestEventListener_ptr_ref(this, __x);
    }
}

impl vector_TestInfo_ptr {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *const *mut TestInfo) {
        Self::emplace_back_TestInfo_ptr_ref(this, __x);
    }
}

impl vector_TestPartResult {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *const TestPartResult) {
        Self::emplace_back_TestPartResult_ref(this, __x);
    }
}

impl vector_TestProperty {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *const TestProperty) {
        Self::emplace_back_TestProperty_ref(this, __x);
    }
}

impl vector_TestSuite_ptr {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *const *mut TestSuite) {
        Self::emplace_back_TestSuite_ptr_ref(this, __x);
    }
}

impl vector_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *const *mut ExpectationBase) {
        Self::emplace_back_ExpectationBase_ptr_ref(this, __x);
    }
}

impl vector_TraceInfo {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *const TraceInfo) { Self::emplace_back_TraceInfo_ref(this, __x); }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *const EditType) { Self::emplace_back_EditType_ref(this, __x); }
}

impl vector_Entry {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *const InstructionStatistics_Entry) {
        Self::emplace_back_Entry_ref(this, __x);
    }
}

impl vector_TypeDefinition {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *const TypeDefinition) {
        Self::emplace_back_TypeDefinition_ref(this, __x);
    }
}

impl vector_V8URLBreakpoint {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *const V8URLBreakpoint) {
        Self::emplace_back_V8URLBreakpoint_ref(this, __x);
    }
}

impl vector_path {
    #[inline]
    pub unsafe fn __Cr_push_back_path_ref_0d3a2(this: *mut Self, __x: *mut path) { Self::emplace_back_path(this, __x); }
}

impl vector_variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut variant_WasmValue_PrintSymbol) {
        Self::emplace_back_variant_WasmValue_PrintSymbol(this, __x);
    }
}

impl vector_WasmDataSegment {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut WasmDataSegment) {
        Self::emplace_back_WasmDataSegment(this, __x);
    }
}

impl vector_const_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_ExpectationBase_ptr_ref(
        this: *mut Self,
        __args: *const *const ExpectationBase,
    ) {
        let mut tx = vector_const_ExpectationBase_ptr__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_dcf4::construct_3681(
            *__vector_layout_3f63::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_path {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_path_ref(this: *mut Self, __args: *const path) {
        let mut tx = vector_path__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_path::construct_path_path_ref_0(
            *__vector_layout_path_allocator_path::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }

    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_path(this: *mut Self, __args: *mut path) {
        let mut tx = vector_path__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_path::construct_path_path_0(
            *__vector_layout_path_allocator_path::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_WasmValue_WasmValue(
        this: *mut Self,
        __args: *mut WasmValue,
        __args_2: *mut WasmValue,
    ) {
        let mut tx = vector_pair_WasmValue_WasmValue__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_1adb::construct_f56b(
            *__vector_layout_67a1::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            __args,
            __args_2,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_unique_ptr_SetupGlobalTask {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_ConsoleExtension_ptr(
        this: *mut Self,
        __args: *mut *mut ConsoleExtension,
    ) {
        let mut tx = vector_unique_ptr_SetupGlobalTask__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_5655::construct_3dca(
            *__vector_layout_0ef9::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }

    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_GlobalToStringTagExtension_ptr(
        this: *mut Self,
        __args: *mut *mut GlobalToStringTagExtension,
    ) {
        let mut tx = vector_unique_ptr_SetupGlobalTask__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_5655::construct_808b(
            *__vector_layout_0ef9::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }

    #[inline]
    pub unsafe fn __Cr___emplace_back_assume_capacity_InspectorExtension_ptr_InspectorExtension_ptr_ref_473_d0e43(
        this: *mut Self,
        __args: *mut *mut InspectorExtension,
    ) {
        let mut tx = vector_unique_ptr_SetupGlobalTask__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_5655::construct_ad1b(
            *__vector_layout_0ef9::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }

    #[inline]
    pub unsafe fn __Cr___emplace_back_assume_capacity_InspectorExtension_ptr_InspectorExtension_ptr_ref_473_6da77(
        this: *mut Self,
        __args: *mut *mut crate::test_::fuzzer::inspector_fuzzer::InspectorExtension,
    ) {
        let mut tx = vector_unique_ptr_SetupGlobalTask__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_5655::construct_0199(
            *__vector_layout_0ef9::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }

    #[inline]
    pub unsafe fn __Cr___emplace_back_assume_capacity_UtilsExtension_ptr_UtilsExtension_ptr_ref_473_1cf4d(
        this: *mut Self,
        __args: *mut *mut UtilsExtension,
    ) {
        let mut tx = vector_unique_ptr_SetupGlobalTask__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_5655::construct_17ae(
            *__vector_layout_0ef9::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }

    #[inline]
    pub unsafe fn __Cr___emplace_back_assume_capacity_UtilsExtension_ptr_UtilsExtension_ptr_ref_473_23d9b(
        this: *mut Self,
        __args: *mut *mut crate::test_::fuzzer::inspector_fuzzer::UtilsExtension,
    ) {
        let mut tx = vector_unique_ptr_SetupGlobalTask__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_5655::construct_1efb(
            *__vector_layout_0ef9::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }

    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_SetTimeoutExtension_ptr(
        this: *mut Self,
        __args: *mut *mut SetTimeoutExtension,
    ) {
        let mut tx = vector_unique_ptr_SetupGlobalTask__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_5655::construct_eff7(
            *__vector_layout_0ef9::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_variant_i32_string {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_const_i8_ptr(this: *mut Self, __args: *mut *const i8) {
        let mut tx = vector_variant_i32_string__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_variant_i32_string::construct_8124(
            *__vector_layout_fd13::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }

    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_i32_ref(this: *mut Self, __args: *mut i32) {
        let mut tx = vector_variant_i32_string__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_variant_i32_string::construct_variant_i32_string_i32_ref_0(
            *__vector_layout_fd13::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_variant_WasmValue_PrintSymbol(
        this: *mut Self,
        __args: *mut variant_WasmValue_PrintSymbol,
    ) {
        let mut tx = vector_variant_WasmValue_PrintSymbol__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_49ff::construct_56a2(
            *__vector_layout_10d5::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_Environment_ptr {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_Environment_ptr_ref(this: *mut Self, __args: *const *mut Environment) {
        let mut tx = vector_Environment_ptr__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_Environment_ptr::construct_Environment_ptr_6b25(
            *__vector_layout_Environment_ptr_8859::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_TestEventListener_ptr {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_TestEventListener_ptr_ref(
        this: *mut Self,
        __args: *const *mut TestEventListener,
    ) {
        let mut tx = vector_TestEventListener_ptr__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_TestEventListener_ptr::construct_ce0f(
            *__vector_layout_4809::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_TestInfo_ptr {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_TestInfo_ptr_ref(this: *mut Self, __args: *const *mut TestInfo) {
        let mut tx = vector_TestInfo_ptr__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_TestInfo_ptr::construct_TestInfo_ptr_TestInfo_ptr_ref_0(
            *__vector_layout_TestInfo_ptr_7931::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_TestPartResult {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_TestPartResult_ref(this: *mut Self, __args: *const TestPartResult) {
        let mut tx = vector_TestPartResult__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_TestPartResult::construct_TestPartResult_042b(
            *__vector_layout_TestPartResult_2622::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_TestProperty {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_TestProperty_ref(this: *mut Self, __args: *const TestProperty) {
        let mut tx = vector_TestProperty__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_TestProperty::construct_TestProperty_TestProperty_ref_0(
            *__vector_layout_TestProperty_a912::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_TestSuite_ptr {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_TestSuite_ptr_ref(this: *mut Self, __args: *const *mut TestSuite) {
        let mut tx = vector_TestSuite_ptr__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_TestSuite_ptr::construct_TestSuite_ptr_7a11(
            *__vector_layout_TestSuite_ptr_2896::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_ExpectationBase_ptr_ref(
        this: *mut Self,
        __args: *const *mut ExpectationBase,
    ) {
        let mut tx = vector_ExpectationBase_ptr__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_ExpectationBase_ptr::construct_0124(
            *__vector_layout_1546::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_TraceInfo {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_TraceInfo_ref(this: *mut Self, __args: *const TraceInfo) {
        let mut tx = vector_TraceInfo__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_TraceInfo::construct_TraceInfo_TraceInfo_ref_0(
            *__vector_layout_TraceInfo_allocator_TraceInfo::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_EditType_ref(this: *mut Self, __args: *const EditType) {
        let mut tx = vector_EditType__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_EditType::construct_EditType_EditType_ref_0(
            *__vector_layout_EditType_allocator_EditType::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_u8 {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_i8(this: *mut Self, __args: *mut i8) {
        let mut tx = vector_u8__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_u8::construct_u8_i8_0(
            *__vector_layout_u8_allocator_u8::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_Global_Context {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_Isolate_ptr_Local_Context_ref(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Local_Context,
    ) {
        let mut tx = vector_Global_Context__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_Global_Context::construct_Global_Context_75ba(
            *__vector_layout_Global_Context_b81b::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            *__args,
            *__args_2,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_Entry {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_Entry_ref(
        this: *mut Self,
        __args: *const InstructionStatistics_Entry,
    ) {
        let mut tx = vector_Entry__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_Entry::construct_Entry_Entry_ref_0(
            *__vector_layout_Entry_allocator_Entry::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_LabelInfo {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_usize_usize_u32(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut usize,
        __args_3: *mut u32,
    ) {
        let mut tx = vector_LabelInfo__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_LabelInfo::construct_LabelInfo_usize_usize_u32_0(
            *__vector_layout_LabelInfo_allocator_LabelInfo::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            *__args,
            *__args_2,
            *__args_3,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_TypeDefinition {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_TypeDefinition_ref(this: *mut Self, __args: *const TypeDefinition) {
        let mut tx = vector_TypeDefinition__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_TypeDefinition::construct_TypeDefinition_6365(
            *__vector_layout_TypeDefinition_c199::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_WasmDataSegment {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_WasmDataSegment(this: *mut Self, __args: *mut WasmDataSegment) {
        let mut tx = vector_WasmDataSegment__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_WasmDataSegment::construct_WasmDataSegment_31cd(
            *__vector_layout_WasmDataSegment_3388::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_WasmTag {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_30dc(
        this: *mut Self,
        __args: *mut *const FunctionSig,
        __args_2: *mut ModuleTypeIndex,
    ) {
        let mut tx = vector_WasmTag__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_WasmTag::construct_WasmTag_7db4(
            *__vector_layout_WasmTag_allocator_WasmTag::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            *__args,
            *__args_2,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_V8URLBreakpoint {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_V8URLBreakpoint_ref(this: *mut Self, __args: *const V8URLBreakpoint) {
        let mut tx = vector_V8URLBreakpoint__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_V8URLBreakpoint::construct_V8URLBreakpoint_d6d4(
            *__vector_layout_V8URLBreakpoint_7452::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_i8 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        Self::__destruct_at_end(this, __vector_layout_i8_allocator_i8::__end_ptr(&raw mut (*this).__layout_).sub(1));
    }
}

impl vector_const_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        Self::__destruct_at_end(this, __vector_layout_3f63::__end_ptr(&raw mut (*this).__layout_).sub(1));
    }
}

impl vector_pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        Self::__destruct_at_end(this, __vector_layout_67a1::__end_ptr(&raw mut (*this).__layout_).sub(1));
    }
}

impl vector_variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        Self::__destruct_at_end(this, __vector_layout_10d5::__end_ptr(&raw mut (*this).__layout_).sub(1));
    }
}

impl vector_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        Self::__destruct_at_end(this, __vector_layout_1546::__end_ptr(&raw mut (*this).__layout_).sub(1));
    }
}

impl vector_TraceInfo {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        Self::__destruct_at_end(
            this,
            __vector_layout_TraceInfo_allocator_TraceInfo::__end_ptr(&raw mut (*this).__layout_).sub(1),
        );
    }
}

impl vector_TestSuite_ptr {
    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        __position: __wrap_iter_const_TestSuite_ptr_ptr,
        __x: *const *mut TestSuite,
    ) -> __wrap_iter_TestSuite_ptr_ptr {
        Self::emplace_TestSuite_ptr_ref(this, __position, __x)
    }
}

impl vector_string {
    #[inline]
    pub unsafe fn __Cr_insert___wrap_iter_const_string_ptr_string_ref_39802(
        this: *mut Self,
        __position: __wrap_iter_const_string_ptr,
        __x: *mut string,
    ) -> __wrap_iter_string_ptr {
        Self::__Cr_emplace_string___wrap_iter_const_string_ptr_string_ref_1140_02295(this, __position, __x)
    }
}

impl vector_const_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_3f63::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_const_void_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(
            this,
            __vector_layout_const_void_ptr_6d95::__begin_ptr(&raw mut (*this).__layout_),
        );
    }
}

impl vector_path {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(
            this,
            __vector_layout_path_allocator_path::__begin_ptr(&raw mut (*this).__layout_),
        );
    }
}

impl vector_pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_67a1::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_shared_ptr_ExpectationBase {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_71b6::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_unique_ptr_SetupGlobalTask {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_0ef9::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_variant_i32_string {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_fd13::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_10d5::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_vector_f64 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(
            this,
            __vector_layout_vector_f64_allocator_vector_f64::__begin_ptr(&raw mut (*this).__layout_),
        );
    }
}

impl vector_vector_EditType {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(
            this,
            __vector_layout_vector_EditType_b2d1::__begin_ptr(&raw mut (*this).__layout_),
        );
    }
}

impl vector_Environment_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(
            this,
            __vector_layout_Environment_ptr_8859::__begin_ptr(&raw mut (*this).__layout_),
        );
    }
}

impl vector_TestEventListener_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_4809::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_TestInfo_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_TestInfo_ptr_7931::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_TestPartResult {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(
            this,
            __vector_layout_TestPartResult_2622::__begin_ptr(&raw mut (*this).__layout_),
        );
    }
}

impl vector_TestProperty {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_TestProperty_a912::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_TestSuite_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_TestSuite_ptr_2896::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_1546::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_4200 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_db6b::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_TraceInfo {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(
            this,
            __vector_layout_TraceInfo_allocator_TraceInfo::__begin_ptr(&raw mut (*this).__layout_),
        );
    }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(
            this,
            __vector_layout_EditType_allocator_EditType::__begin_ptr(&raw mut (*this).__layout_),
        );
    }
}

impl vector_Global_Context {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(
            this,
            __vector_layout_Global_Context_b81b::__begin_ptr(&raw mut (*this).__layout_),
        );
    }
}

impl GlobalTrace {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(
            this,
            __vector_layout_GlobalTraceEntry_813c::__begin_ptr(&raw mut (*this).__layout_),
        );
    }
}

impl vector_Entry {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(
            this,
            __vector_layout_Entry_allocator_Entry::__begin_ptr(&raw mut (*this).__layout_),
        );
    }
}

impl MemoryTrace {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(
            this,
            __vector_layout_MemoryTraceEntry_2cb3::__begin_ptr(&raw mut (*this).__layout_),
        );
    }
}

impl vector_const_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation = __allocate_at_least_7f03(__vector_layout_3f63::__alloc(&raw mut (*this).__layout_), __n);
        __vector_layout_3f63::__set_layout(&raw mut (*this).__layout_, allocation.ptr, 0, allocation.count);
    }
}

impl vector_path {
    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation = __allocate_at_least_allocator_path_bee5(
            __vector_layout_path_allocator_path::__alloc(&raw mut (*this).__layout_),
            __n,
        );
        __vector_layout_path_allocator_path::__set_layout(
            &raw mut (*this).__layout_,
            allocation.ptr,
            0,
            allocation.count,
        );
    }
}

impl vector_pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation = __allocate_at_least_78fe(__vector_layout_67a1::__alloc(&raw mut (*this).__layout_), __n);
        __vector_layout_67a1::__set_layout(&raw mut (*this).__layout_, allocation.ptr, 0, allocation.count);
    }
}

impl vector_variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation = __allocate_at_least_e995(__vector_layout_10d5::__alloc(&raw mut (*this).__layout_), __n);
        __vector_layout_10d5::__set_layout(&raw mut (*this).__layout_, allocation.ptr, 0, allocation.count);
    }
}

impl vector_vector_f64 {
    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation = __allocate_at_least_1b95(
            __vector_layout_vector_f64_allocator_vector_f64::__alloc(&raw mut (*this).__layout_),
            __n,
        );
        __vector_layout_vector_f64_allocator_vector_f64::__set_layout(
            &raw mut (*this).__layout_,
            allocation.ptr,
            0,
            allocation.count,
        );
    }
}

impl vector_vector_EditType {
    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation =
            __allocate_at_least_a4bd(__vector_layout_vector_EditType_b2d1::__alloc(&raw mut (*this).__layout_), __n);
        __vector_layout_vector_EditType_b2d1::__set_layout(
            &raw mut (*this).__layout_,
            allocation.ptr,
            0,
            allocation.count,
        );
    }
}

impl vector_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation = __allocate_at_least_7e04(__vector_layout_1546::__alloc(&raw mut (*this).__layout_), __n);
        __vector_layout_1546::__set_layout(&raw mut (*this).__layout_, allocation.ptr, 0, allocation.count);
    }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation = __allocate_at_least_6619(
            __vector_layout_EditType_allocator_EditType::__alloc(&raw mut (*this).__layout_),
            __n,
        );
        __vector_layout_EditType_allocator_EditType::__set_layout(
            &raw mut (*this).__layout_,
            allocation.ptr,
            0,
            allocation.count,
        );
    }
}

impl vector_V8URLBreakpoint {
    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation =
            __allocate_at_least_1735(__vector_layout_V8URLBreakpoint_7452::__alloc(&raw mut (*this).__layout_), __n);
        __vector_layout_V8URLBreakpoint_7452::__set_layout(
            &raw mut (*this).__layout_,
            allocation.ptr,
            0,
            allocation.count,
        );
    }
}

impl vector_path {
    #[inline]
    pub unsafe fn __init_with_size_const_path_ptr_const_path_ptr(
        this: *mut Self,
        __first: *const path,
        __last: *const path,
        __n: usize,
    ) {
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_310a4);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_6e3f7(
            &raw mut guard,
            vector_path___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_const_path_ptr_const_path_ptr(this, __first, __last, __n);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_310a4::__complete(&raw mut guard);
    }
}

impl vector_pair_u32_u32 {
    #[inline]
    pub unsafe fn __init_with_size_6e11(
        this: *mut Self,
        __first: __map_iterator_51cf,
        __last: __map_iterator_51cf,
        __n: usize,
    ) {
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_b4a1f);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_505c8(
            &raw mut guard,
            vector_pair_u32_u32___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_9cd4(this, __first, __last, __n);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_b4a1f::__complete(&raw mut guard);
    }
}

impl vector_pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn __init_with_size_7d50(
        this: *mut Self,
        __first: *const pair_WasmValue_WasmValue,
        __last: *const pair_WasmValue_WasmValue,
        __n: usize,
    ) {
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_26741);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_5ce4e(
            &raw mut guard,
            vector_pair_WasmValue_WasmValue___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_911b(this, __first, __last, __n);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_26741::__complete(&raw mut guard);
    }
}

impl vector_string {
    #[inline]
    pub unsafe fn __init_with_size_const_i8_ptr_ptr_de8a(
        this: *mut Self,
        __first: *const *const i8,
        __last: *const *const i8,
        __n: usize,
    ) {
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_7df6d);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_0794b(
            &raw mut guard,
            vector_string___destroy_vector::__Cr_new_vector_string_ref_3002e(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_018dc(this, __n);
            Self::__construct_at_end_const_i8_ptr_ptr_e61d(this, __first, __last, __n);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_7df6d::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_size_1b83(
        this: *mut Self,
        __first: __wrap_iter_const_string_ptr,
        __last: __wrap_iter_const_string_ptr,
        __n: usize,
    ) {
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_7df6d);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_0794b(
            &raw mut guard,
            vector_string___destroy_vector::__Cr_new_vector_string_ref_3002e(this),
        );
        if __n > 0 {
            Self::__Cr___vallocate_usize_018dc(this, __n);
            Self::__construct_at_end_24f5(this, __first, __last, __n);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_7df6d::__complete(&raw mut guard);
    }
}

impl vector_variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn __init_with_size_5cc0(
        this: *mut Self,
        __first: *const variant_WasmValue_PrintSymbol,
        __last: *const variant_WasmValue_PrintSymbol,
        __n: usize,
    ) {
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_b4e1f);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_85ffc(
            &raw mut guard,
            vector_variant_WasmValue_PrintSymbol___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_4105(this, __first, __last, __n);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_b4e1f::__complete(&raw mut guard);
    }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn __init_with_size_b39e(
        this: *mut Self,
        __first: *const EditType,
        __last: *const EditType,
        __n: usize,
    ) {
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_88420);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_1840e(
            &raw mut guard,
            vector_EditType___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_fae5(this, __first, __last, __n);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_88420::__complete(&raw mut guard);
    }
}

impl vector_V8URLBreakpoint {
    #[inline]
    pub unsafe fn __init_with_size_63ac(
        this: *mut Self,
        __first: *const V8URLBreakpoint,
        __last: *const V8URLBreakpoint,
        __n: usize,
    ) {
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_6106d);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_6bbaf(
            &raw mut guard,
            vector_V8URLBreakpoint___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_d137(this, __first, __last, __n);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_6106d::__complete(&raw mut guard);
    }
}

impl vector_u8 {
    #[inline]
    pub unsafe fn __init_with_sentinel_0b96(
        this: *mut Self,
        mut __first: istreambuf_iterator_i8,
        __last: istreambuf_iterator_i8,
    ) {
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_eae69);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_062e2(
            &raw mut guard,
            vector_u8___destroy_vector::new(this),
        );
        while !op_eq_i8_char_traits_i8(&raw const __first, &raw const __last) {
            Self::emplace_back_i8(this, &mut istreambuf_iterator_i8::__Cr_op_deref_const_b2eb5(&raw const __first));
            istreambuf_iterator_i8::__Cr_op_inc_76bca(&raw mut __first);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_eae69::__complete(&raw mut guard);
    }
}

impl vector_const_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn __make_iter(
        this: *mut Self,
        __p: *mut *const ExpectationBase,
    ) -> __Cr___wrap_iter_ExpectationBase_ptr_ptr_93d6c {
        __Cr___wrap_iter_ExpectationBase_ptr_ptr_93d6c::new(__p)
    }
}

impl vector_path {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut path) -> __wrap_iter_path_ptr {
        __wrap_iter_path_ptr::new(__p)
    }
}

impl vector_pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn __make_iter(
        this: *mut Self,
        __p: *mut pair_WasmValue_WasmValue,
    ) -> __wrap_iter_pair_WasmValue_WasmValue_ptr {
        __wrap_iter_pair_WasmValue_WasmValue_ptr::new(__p)
    }
}

impl vector_shared_ptr_ExpectationBase {
    #[inline]
    pub unsafe fn __make_iter(
        this: *mut Self,
        __p: *mut shared_ptr_ExpectationBase,
    ) -> __wrap_iter_shared_ptr_ExpectationBase_ptr {
        __wrap_iter_shared_ptr_ExpectationBase_ptr::new(__p)
    }
}

impl vector_unique_ptr_SetupGlobalTask {
    #[inline]
    pub unsafe fn __make_iter(
        this: *mut Self,
        __p: *mut unique_ptr_SetupGlobalTask,
    ) -> __wrap_iter_unique_ptr_SetupGlobalTask_ptr {
        __wrap_iter_unique_ptr_SetupGlobalTask_ptr::new(__p)
    }
}

impl vector_variant_i32_string {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut variant_i32_string) -> __wrap_iter_variant_i32_string_ptr {
        __wrap_iter_variant_i32_string_ptr::new(__p)
    }
}

impl vector_variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut variant_WasmValue_PrintSymbol) -> __wrap_iter_013b {
        __wrap_iter_013b::new(__p)
    }
}

impl vector_Environment_ptr {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut *mut Environment) -> __wrap_iter_Environment_ptr_ptr {
        __wrap_iter_Environment_ptr_ptr::new(__p)
    }
}

impl vector_TestEventListener_ptr {
    #[inline]
    pub unsafe fn __make_iter(
        this: *mut Self,
        __p: *mut *mut TestEventListener,
    ) -> __wrap_iter_TestEventListener_ptr_ptr {
        __wrap_iter_TestEventListener_ptr_ptr::new(__p)
    }
}

impl vector_TestInfo_ptr {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut *mut TestInfo) -> __wrap_iter_TestInfo_ptr_ptr {
        __wrap_iter_TestInfo_ptr_ptr::new_TestInfo_ptr_ptr(__p)
    }
}

impl vector_TestPartResult {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut TestPartResult) -> __wrap_iter_TestPartResult_ptr {
        __wrap_iter_TestPartResult_ptr::new(__p)
    }
}

impl vector_TestProperty {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut TestProperty) -> __wrap_iter_TestProperty_ptr {
        __wrap_iter_TestProperty_ptr::new(__p)
    }
}

impl vector_TestSuite_ptr {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut *mut TestSuite) -> __wrap_iter_TestSuite_ptr_ptr {
        __wrap_iter_TestSuite_ptr_ptr::new(__p)
    }
}

impl vector_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn __make_iter(
        this: *mut Self,
        __p: *mut *mut ExpectationBase,
    ) -> __Cr___wrap_iter_ExpectationBase_ptr_ptr_84665 {
        __Cr___wrap_iter_ExpectationBase_ptr_ptr_84665::new(__p)
    }
}

impl vector_4200 {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut *mut ParameterizedTestSuiteInfoBase) -> __wrap_iter_55e8 {
        __wrap_iter_55e8::new(__p)
    }
}

impl vector_TraceInfo {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut TraceInfo) -> __wrap_iter_TraceInfo_ptr {
        __wrap_iter_TraceInfo_ptr::new(__p)
    }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut EditType) -> __wrap_iter_EditType_ptr {
        __wrap_iter_EditType_ptr::new(__p)
    }
}

impl vector_Global_Context {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut Global_Context) -> __wrap_iter_Global_Context_ptr {
        __wrap_iter_Global_Context_ptr::new(__p)
    }
}

impl vector_Entry {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut InstructionStatistics_Entry) -> __wrap_iter_Entry_ptr {
        __wrap_iter_Entry_ptr::new(__p)
    }
}

impl vector_TypeDefinition {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut TypeDefinition) -> __wrap_iter_TypeDefinition_ptr {
        __wrap_iter_TypeDefinition_ptr::new(__p)
    }
}

impl vector_pair_usize_usize {
    #[inline]
    pub unsafe fn __make_iter_const(
        this: *const Self,
        __p: *const pair_usize_usize,
    ) -> __wrap_iter_const_pair_usize_usize_ptr {
        __wrap_iter_const_pair_usize_usize_ptr::new(__p)
    }
}

impl vector_Environment_ptr {
    #[inline]
    pub unsafe fn __make_iter_const(
        this: *const Self,
        __p: *const *mut Environment,
    ) -> __wrap_iter_const_Environment_ptr_ptr {
        __wrap_iter_const_Environment_ptr_ptr::new(__p)
    }
}

impl vector_TestEventListener_ptr {
    #[inline]
    pub unsafe fn __make_iter_const(
        this: *const Self,
        __p: *const *mut TestEventListener,
    ) -> __wrap_iter_const_TestEventListener_ptr_ptr {
        __wrap_iter_const_TestEventListener_ptr_ptr::new(__p)
    }
}

impl vector_TestInfo_ptr {
    #[inline]
    pub unsafe fn __make_iter_const(
        this: *const Self,
        __p: *const *mut TestInfo,
    ) -> __wrap_iter_const_TestInfo_ptr_ptr {
        __wrap_iter_const_TestInfo_ptr_ptr::new(__p)
    }
}

impl vector_TestPartResult {
    #[inline]
    pub unsafe fn __make_iter_const(
        this: *const Self,
        __p: *const TestPartResult,
    ) -> __wrap_iter_const_TestPartResult_ptr {
        __wrap_iter_const_TestPartResult_ptr::new(__p)
    }
}

impl vector_TestSuite_ptr {
    #[inline]
    pub unsafe fn __make_iter_const(
        this: *const Self,
        __p: *const *mut TestSuite,
    ) -> __wrap_iter_const_TestSuite_ptr_ptr {
        __wrap_iter_const_TestSuite_ptr_ptr::new(__p)
    }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn __make_iter_const(this: *const Self, __p: *const EditType) -> __wrap_iter_const_EditType_ptr {
        __wrap_iter_const_EditType_ptr::new(__p)
    }
}

impl __Cr_vector_u16_afb8d {
    #[inline]
    pub unsafe fn __make_iter_const(this: *const Self, __p: *const u16) -> __Cr___wrap_iter_const_u16_ptr_b8fd7 {
        __Cr___wrap_iter_const_u16_ptr_b8fd7::new(__p)
    }
}

impl vector_TypeDefinition {
    #[inline]
    pub unsafe fn __make_iter_const(
        this: *const Self,
        __p: *const TypeDefinition,
    ) -> __wrap_iter_const_TypeDefinition_ptr {
        __wrap_iter_const_TypeDefinition_ptr::new(__p)
    }
}

impl vector_i8 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut i8) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __new_last);
    }
}

impl vector_const_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *const ExpectationBase) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __new_last);
    }
}

impl vector_pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut pair_WasmValue_WasmValue) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __new_last);
    }
}

impl vector_variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut variant_WasmValue_PrintSymbol) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __new_last);
    }
}

impl vector_TestEventListener_ptr {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut TestEventListener) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __new_last);
    }
}

impl vector_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut ExpectationBase) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __new_last);
    }
}

impl vector_TraceInfo {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut TraceInfo) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __new_last);
    }
}

impl vector_Global_Context {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut Global_Context) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __new_last);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_const_ExpectationBase_ptr__ConstructTransaction {
    pub __v_: *mut vector_const_ExpectationBase_ptr,
    pub __pos_: *mut *const ExpectationBase,
    pub __new_end_: *const *const ExpectationBase,
}

impl rt::Destroy for vector_const_ExpectationBase_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_ExpectationBase_ptr__ConstructTransaction) {
        vector_const_ExpectationBase_ptr__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_path__ConstructTransaction {
    pub __v_: *mut vector_path,
    pub __pos_: *mut path,
    pub __new_end_: *const path,
}

impl rt::Destroy for vector_path__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_path__ConstructTransaction) { vector_path__ConstructTransaction::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_pair_WasmValue_WasmValue__ConstructTransaction {
    pub __v_: *mut vector_pair_WasmValue_WasmValue,
    pub __pos_: *mut pair_WasmValue_WasmValue,
    pub __new_end_: *const pair_WasmValue_WasmValue,
}

impl rt::Destroy for vector_pair_WasmValue_WasmValue__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_WasmValue_WasmValue__ConstructTransaction) {
        vector_pair_WasmValue_WasmValue__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_SetupGlobalTask__ConstructTransaction {
    pub __v_: *mut vector_unique_ptr_SetupGlobalTask,
    pub __pos_: *mut unique_ptr_SetupGlobalTask,
    pub __new_end_: *const unique_ptr_SetupGlobalTask,
}

impl rt::Destroy for vector_unique_ptr_SetupGlobalTask__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_SetupGlobalTask__ConstructTransaction) {
        vector_unique_ptr_SetupGlobalTask__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_variant_i32_string__ConstructTransaction {
    pub __v_: *mut vector_variant_i32_string,
    pub __pos_: *mut variant_i32_string,
    pub __new_end_: *const variant_i32_string,
}

impl rt::Destroy for vector_variant_i32_string__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_variant_i32_string__ConstructTransaction) {
        vector_variant_i32_string__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_variant_WasmValue_PrintSymbol__ConstructTransaction {
    pub __v_: *mut vector_variant_WasmValue_PrintSymbol,
    pub __pos_: *mut variant_WasmValue_PrintSymbol,
    pub __new_end_: *const variant_WasmValue_PrintSymbol,
}

impl rt::Destroy for vector_variant_WasmValue_PrintSymbol__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_variant_WasmValue_PrintSymbol__ConstructTransaction) {
        vector_variant_WasmValue_PrintSymbol__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_vector_f64__ConstructTransaction {
    pub __v_: *mut vector_vector_f64,
    pub __pos_: *mut vector_f64,
    pub __new_end_: *const vector_f64,
}

impl rt::Destroy for vector_vector_f64__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_f64__ConstructTransaction) {
        vector_vector_f64__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_vector_EditType__ConstructTransaction {
    pub __v_: *mut vector_vector_EditType,
    pub __pos_: *mut vector_EditType,
    pub __new_end_: *const vector_EditType,
}

impl rt::Destroy for vector_vector_EditType__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_EditType__ConstructTransaction) {
        vector_vector_EditType__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Environment_ptr__ConstructTransaction {
    pub __v_: *mut vector_Environment_ptr,
    pub __pos_: *mut *mut Environment,
    pub __new_end_: *const *mut Environment,
}

impl rt::Destroy for vector_Environment_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Environment_ptr__ConstructTransaction) {
        vector_Environment_ptr__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TestEventListener_ptr__ConstructTransaction {
    pub __v_: *mut vector_TestEventListener_ptr,
    pub __pos_: *mut *mut TestEventListener,
    pub __new_end_: *const *mut TestEventListener,
}

impl rt::Destroy for vector_TestEventListener_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_TestEventListener_ptr__ConstructTransaction) {
        vector_TestEventListener_ptr__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TestInfo_ptr__ConstructTransaction {
    pub __v_: *mut vector_TestInfo_ptr,
    pub __pos_: *mut *mut TestInfo,
    pub __new_end_: *const *mut TestInfo,
}

impl rt::Destroy for vector_TestInfo_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_TestInfo_ptr__ConstructTransaction) {
        vector_TestInfo_ptr__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TestPartResult__ConstructTransaction {
    pub __v_: *mut vector_TestPartResult,
    pub __pos_: *mut TestPartResult,
    pub __new_end_: *const TestPartResult,
}

impl rt::Destroy for vector_TestPartResult__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_TestPartResult__ConstructTransaction) {
        vector_TestPartResult__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TestProperty__ConstructTransaction {
    pub __v_: *mut vector_TestProperty,
    pub __pos_: *mut TestProperty,
    pub __new_end_: *const TestProperty,
}

impl rt::Destroy for vector_TestProperty__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_TestProperty__ConstructTransaction) {
        vector_TestProperty__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TestSuite_ptr__ConstructTransaction {
    pub __v_: *mut vector_TestSuite_ptr,
    pub __pos_: *mut *mut TestSuite,
    pub __new_end_: *const *mut TestSuite,
}

impl rt::Destroy for vector_TestSuite_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_TestSuite_ptr__ConstructTransaction) {
        vector_TestSuite_ptr__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_ExpectationBase_ptr__ConstructTransaction {
    pub __v_: *mut vector_ExpectationBase_ptr,
    pub __pos_: *mut *mut ExpectationBase,
    pub __new_end_: *const *mut ExpectationBase,
}

impl rt::Destroy for vector_ExpectationBase_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ExpectationBase_ptr__ConstructTransaction) {
        vector_ExpectationBase_ptr__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TraceInfo__ConstructTransaction {
    pub __v_: *mut vector_TraceInfo,
    pub __pos_: *mut TraceInfo,
    pub __new_end_: *const TraceInfo,
}

impl rt::Destroy for vector_TraceInfo__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_TraceInfo__ConstructTransaction) {
        vector_TraceInfo__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_EditType__ConstructTransaction {
    pub __v_: *mut vector_EditType,
    pub __pos_: *mut EditType,
    pub __new_end_: *const EditType,
}

impl rt::Destroy for vector_EditType__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_EditType__ConstructTransaction) {
        vector_EditType__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Global_Context__ConstructTransaction {
    pub __v_: *mut vector_Global_Context,
    pub __pos_: *mut Global_Context,
    pub __new_end_: *const Global_Context,
}

impl rt::Destroy for vector_Global_Context__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Global_Context__ConstructTransaction) {
        vector_Global_Context__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Entry__ConstructTransaction {
    pub __v_: *mut vector_Entry,
    pub __pos_: *mut InstructionStatistics_Entry,
    pub __new_end_: *const InstructionStatistics_Entry,
}

impl rt::Destroy for vector_Entry__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Entry__ConstructTransaction) { vector_Entry__ConstructTransaction::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_V8URLBreakpoint__ConstructTransaction {
    pub __v_: *mut vector_V8URLBreakpoint,
    pub __pos_: *mut V8URLBreakpoint,
    pub __new_end_: *const V8URLBreakpoint,
}

impl rt::Destroy for vector_V8URLBreakpoint__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_V8URLBreakpoint__ConstructTransaction) {
        vector_V8URLBreakpoint__ConstructTransaction::dtor(this)
    }
}

impl vector_const_ExpectationBase_ptr__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_const_ExpectationBase_ptr, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_3f63::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<*const ExpectationBase>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_path__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_path, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_path_allocator_path::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<path>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_pair_WasmValue_WasmValue__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_pair_WasmValue_WasmValue, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_67a1::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<pair_WasmValue_WasmValue>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_unique_ptr_SetupGlobalTask__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_unique_ptr_SetupGlobalTask, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_0ef9::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<unique_ptr_SetupGlobalTask>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_variant_i32_string__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_variant_i32_string, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_fd13::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<variant_i32_string>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_variant_WasmValue_PrintSymbol__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_variant_WasmValue_PrintSymbol, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_10d5::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<variant_WasmValue_PrintSymbol>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_vector_f64__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_vector_f64, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_vector_f64_allocator_vector_f64::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<vector_f64>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_vector_EditType__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_vector_EditType, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_vector_EditType_b2d1::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<vector_EditType>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_Environment_ptr__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_Environment_ptr, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_Environment_ptr_8859::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<*mut Environment>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_TestEventListener_ptr__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_TestEventListener_ptr, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_4809::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<*mut TestEventListener>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_TestInfo_ptr__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_TestInfo_ptr, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_TestInfo_ptr_7931::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<*mut TestInfo>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_TestPartResult__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_TestPartResult, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_TestPartResult_2622::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<TestPartResult>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_TestProperty__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_TestProperty, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_TestProperty_a912::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<TestProperty>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_TestSuite_ptr__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_TestSuite_ptr, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_TestSuite_ptr_2896::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<*mut TestSuite>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_ExpectationBase_ptr__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_ExpectationBase_ptr, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_1546::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<*mut ExpectationBase>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_TraceInfo__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_TraceInfo, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_TraceInfo_allocator_TraceInfo::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<TraceInfo>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_EditType__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_EditType, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_EditType_allocator_EditType::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<EditType>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_Global_Context__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_Global_Context, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_Global_Context_b81b::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<Global_Context>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_Entry__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_Entry, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_Entry_allocator_Entry::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<InstructionStatistics_Entry>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_V8URLBreakpoint__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_V8URLBreakpoint, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_V8URLBreakpoint_7452::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<V8URLBreakpoint>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_const_ExpectationBase_ptr__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_3f63::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const *const ExpectationBase != (*this).__new_end_ {}
    }
}

impl vector_path__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_path_allocator_path::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const path != (*this).__new_end_ {}
    }
}

impl vector_pair_WasmValue_WasmValue__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_67a1::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const pair_WasmValue_WasmValue != (*this).__new_end_ {}
    }
}

impl vector_unique_ptr_SetupGlobalTask__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_0ef9::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const unique_ptr_SetupGlobalTask != (*this).__new_end_ {}
    }
}

impl vector_variant_i32_string__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_fd13::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const variant_i32_string != (*this).__new_end_ {}
    }
}

impl vector_variant_WasmValue_PrintSymbol__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_10d5::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const variant_WasmValue_PrintSymbol != (*this).__new_end_ {}
    }
}

impl vector_vector_f64__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_vector_f64_allocator_vector_f64::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const vector_f64 != (*this).__new_end_ {}
    }
}

impl vector_vector_EditType__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_vector_EditType_b2d1::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const vector_EditType != (*this).__new_end_ {}
    }
}

impl vector_Environment_ptr__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_Environment_ptr_8859::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const *mut Environment != (*this).__new_end_ {}
    }
}

impl vector_TestEventListener_ptr__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_4809::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const *mut TestEventListener != (*this).__new_end_ {}
    }
}

impl vector_TestInfo_ptr__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_TestInfo_ptr_7931::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const *mut TestInfo != (*this).__new_end_ {}
    }
}

impl vector_TestPartResult__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_TestPartResult_2622::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const TestPartResult != (*this).__new_end_ {}
    }
}

impl vector_TestProperty__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_TestProperty_a912::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const TestProperty != (*this).__new_end_ {}
    }
}

impl vector_TestSuite_ptr__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_TestSuite_ptr_2896::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const *mut TestSuite != (*this).__new_end_ {}
    }
}

impl vector_ExpectationBase_ptr__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_1546::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const *mut ExpectationBase != (*this).__new_end_ {}
    }
}

impl vector_TraceInfo__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_TraceInfo_allocator_TraceInfo::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const TraceInfo != (*this).__new_end_ {}
    }
}

impl vector_EditType__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_EditType_allocator_EditType::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const EditType != (*this).__new_end_ {}
    }
}

impl vector_Global_Context__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_Global_Context_b81b::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const Global_Context != (*this).__new_end_ {}
    }
}

impl vector_Entry__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_Entry_allocator_Entry::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const InstructionStatistics_Entry != (*this).__new_end_ {}
    }
}

impl vector_V8URLBreakpoint__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_V8URLBreakpoint_7452::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const V8URLBreakpoint != (*this).__new_end_ {}
    }
}

impl vector_const_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut *const ExpectationBase) {
        let mut soon_to_be_end = __vector_layout_3f63::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_3f63::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_const_void_ptr {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut *const rt::c_void) {
        let mut soon_to_be_end = __vector_layout_const_void_ptr_6d95::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_const_void_ptr_6d95::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_path {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut path) {
        let mut soon_to_be_end = __vector_layout_path_allocator_path::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_path::destroy_path_0(
                *__vector_layout_path_allocator_path::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_path_allocator_path::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut pair_WasmValue_WasmValue) {
        let mut soon_to_be_end = __vector_layout_67a1::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_67a1::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_shared_ptr_ExpectationBase {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut shared_ptr_ExpectationBase) {
        let mut soon_to_be_end = __vector_layout_71b6::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_d4f3::destroy_shared_ptr_ExpectationBase_0(
                *__vector_layout_71b6::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_71b6::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_SetupGlobalTask {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_SetupGlobalTask) {
        let mut soon_to_be_end = __vector_layout_0ef9::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_5655::destroy_unique_ptr_SetupGlobalTask_0(
                *__vector_layout_0ef9::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_0ef9::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_variant_i32_string {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut variant_i32_string) {
        let mut soon_to_be_end = __vector_layout_fd13::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_variant_i32_string::destroy_variant_i32_string_0(
                *__vector_layout_fd13::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_fd13::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut variant_WasmValue_PrintSymbol) {
        let mut soon_to_be_end = __vector_layout_10d5::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_10d5::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_vector_f64 {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut vector_f64) {
        let mut soon_to_be_end = __vector_layout_vector_f64_allocator_vector_f64::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_vector_f64::destroy_vector_f64_0(
                *__vector_layout_vector_f64_allocator_vector_f64::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_vector_f64_allocator_vector_f64::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }
}

impl vector_vector_EditType {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut vector_EditType) {
        let mut soon_to_be_end = __vector_layout_vector_EditType_b2d1::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_vector_EditType::destroy_vector_EditType_0(
                *__vector_layout_vector_EditType_b2d1::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_vector_EditType_b2d1::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_Environment_ptr {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut *mut Environment) {
        let mut soon_to_be_end = __vector_layout_Environment_ptr_8859::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_Environment_ptr_8859::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_TestEventListener_ptr {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut *mut TestEventListener) {
        let mut soon_to_be_end = __vector_layout_4809::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_4809::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_TestInfo_ptr {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut *mut TestInfo) {
        let mut soon_to_be_end = __vector_layout_TestInfo_ptr_7931::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_TestInfo_ptr_7931::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_TestPartResult {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut TestPartResult) {
        let mut soon_to_be_end = __vector_layout_TestPartResult_2622::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_TestPartResult::destroy_TestPartResult_0(
                *__vector_layout_TestPartResult_2622::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_TestPartResult_2622::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_TestProperty {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut TestProperty) {
        let mut soon_to_be_end = __vector_layout_TestProperty_a912::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_TestProperty::destroy_TestProperty_0(
                *__vector_layout_TestProperty_a912::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_TestProperty_a912::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_TestSuite_ptr {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut *mut TestSuite) {
        let mut soon_to_be_end = __vector_layout_TestSuite_ptr_2896::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_TestSuite_ptr_2896::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut *mut ExpectationBase) {
        let mut soon_to_be_end = __vector_layout_1546::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_1546::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_4200 {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut *mut ParameterizedTestSuiteInfoBase) {
        let mut soon_to_be_end = __vector_layout_db6b::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_db6b::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_TraceInfo {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut TraceInfo) {
        let mut soon_to_be_end = __vector_layout_TraceInfo_allocator_TraceInfo::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_TraceInfo::destroy_TraceInfo_0(
                *__vector_layout_TraceInfo_allocator_TraceInfo::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_TraceInfo_allocator_TraceInfo::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut EditType) {
        let mut soon_to_be_end = __vector_layout_EditType_allocator_EditType::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_EditType_allocator_EditType::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_Global_Context {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut Global_Context) {
        let mut soon_to_be_end = __vector_layout_Global_Context_b81b::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_Global_Context::destroy_Global_Context_0(
                *__vector_layout_Global_Context_b81b::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_Global_Context_b81b::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl GlobalTrace {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut GlobalTraceEntry) {
        let mut soon_to_be_end = __vector_layout_GlobalTraceEntry_813c::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_GlobalTraceEntry_813c::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_Entry {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut InstructionStatistics_Entry) {
        let mut soon_to_be_end = __vector_layout_Entry_allocator_Entry::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_Entry_allocator_Entry::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl MemoryTrace {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut MemoryTraceEntry) {
        let mut soon_to_be_end = __vector_layout_MemoryTraceEntry_2cb3::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_MemoryTraceEntry_2cb3::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_i32 {
    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __c: *mut Self) {
        Self::__move_assign_alloc_true_type(this, __c, rt::zeroed!(true_type));
    }
}

impl vector_path {
    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __c: *mut Self) {
        Self::__move_assign_alloc_true_type(this, __c, rt::zeroed!(true_type));
    }
}

impl __Cr_vector_u16_afb8d {
    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __c: *mut Self) {
        Self::__move_assign_alloc_true_type(this, __c, rt::zeroed!(true_type));
    }
}

impl vector_const_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_path {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_unique_ptr_SetupGlobalTask {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_variant_i32_string {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_vector_f64 {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_vector_EditType {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_Environment_ptr {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_TestEventListener_ptr {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_TestInfo_ptr {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_TestPartResult {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_TestProperty {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_TestSuite_ptr {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_TraceInfo {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_Global_Context {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_Entry {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_V8URLBreakpoint {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_TestPartResult {
    #[inline]
    pub unsafe fn __throw_out_of_range() -> ! { __Cr___throw_out_of_range_i8_ptr_e8486(c"vector".as_ptr()) }
}

impl vector_TestProperty {
    #[inline]
    pub unsafe fn __throw_out_of_range() -> ! { __Cr___throw_out_of_range_i8_ptr_e8486(c"vector".as_ptr()) }
}

impl vector_i32 {
    #[inline]
    pub unsafe fn __move_assign_alloc_true_type(this: *mut Self, __c: *mut Self, p2: true_type) {}
}

impl vector_path {
    #[inline]
    pub unsafe fn __move_assign_alloc_true_type(this: *mut Self, __c: *mut Self, p2: true_type) {}
}

impl __Cr_vector_u16_afb8d {
    #[inline]
    pub unsafe fn __move_assign_alloc_true_type(this: *mut Self, __c: *mut Self, p2: true_type) {}
}

impl vector_const_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn __add_alignment_assumption_ExpectationBase_ptr_ptr_0(
        __p: *mut *const ExpectationBase,
    ) -> *mut *const ExpectationBase {
        __p
    }
}

impl vector_path {
    #[inline]
    pub unsafe fn __add_alignment_assumption_path_ptr_0(__p: *mut path) -> *mut path { __p }
}

impl vector_pair_usize_usize {
    #[inline]
    pub unsafe fn __add_alignment_assumption_const_pair_usize_usize_ptr_0(
        __p: *const pair_usize_usize,
    ) -> *const pair_usize_usize {
        __p
    }
}

impl vector_pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn __add_alignment_assumption_pair_WasmValue_WasmValue_ptr_0(
        __p: *mut pair_WasmValue_WasmValue,
    ) -> *mut pair_WasmValue_WasmValue {
        __p
    }
}

impl vector_shared_ptr_ExpectationBase {
    #[inline]
    pub unsafe fn __add_alignment_assumption_shared_ptr_ExpectationBase_ptr_0(
        __p: *mut shared_ptr_ExpectationBase,
    ) -> *mut shared_ptr_ExpectationBase {
        __p
    }
}

impl vector_unique_ptr_SetupGlobalTask {
    #[inline]
    pub unsafe fn __add_alignment_assumption_unique_ptr_SetupGlobalTask_ptr_0(
        __p: *mut unique_ptr_SetupGlobalTask,
    ) -> *mut unique_ptr_SetupGlobalTask {
        __p
    }
}

impl vector_variant_i32_string {
    #[inline]
    pub unsafe fn __add_alignment_assumption_variant_i32_string_ptr_0(
        __p: *mut variant_i32_string,
    ) -> *mut variant_i32_string {
        __p
    }
}

impl vector_variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn __add_alignment_assumption_7623(
        __p: *mut variant_WasmValue_PrintSymbol,
    ) -> *mut variant_WasmValue_PrintSymbol {
        __p
    }
}

impl vector_Environment_ptr {
    #[inline]
    pub unsafe fn __add_alignment_assumption_Environment_ptr_ptr_0(
        __p: *mut *mut Environment,
    ) -> *mut *mut Environment {
        __p
    }

    #[inline]
    pub unsafe fn __add_alignment_assumption_const_Environment_ptr_ptr_0(
        __p: *const *mut Environment,
    ) -> *const *mut Environment {
        __p
    }
}

impl vector_TestEventListener_ptr {
    #[inline]
    pub unsafe fn __add_alignment_assumption_TestEventListener_ptr_ptr_0(
        __p: *mut *mut TestEventListener,
    ) -> *mut *mut TestEventListener {
        __p
    }

    #[inline]
    pub unsafe fn __add_alignment_assumption_5e03(__p: *const *mut TestEventListener) -> *const *mut TestEventListener {
        __p
    }
}

impl vector_TestInfo_ptr {
    #[inline]
    pub unsafe fn __add_alignment_assumption_TestInfo_ptr_ptr_0(__p: *mut *mut TestInfo) -> *mut *mut TestInfo { __p }

    #[inline]
    pub unsafe fn __add_alignment_assumption_const_TestInfo_ptr_ptr_0(
        __p: *const *mut TestInfo,
    ) -> *const *mut TestInfo {
        __p
    }
}

impl vector_TestPartResult {
    #[inline]
    pub unsafe fn __add_alignment_assumption_const_TestPartResult_ptr_0(
        __p: *const TestPartResult,
    ) -> *const TestPartResult {
        __p
    }

    #[inline]
    pub unsafe fn __add_alignment_assumption_TestPartResult_ptr_0(__p: *mut TestPartResult) -> *mut TestPartResult {
        __p
    }
}

impl vector_TestProperty {
    #[inline]
    pub unsafe fn __add_alignment_assumption_TestProperty_ptr_0(__p: *mut TestProperty) -> *mut TestProperty { __p }
}

impl vector_TestSuite_ptr {
    #[inline]
    pub unsafe fn __add_alignment_assumption_TestSuite_ptr_ptr_0(__p: *mut *mut TestSuite) -> *mut *mut TestSuite {
        __p
    }

    #[inline]
    pub unsafe fn __add_alignment_assumption_const_TestSuite_ptr_ptr_0(
        __p: *const *mut TestSuite,
    ) -> *const *mut TestSuite {
        __p
    }
}

impl vector_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn __add_alignment_assumption_ExpectationBase_ptr_ptr_0(
        __p: *mut *mut ExpectationBase,
    ) -> *mut *mut ExpectationBase {
        __p
    }
}

impl vector_4200 {
    #[inline]
    pub unsafe fn __add_alignment_assumption_a677(
        __p: *mut *mut ParameterizedTestSuiteInfoBase,
    ) -> *mut *mut ParameterizedTestSuiteInfoBase {
        __p
    }
}

impl vector_TraceInfo {
    #[inline]
    pub unsafe fn __add_alignment_assumption_TraceInfo_ptr_0(__p: *mut TraceInfo) -> *mut TraceInfo { __p }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn __add_alignment_assumption_const_EditType_ptr_0(__p: *const EditType) -> *const EditType { __p }

    #[inline]
    pub unsafe fn __add_alignment_assumption_EditType_ptr_0(__p: *mut EditType) -> *mut EditType { __p }
}

impl __Cr_vector_u16_afb8d {
    #[inline]
    pub unsafe fn __add_alignment_assumption_const_u16_ptr_0(__p: *const u16) -> *const u16 { __p }
}

impl vector_Global_Context {
    #[inline]
    pub unsafe fn __add_alignment_assumption_Global_Context_ptr_0(__p: *mut Global_Context) -> *mut Global_Context {
        __p
    }
}

impl vector_Entry {
    #[inline]
    pub unsafe fn __add_alignment_assumption_Entry_ptr_0(
        __p: *mut InstructionStatistics_Entry,
    ) -> *mut InstructionStatistics_Entry {
        __p
    }
}

impl vector_TypeDefinition {
    #[inline]
    pub unsafe fn __add_alignment_assumption_const_TypeDefinition_ptr_0(
        __p: *const TypeDefinition,
    ) -> *const TypeDefinition {
        __p
    }

    #[inline]
    pub unsafe fn __add_alignment_assumption_TypeDefinition_ptr_0(__p: *mut TypeDefinition) -> *mut TypeDefinition {
        __p
    }
}

impl vector_i8 {
    #[inline]
    pub unsafe fn __vdeallocate(this: *mut Self) {
        if !__vector_layout_i8_allocator_i8::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::clear(this);
            allocator_traits_allocator_i8::__Cr_deallocate_allocator_i8_ref_i8_ptr_usize_a2f17(
                __vector_layout_i8_allocator_i8::__alloc(&raw mut (*this).__layout_),
                __vector_layout_i8_allocator_i8::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_i8_allocator_i8::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }
}

impl vector_i32 {
    #[inline]
    pub unsafe fn __vdeallocate(this: *mut Self) {
        if !__vector_layout_i32_allocator_i32::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::clear(this);
            allocator_traits_allocator_i32::deallocate(
                __vector_layout_i32_allocator_i32::__alloc(&raw mut (*this).__layout_),
                __vector_layout_i32_allocator_i32::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_i32_allocator_i32::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }
}

impl vector_path {
    #[inline]
    pub unsafe fn __vdeallocate(this: *mut Self) {
        if !__vector_layout_path_allocator_path::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::clear(this);
            allocator_traits_allocator_path::deallocate(
                __vector_layout_path_allocator_path::__alloc(&raw mut (*this).__layout_),
                __vector_layout_path_allocator_path::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_path_allocator_path::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }
}

impl __Cr_vector_u16_afb8d {
    #[inline]
    pub unsafe fn __vdeallocate(this: *mut Self) {
        if !__Cr___vector_layout_u16_allocator_u16_7021b::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::clear(this);
            __Cr_allocator_traits_allocator_u16_78224::deallocate(
                __Cr___vector_layout_u16_allocator_u16_7021b::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_u16_allocator_u16_7021b::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __Cr___vector_layout_u16_allocator_u16_7021b::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }
}

impl vector_const_ExpectationBase_ptr {
    //  Precondition:  __new_size > capacity()
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_path {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_unique_ptr_SetupGlobalTask {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_variant_i32_string {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_Environment_ptr {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_TestEventListener_ptr {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_TestInfo_ptr {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_TestPartResult {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_TestProperty {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_TestSuite_ptr {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_TraceInfo {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_Global_Context {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_Entry {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_V8URLBreakpoint {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_f64 {
    //  Default constructs __n objects starting at __layout_.__end_ptr()
    //  throws if construction throws
    //  Precondition:  __n > 0
    //  Precondition:  size() + __n <= capacity()
    //  Postcondition:  size() == size() + __n
    #[inline]
    pub unsafe fn __construct_at_end(this: *mut Self, __n: usize) {
        let mut tx = vector_f64__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const f64 != new_end {
            allocator_traits_allocator_f64::construct_f64_0(
                *__vector_layout_f64_allocator_f64::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn __construct_at_end(this: *mut Self, __n: usize) {
        let mut tx = vector_EditType__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const EditType != new_end {
            allocator_traits_allocator_EditType::construct_EditType_0(
                *__vector_layout_EditType_allocator_EditType::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_i8 {
    //  Copy constructs __n objects starting at __layout_.__end_ptr() from __x
    //  throws if construction throws
    //  Precondition:  __n > 0
    //  Precondition:  size() + __n <= capacity()
    //  Postcondition:  size() == old size() + __n
    //  Postcondition:  [i] == __x for all i in [size() - __n, __n)
    #[inline]
    pub unsafe fn __construct_at_end_i8_ref(this: *mut Self, __n: usize, __x: *const i8) {
        let mut tx = vector_i8__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const i8 != new_end {
            allocator_traits_allocator_i8::construct_i8_i8_ref_0(
                *__vector_layout_i8_allocator_i8::__alloc(&raw mut (*this).__layout_),
                pos,
                *__x,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_const_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn __construct_at_end(this: *mut Self, __n: usize, __x: *const *const ExpectationBase) {
        let mut tx = vector_const_ExpectationBase_ptr__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const *const ExpectationBase != new_end {
            allocator_traits_dcf4::construct_3681(
                *__vector_layout_3f63::__alloc(&raw mut (*this).__layout_),
                pos,
                *__x,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_vector_f64 {
    #[inline]
    pub unsafe fn __construct_at_end(this: *mut Self, __n: usize, __x: *const vector_f64) {
        let mut tx = vector_vector_f64__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const vector_f64 != new_end {
            allocator_traits_allocator_vector_f64::construct_vector_f64_vector_f64_ref_0(
                *__vector_layout_vector_f64_allocator_vector_f64::__alloc(&raw mut (*this).__layout_),
                pos,
                __x,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_vector_EditType {
    #[inline]
    pub unsafe fn __construct_at_end(this: *mut Self, __n: usize, __x: *const vector_EditType) {
        let mut tx = vector_vector_EditType__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const vector_EditType != new_end {
            allocator_traits_allocator_vector_EditType::construct_vector_EditType_9c78(
                *__vector_layout_vector_EditType_b2d1::__alloc(&raw mut (*this).__layout_),
                pos,
                __x,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn __construct_at_end(this: *mut Self, __n: usize, __x: *const *mut ExpectationBase) {
        let mut tx = vector_ExpectationBase_ptr__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const *mut ExpectationBase != new_end {
            allocator_traits_allocator_ExpectationBase_ptr::construct_0124(
                *__vector_layout_1546::__alloc(&raw mut (*this).__layout_),
                pos,
                *__x,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_path {
    #[inline]
    pub unsafe fn __construct_at_end_const_path_ptr_const_path_ptr(
        this: *mut Self,
        __first: *const path,
        __last: *const path,
        __n: usize,
    ) {
        let mut tx = vector_path__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_path_5d47(
            __vector_layout_path_allocator_path::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_pair_u32_u32 {
    #[inline]
    pub unsafe fn __construct_at_end_9cd4(
        this: *mut Self,
        __first: __map_iterator_51cf,
        __last: __map_iterator_51cf,
        __n: usize,
    ) {
        let mut tx = vector_pair_u32_u32__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_aceb(
            __vector_layout_pair_u32_u32_a58c::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn __construct_at_end_911b(
        this: *mut Self,
        __first: *const pair_WasmValue_WasmValue,
        __last: *const pair_WasmValue_WasmValue,
        __n: usize,
    ) {
        let mut tx = vector_pair_WasmValue_WasmValue__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_9f9a(
            __vector_layout_67a1::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_string {
    #[inline]
    pub unsafe fn __construct_at_end_const_i8_ptr_ptr_e61d(
        this: *mut Self,
        __first: *const *const i8,
        __last: *const *const i8,
        __n: usize,
    ) {
        let mut tx = vector_string__ConstructTransaction::__Cr_new_vector_string_ref_usize_58953(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_string_4723(
            __vector_layout_string_allocator_string::__Cr___alloc_24f59(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn __construct_at_end_4105(
        this: *mut Self,
        __first: *const variant_WasmValue_PrintSymbol,
        __last: *const variant_WasmValue_PrintSymbol,
        __n: usize,
    ) {
        let mut tx = vector_variant_WasmValue_PrintSymbol__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_6e7b(
            *__vector_layout_10d5::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn __construct_at_end_fae5(
        this: *mut Self,
        __first: *const EditType,
        __last: *const EditType,
        __n: usize,
    ) {
        let mut tx = vector_EditType__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_161c(
            *__vector_layout_EditType_allocator_EditType::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_V8URLBreakpoint {
    #[inline]
    pub unsafe fn __construct_at_end_d137(
        this: *mut Self,
        __first: *const V8URLBreakpoint,
        __last: *const V8URLBreakpoint,
        __n: usize,
    ) {
        let mut tx = vector_V8URLBreakpoint__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_575d(
            *__vector_layout_V8URLBreakpoint_7452::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_unique_ptr_SetupGlobalTask {
    #[inline]
    pub unsafe fn new_vector_unique_ptr_SetupGlobalTask_ref(__x: *mut Self) -> Self {
        Self { __layout_: __vector_layout_0ef9::new___vector_layout_0ef9_ref(&raw mut (*__x).__layout_) }
    }
}

impl vector_variant_i32_string {
    #[inline]
    pub unsafe fn new_vector_variant_i32_string_ref(__x: *mut Self) -> Self {
        Self { __layout_: __vector_layout_fd13::new___vector_layout_fd13_ref(&raw mut (*__x).__layout_) }
    }
}

impl __Cr_vector_u16_afb8d {
    #[inline]
    pub unsafe fn new_vector_u16_ref(__x: *mut Self) -> Self {
        Self {
            __layout_: __Cr___vector_layout_u16_allocator_u16_7021b::new___vector_layout_u16_allocator_u16_ref(
                &raw mut (*__x).__layout_,
            ),
        }
    }
}

impl GlobalTrace {
    #[inline]
    pub unsafe fn new_GlobalTrace_ref(__x: *mut Self) -> Self {
        Self {
            __layout_: __vector_layout_GlobalTraceEntry_813c::new___vector_layout_GlobalTraceEntry_813c_ref(
                &raw mut (*__x).__layout_,
            ),
        }
    }
}

impl MemoryTrace {
    #[inline]
    pub unsafe fn new_MemoryTrace_ref(__x: *mut Self) -> Self {
        Self {
            __layout_: __vector_layout_MemoryTraceEntry_2cb3::new___vector_layout_MemoryTraceEntry_2cb3_ref(
                &raw mut (*__x).__layout_,
            ),
        }
    }
}

impl vector_i32 {
    #[inline]
    pub unsafe fn __move_assign(this: *mut Self, __c: *mut Self, p2: true_type) {
        Self::__vdeallocate(this);
        Self::__move_assign_alloc(this, __c);
        __vector_layout_i32_allocator_i32::__move_assign_without_allocator(
            &raw mut (*this).__layout_,
            &raw mut (*__c).__layout_,
        );
    }
}

impl vector_path {
    #[inline]
    pub unsafe fn __move_assign(this: *mut Self, __c: *mut Self, p2: true_type) {
        Self::__vdeallocate(this);
        Self::__move_assign_alloc(this, __c);
        __vector_layout_path_allocator_path::__move_assign_without_allocator(
            &raw mut (*this).__layout_,
            &raw mut (*__c).__layout_,
        );
    }
}

impl __Cr_vector_u16_afb8d {
    #[inline]
    pub unsafe fn __move_assign(this: *mut Self, __c: *mut Self, p2: true_type) {
        Self::__vdeallocate(this);
        Self::__move_assign_alloc(this, __c);
        __Cr___vector_layout_u16_allocator_u16_7021b::__move_assign_without_allocator(
            &raw mut (*this).__layout_,
            &raw mut (*__c).__layout_,
        );
    }
}

impl vector_i8 {
    #[inline]
    pub unsafe fn assign(this: *mut Self, __n: usize, __u: *const i8) {
        if __n <= Self::capacity(this) {
            let s = Self::size(this);
            fill_n_i8_ptr_usize_i8(
                __vector_layout_i8_allocator_i8::__begin_ptr(&raw mut (*this).__layout_),
                __n.min(s),
                __u,
            );
            if __n > s {
                Self::__construct_at_end_i8_ref(this, __n.wrapping_sub(s), __u);
            } else {
                Self::__destruct_at_end(
                    this,
                    __vector_layout_i8_allocator_i8::__begin_ptr(&raw mut (*this).__layout_).add(__n),
                );
            }
        } else {
            Self::__vdeallocate(this);
            Self::__vallocate(this, Self::__recommend(this, __n));
            Self::__construct_at_end_i8_ref(this, __n, __u);
        }
    }
}

impl vector_pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::local!(v, __split_buffer_b02f);
            __split_buffer_b02f::ctor(
                v,
                __n,
                Self::size(this),
                *__vector_layout_67a1::__alloc(&raw mut (*this).__layout_),
            );
            let ___v = rt::guard(v);
            __vector_layout_67a1::__relocate(&raw mut (*this).__layout_, v);
        }
    }
}

impl vector_Entry {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::local!(v, __split_buffer_Entry_2b20);
            __split_buffer_Entry_2b20::ctor(
                v,
                __n,
                Self::size(this),
                *__vector_layout_Entry_allocator_Entry::__alloc(&raw mut (*this).__layout_),
            );
            let ___v = rt::guard(v);
            __vector_layout_Entry_allocator_Entry::__relocate(&raw mut (*this).__layout_, v);
        }
    }
}

impl vector_WasmFunction {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__throw_length_error();
            }
            rt::local!(v, __split_buffer_WasmFunction_e879);
            __split_buffer_WasmFunction_e879::ctor(
                v,
                __n,
                Self::size(this),
                *__vector_layout_WasmFunction_c549::__alloc(&raw mut (*this).__layout_),
            );
            let ___v = rt::guard(v);
            __vector_layout_WasmFunction_c549::__relocate(&raw mut (*this).__layout_, v);
        }
    }
}

impl vector_const_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_ExpectationBase_ptr_ref(
        this: *mut Self,
        __args: *const ExpectationBase,
    ) -> *mut *const ExpectationBase {
        rt::local!(v, __split_buffer_0811);
        __split_buffer_0811::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_3f63::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_3311::end(v as *mut __split_buffer_size_layout_3311);
        allocator_traits_dcf4::construct_3681(*__vector_layout_3f63::__alloc(&raw mut (*this).__layout_), end, __args);
        end = end.add(1);
        __split_buffer_size_layout_3311::__set_sentinel(v as *mut __split_buffer_size_layout_3311, end);
        __vector_layout_3f63::__relocate(&raw mut (*this).__layout_, v);
        end
    }
}

impl vector_path {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_path_ref(this: *mut Self, __args: *const path) -> *mut path {
        rt::local!(v, __split_buffer_path_62d1);
        __split_buffer_path_62d1::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_path_allocator_path::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_61b9::end(v as *mut __split_buffer_size_layout_61b9);
        allocator_traits_allocator_path::construct_path_path_ref_0(
            *__vector_layout_path_allocator_path::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_61b9::__set_sentinel(v as *mut __split_buffer_size_layout_61b9, end);
        __vector_layout_path_allocator_path::__relocate(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn __emplace_back_slow_path_path(this: *mut Self, __args: *mut path) -> *mut path {
        rt::local!(v, __split_buffer_path_62d1);
        __split_buffer_path_62d1::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_path_allocator_path::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_61b9::end(v as *mut __split_buffer_size_layout_61b9);
        allocator_traits_allocator_path::construct_path_path_0(
            *__vector_layout_path_allocator_path::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_61b9::__set_sentinel(v as *mut __split_buffer_size_layout_61b9, end);
        __vector_layout_path_allocator_path::__relocate(&raw mut (*this).__layout_, v);
        end
    }
}

impl vector_pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_WasmValue_WasmValue(
        this: *mut Self,
        __args: *mut WasmValue,
        __args_2: *mut WasmValue,
    ) -> *mut pair_WasmValue_WasmValue {
        rt::local!(v, __split_buffer_b02f);
        __split_buffer_b02f::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_67a1::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_4e20::end(v as *mut __split_buffer_size_layout_4e20);
        allocator_traits_1adb::construct_f56b(
            *__vector_layout_67a1::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_4e20::__set_sentinel(v as *mut __split_buffer_size_layout_4e20, end);
        __vector_layout_67a1::__relocate(&raw mut (*this).__layout_, v);
        end
    }
}

impl vector_unique_ptr_SetupGlobalTask {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_ConsoleExtension_ptr(
        this: *mut Self,
        __args: *mut *mut ConsoleExtension,
    ) -> *mut unique_ptr_SetupGlobalTask {
        rt::local!(v, __split_buffer_12d3);
        __split_buffer_12d3::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_0ef9::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_1cef::end(v as *mut __split_buffer_size_layout_1cef);
        allocator_traits_5655::construct_3dca(*__vector_layout_0ef9::__alloc(&raw mut (*this).__layout_), end, *__args);
        end = end.add(1);
        __split_buffer_size_layout_1cef::__set_sentinel(v as *mut __split_buffer_size_layout_1cef, end);
        __vector_layout_0ef9::__relocate(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn __emplace_back_slow_path_GlobalToStringTagExtension_ptr(
        this: *mut Self,
        __args: *mut *mut GlobalToStringTagExtension,
    ) -> *mut unique_ptr_SetupGlobalTask {
        rt::local!(v, __split_buffer_12d3);
        __split_buffer_12d3::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_0ef9::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_1cef::end(v as *mut __split_buffer_size_layout_1cef);
        allocator_traits_5655::construct_808b(*__vector_layout_0ef9::__alloc(&raw mut (*this).__layout_), end, *__args);
        end = end.add(1);
        __split_buffer_size_layout_1cef::__set_sentinel(v as *mut __split_buffer_size_layout_1cef, end);
        __vector_layout_0ef9::__relocate(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn __Cr___emplace_back_slow_path_InspectorExtension_ptr_InspectorExtension_ptr_ref_1053_a26e5(
        this: *mut Self,
        __args: *mut *mut InspectorExtension,
    ) -> *mut unique_ptr_SetupGlobalTask {
        rt::local!(v, __split_buffer_12d3);
        __split_buffer_12d3::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_0ef9::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_1cef::end(v as *mut __split_buffer_size_layout_1cef);
        allocator_traits_5655::construct_ad1b(*__vector_layout_0ef9::__alloc(&raw mut (*this).__layout_), end, *__args);
        end = end.add(1);
        __split_buffer_size_layout_1cef::__set_sentinel(v as *mut __split_buffer_size_layout_1cef, end);
        __vector_layout_0ef9::__relocate(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn __Cr___emplace_back_slow_path_InspectorExtension_ptr_InspectorExtension_ptr_ref_1053_8e763(
        this: *mut Self,
        __args: *mut *mut crate::test_::fuzzer::inspector_fuzzer::InspectorExtension,
    ) -> *mut unique_ptr_SetupGlobalTask {
        rt::local!(v, __split_buffer_12d3);
        __split_buffer_12d3::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_0ef9::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_1cef::end(v as *mut __split_buffer_size_layout_1cef);
        allocator_traits_5655::construct_0199(*__vector_layout_0ef9::__alloc(&raw mut (*this).__layout_), end, *__args);
        end = end.add(1);
        __split_buffer_size_layout_1cef::__set_sentinel(v as *mut __split_buffer_size_layout_1cef, end);
        __vector_layout_0ef9::__relocate(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn __Cr___emplace_back_slow_path_UtilsExtension_ptr_UtilsExtension_ptr_ref_1053_bdbc8(
        this: *mut Self,
        __args: *mut *mut UtilsExtension,
    ) -> *mut unique_ptr_SetupGlobalTask {
        rt::local!(v, __split_buffer_12d3);
        __split_buffer_12d3::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_0ef9::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_1cef::end(v as *mut __split_buffer_size_layout_1cef);
        allocator_traits_5655::construct_17ae(*__vector_layout_0ef9::__alloc(&raw mut (*this).__layout_), end, *__args);
        end = end.add(1);
        __split_buffer_size_layout_1cef::__set_sentinel(v as *mut __split_buffer_size_layout_1cef, end);
        __vector_layout_0ef9::__relocate(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn __Cr___emplace_back_slow_path_UtilsExtension_ptr_UtilsExtension_ptr_ref_1053_d275e(
        this: *mut Self,
        __args: *mut *mut crate::test_::fuzzer::inspector_fuzzer::UtilsExtension,
    ) -> *mut unique_ptr_SetupGlobalTask {
        rt::local!(v, __split_buffer_12d3);
        __split_buffer_12d3::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_0ef9::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_1cef::end(v as *mut __split_buffer_size_layout_1cef);
        allocator_traits_5655::construct_1efb(*__vector_layout_0ef9::__alloc(&raw mut (*this).__layout_), end, *__args);
        end = end.add(1);
        __split_buffer_size_layout_1cef::__set_sentinel(v as *mut __split_buffer_size_layout_1cef, end);
        __vector_layout_0ef9::__relocate(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn __emplace_back_slow_path_SetTimeoutExtension_ptr(
        this: *mut Self,
        __args: *mut *mut SetTimeoutExtension,
    ) -> *mut unique_ptr_SetupGlobalTask {
        rt::local!(v, __split_buffer_12d3);
        __split_buffer_12d3::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_0ef9::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_1cef::end(v as *mut __split_buffer_size_layout_1cef);
        allocator_traits_5655::construct_eff7(*__vector_layout_0ef9::__alloc(&raw mut (*this).__layout_), end, *__args);
        end = end.add(1);
        __split_buffer_size_layout_1cef::__set_sentinel(v as *mut __split_buffer_size_layout_1cef, end);
        __vector_layout_0ef9::__relocate(&raw mut (*this).__layout_, v);
        end
    }
}

impl vector_variant_i32_string {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_const_i8_ptr(
        this: *mut Self,
        __args: *mut *const i8,
    ) -> *mut variant_i32_string {
        rt::local!(v, __split_buffer_9f40);
        __split_buffer_9f40::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_fd13::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_5d90::end(v as *mut __split_buffer_size_layout_5d90);
        allocator_traits_allocator_variant_i32_string::construct_8124(
            *__vector_layout_fd13::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_5d90::__set_sentinel(v as *mut __split_buffer_size_layout_5d90, end);
        __vector_layout_fd13::__relocate(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn __emplace_back_slow_path_i32_ref(this: *mut Self, __args: *mut i32) -> *mut variant_i32_string {
        rt::local!(v, __split_buffer_9f40);
        __split_buffer_9f40::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_fd13::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_5d90::end(v as *mut __split_buffer_size_layout_5d90);
        allocator_traits_allocator_variant_i32_string::construct_variant_i32_string_i32_ref_0(
            *__vector_layout_fd13::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_5d90::__set_sentinel(v as *mut __split_buffer_size_layout_5d90, end);
        __vector_layout_fd13::__relocate(&raw mut (*this).__layout_, v);
        end
    }
}

impl vector_variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_variant_WasmValue_PrintSymbol(
        this: *mut Self,
        __args: *mut variant_WasmValue_PrintSymbol,
    ) -> *mut variant_WasmValue_PrintSymbol {
        rt::local!(v, __split_buffer_76a6);
        __split_buffer_76a6::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_10d5::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_6d6d::end(v as *mut __split_buffer_size_layout_6d6d);
        allocator_traits_49ff::construct_56a2(*__vector_layout_10d5::__alloc(&raw mut (*this).__layout_), end, __args);
        end = end.add(1);
        __split_buffer_size_layout_6d6d::__set_sentinel(v as *mut __split_buffer_size_layout_6d6d, end);
        __vector_layout_10d5::__relocate(&raw mut (*this).__layout_, v);
        end
    }
}

impl vector_Environment_ptr {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_Environment_ptr_ref(
        this: *mut Self,
        __args: *mut Environment,
    ) -> *mut *mut Environment {
        rt::local!(v, __split_buffer_Environment_ptr_971a);
        __split_buffer_Environment_ptr_971a::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Environment_ptr_8859::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_7588::end(v as *mut __split_buffer_size_layout_7588);
        allocator_traits_allocator_Environment_ptr::construct_Environment_ptr_6b25(
            *__vector_layout_Environment_ptr_8859::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_7588::__set_sentinel(v as *mut __split_buffer_size_layout_7588, end);
        __vector_layout_Environment_ptr_8859::__relocate(&raw mut (*this).__layout_, v);
        end
    }
}

impl vector_TestEventListener_ptr {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_TestEventListener_ptr_ref(
        this: *mut Self,
        __args: *mut TestEventListener,
    ) -> *mut *mut TestEventListener {
        rt::local!(v, __split_buffer_ea67);
        __split_buffer_ea67::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_4809::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_8acc::end(v as *mut __split_buffer_size_layout_8acc);
        allocator_traits_allocator_TestEventListener_ptr::construct_ce0f(
            *__vector_layout_4809::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_8acc::__set_sentinel(v as *mut __split_buffer_size_layout_8acc, end);
        __vector_layout_4809::__relocate(&raw mut (*this).__layout_, v);
        end
    }
}

impl vector_TestInfo_ptr {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_TestInfo_ptr_ref(
        this: *mut Self,
        __args: *mut TestInfo,
    ) -> *mut *mut TestInfo {
        rt::local!(v, __split_buffer_TestInfo_ptr_630a);
        __split_buffer_TestInfo_ptr_630a::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_TestInfo_ptr_7931::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_7e8f::end(v as *mut __split_buffer_size_layout_7e8f);
        allocator_traits_allocator_TestInfo_ptr::construct_TestInfo_ptr_TestInfo_ptr_ref_0(
            *__vector_layout_TestInfo_ptr_7931::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_7e8f::__set_sentinel(v as *mut __split_buffer_size_layout_7e8f, end);
        __vector_layout_TestInfo_ptr_7931::__relocate(&raw mut (*this).__layout_, v);
        end
    }
}

impl vector_TestPartResult {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_TestPartResult_ref(
        this: *mut Self,
        __args: *const TestPartResult,
    ) -> *mut TestPartResult {
        rt::local!(v, __split_buffer_TestPartResult_3a62);
        __split_buffer_TestPartResult_3a62::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_TestPartResult_2622::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_b65a::end(v as *mut __split_buffer_size_layout_b65a);
        allocator_traits_allocator_TestPartResult::construct_TestPartResult_042b(
            *__vector_layout_TestPartResult_2622::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_b65a::__set_sentinel(v as *mut __split_buffer_size_layout_b65a, end);
        __vector_layout_TestPartResult_2622::__relocate(&raw mut (*this).__layout_, v);
        end
    }
}

impl vector_TestProperty {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_TestProperty_ref(
        this: *mut Self,
        __args: *const TestProperty,
    ) -> *mut TestProperty {
        rt::local!(v, __split_buffer_TestProperty_77d8);
        __split_buffer_TestProperty_77d8::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_TestProperty_a912::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_8155::end(v as *mut __split_buffer_size_layout_8155);
        allocator_traits_allocator_TestProperty::construct_TestProperty_TestProperty_ref_0(
            *__vector_layout_TestProperty_a912::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_8155::__set_sentinel(v as *mut __split_buffer_size_layout_8155, end);
        __vector_layout_TestProperty_a912::__relocate(&raw mut (*this).__layout_, v);
        end
    }
}

impl vector_TestSuite_ptr {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_TestSuite_ptr_ref(
        this: *mut Self,
        __args: *mut TestSuite,
    ) -> *mut *mut TestSuite {
        rt::local!(v, __split_buffer_TestSuite_ptr_357c);
        __split_buffer_TestSuite_ptr_357c::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_TestSuite_ptr_2896::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_21e4::end(v as *mut __split_buffer_size_layout_21e4);
        allocator_traits_allocator_TestSuite_ptr::construct_TestSuite_ptr_7a11(
            *__vector_layout_TestSuite_ptr_2896::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_21e4::__set_sentinel(v as *mut __split_buffer_size_layout_21e4, end);
        __vector_layout_TestSuite_ptr_2896::__relocate(&raw mut (*this).__layout_, v);
        end
    }
}

impl vector_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_ExpectationBase_ptr_ref(
        this: *mut Self,
        __args: *mut ExpectationBase,
    ) -> *mut *mut ExpectationBase {
        rt::local!(v, __split_buffer_b10f);
        __split_buffer_b10f::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_1546::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_ac8c::end(v as *mut __split_buffer_size_layout_ac8c);
        allocator_traits_allocator_ExpectationBase_ptr::construct_0124(
            *__vector_layout_1546::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_ac8c::__set_sentinel(v as *mut __split_buffer_size_layout_ac8c, end);
        __vector_layout_1546::__relocate(&raw mut (*this).__layout_, v);
        end
    }
}

impl vector_TraceInfo {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_TraceInfo_ref(this: *mut Self, __args: *const TraceInfo) -> *mut TraceInfo {
        rt::local!(v, __split_buffer_TraceInfo_ef8f);
        __split_buffer_TraceInfo_ef8f::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_TraceInfo_allocator_TraceInfo::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_d2d1::end(v as *mut __split_buffer_size_layout_d2d1);
        allocator_traits_allocator_TraceInfo::construct_TraceInfo_TraceInfo_ref_0(
            *__vector_layout_TraceInfo_allocator_TraceInfo::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_d2d1::__set_sentinel(v as *mut __split_buffer_size_layout_d2d1, end);
        __vector_layout_TraceInfo_allocator_TraceInfo::__relocate(&raw mut (*this).__layout_, v);
        end
    }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_EditType_ref(this: *mut Self, __args: EditType) -> *mut EditType {
        rt::local!(v, __split_buffer_EditType_5ba2);
        __split_buffer_EditType_5ba2::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_EditType_allocator_EditType::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_fbce::end(v as *mut __split_buffer_size_layout_fbce);
        allocator_traits_allocator_EditType::construct_EditType_EditType_ref_0(
            *__vector_layout_EditType_allocator_EditType::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_fbce::__set_sentinel(v as *mut __split_buffer_size_layout_fbce, end);
        __vector_layout_EditType_allocator_EditType::__relocate(&raw mut (*this).__layout_, v);
        end
    }
}

impl vector_u8 {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_i8(this: *mut Self, __args: i8) -> *mut u8 {
        rt::local!(v, __split_buffer_u8_allocator_u8_5b3f);
        __split_buffer_u8_allocator_u8_5b3f::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_u8_allocator_u8::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_0a93::end(v as *mut __split_buffer_size_layout_0a93);
        allocator_traits_allocator_u8::construct_u8_i8_0(
            *__vector_layout_u8_allocator_u8::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_0a93::__set_sentinel(v as *mut __split_buffer_size_layout_0a93, end);
        __vector_layout_u8_allocator_u8::__relocate(&raw mut (*this).__layout_, v);
        end
    }
}

impl vector_Global_Context {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_Isolate_ptr_Local_Context_ref(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Local_Context,
    ) -> *mut Global_Context {
        rt::local!(v, __split_buffer_Global_Context_4c27);
        __split_buffer_Global_Context_4c27::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Global_Context_b81b::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_f5c7::end(v as *mut __split_buffer_size_layout_f5c7);
        allocator_traits_allocator_Global_Context::construct_Global_Context_75ba(
            *__vector_layout_Global_Context_b81b::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
            *__args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_f5c7::__set_sentinel(v as *mut __split_buffer_size_layout_f5c7, end);
        __vector_layout_Global_Context_b81b::__relocate(&raw mut (*this).__layout_, v);
        end
    }
}

impl vector_Entry {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_Entry_ref(
        this: *mut Self,
        __args: InstructionStatistics_Entry,
    ) -> *mut InstructionStatistics_Entry {
        rt::local!(v, __split_buffer_Entry_2b20);
        __split_buffer_Entry_2b20::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Entry_allocator_Entry::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_a9dd::end(v as *mut __split_buffer_size_layout_a9dd);
        allocator_traits_allocator_Entry::construct_Entry_Entry_ref_0(
            *__vector_layout_Entry_allocator_Entry::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_a9dd::__set_sentinel(v as *mut __split_buffer_size_layout_a9dd, end);
        __vector_layout_Entry_allocator_Entry::__relocate(&raw mut (*this).__layout_, v);
        end
    }
}

impl vector_LabelInfo {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_usize_usize_u32(
        this: *mut Self,
        __args: usize,
        __args_2: usize,
        __args_3: u32,
    ) -> *mut LabelInfo {
        rt::local!(v, __split_buffer_LabelInfo_964a);
        __split_buffer_LabelInfo_964a::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_LabelInfo_allocator_LabelInfo::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_d89d::end(v as *mut __split_buffer_size_layout_d89d);
        allocator_traits_allocator_LabelInfo::construct_LabelInfo_usize_usize_u32_0(
            *__vector_layout_LabelInfo_allocator_LabelInfo::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_d89d::__set_sentinel(v as *mut __split_buffer_size_layout_d89d, end);
        __vector_layout_LabelInfo_allocator_LabelInfo::__relocate(&raw mut (*this).__layout_, v);
        end
    }
}

impl vector_TypeDefinition {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_TypeDefinition_ref(
        this: *mut Self,
        __args: *const TypeDefinition,
    ) -> *mut TypeDefinition {
        rt::local!(v, __split_buffer_TypeDefinition_cd49);
        __split_buffer_TypeDefinition_cd49::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_TypeDefinition_c199::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_68b8::end(v as *mut __split_buffer_size_layout_68b8);
        allocator_traits_allocator_TypeDefinition::construct_TypeDefinition_6365(
            *__vector_layout_TypeDefinition_c199::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_68b8::__set_sentinel(v as *mut __split_buffer_size_layout_68b8, end);
        __vector_layout_TypeDefinition_c199::__relocate(&raw mut (*this).__layout_, v);
        end
    }
}

impl vector_WasmDataSegment {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_WasmDataSegment(
        this: *mut Self,
        __args: *mut WasmDataSegment,
    ) -> *mut WasmDataSegment {
        rt::local!(v, __split_buffer_WasmDataSegment_eb5c);
        __split_buffer_WasmDataSegment_eb5c::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_WasmDataSegment_3388::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_a902::end(v as *mut __split_buffer_size_layout_a902);
        allocator_traits_allocator_WasmDataSegment::construct_WasmDataSegment_31cd(
            *__vector_layout_WasmDataSegment_3388::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_a902::__set_sentinel(v as *mut __split_buffer_size_layout_a902, end);
        __vector_layout_WasmDataSegment_3388::__relocate(&raw mut (*this).__layout_, v);
        end
    }
}

impl vector_WasmTag {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_b699(
        this: *mut Self,
        __args: *const FunctionSig,
        __args_2: ModuleTypeIndex,
    ) -> *mut WasmTag {
        rt::local!(v, __split_buffer_WasmTag_c2cf);
        __split_buffer_WasmTag_c2cf::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_WasmTag_allocator_WasmTag::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_c7cd::end(v as *mut __split_buffer_size_layout_c7cd);
        allocator_traits_allocator_WasmTag::construct_WasmTag_7db4(
            *__vector_layout_WasmTag_allocator_WasmTag::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_c7cd::__set_sentinel(v as *mut __split_buffer_size_layout_c7cd, end);
        __vector_layout_WasmTag_allocator_WasmTag::__relocate(&raw mut (*this).__layout_, v);
        end
    }
}

impl vector_V8URLBreakpoint {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_V8URLBreakpoint_ref(
        this: *mut Self,
        __args: *const V8URLBreakpoint,
    ) -> *mut V8URLBreakpoint {
        rt::local!(v, __split_buffer_V8URLBreakpoint_eb6d);
        __split_buffer_V8URLBreakpoint_eb6d::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_V8URLBreakpoint_7452::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_123a::end(v as *mut __split_buffer_size_layout_123a);
        allocator_traits_allocator_V8URLBreakpoint::construct_V8URLBreakpoint_d6d4(
            *__vector_layout_V8URLBreakpoint_7452::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_123a::__set_sentinel(v as *mut __split_buffer_size_layout_123a, end);
        __vector_layout_V8URLBreakpoint_7452::__relocate(&raw mut (*this).__layout_, v);
        end
    }
}

// This makes the compiler inline `__else()` if `__cond` is known to be false. Currently LLVM doesn't do that without
// the `__builtin_constant_p`, since it considers `__else` unlikely even through it's known to be run.
// See https://llvm.org/PR154292
#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_13980(
    __cond: bool,
    __if: vector_pair_WasmValue_WasmValue_emplace_back_WasmValue_WasmValue_Lambda_1088,
    __else: vector_pair_WasmValue_WasmValue_emplace_back_WasmValue_WasmValue_Lambda_1092,
) {
    if __cond {
        vector_pair_WasmValue_WasmValue_emplace_back_WasmValue_WasmValue_Lambda_1088::call(&raw const __if);
    } else {
        vector_pair_WasmValue_WasmValue_emplace_back_WasmValue_WasmValue_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_50f52(
    __cond: bool,
    __if: vector_TestEventListener_ptr_emplace_back_TestEventListener_ptr_ref_Lambda_1088,
    __else: vector_TestEventListener_ptr_emplace_back_TestEventListener_ptr_ref_Lambda_1092,
) {
    if __cond {
        vector_TestEventListener_ptr_emplace_back_TestEventListener_ptr_ref_Lambda_1088::call(&raw const __if);
    } else {
        vector_TestEventListener_ptr_emplace_back_TestEventListener_ptr_ref_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_3c384(
    __cond: bool,
    __if: __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_UtilsExtension_ptr_Lambda_1088_455ea,
    __else: __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_UtilsExtension_ptr_Lambda_1092_aaaae,
) {
    if __cond {
        __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_UtilsExtension_ptr_Lambda_1088_455ea::call(&raw const __if);
    } else {
        __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_UtilsExtension_ptr_Lambda_1092_aaaae::call(
            &raw const __else,
        );
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_22904(
    __cond: bool,
    __if: vector_LabelInfo_emplace_back_usize_usize_u32_Lambda_1088,
    __else: vector_LabelInfo_emplace_back_usize_usize_u32_Lambda_1092,
) {
    if __cond {
        vector_LabelInfo_emplace_back_usize_usize_u32_Lambda_1088::call(&raw const __if);
    } else {
        vector_LabelInfo_emplace_back_usize_usize_u32_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_a94bd(
    __cond: bool,
    __if: vector_variant_WasmValue_PrintSymbol_emplace_back_variant_WasmValue_PrintSymbol_Lambda_1088,
    __else: vector_variant_WasmValue_PrintSymbol_emplace_back_variant_WasmValue_PrintSymbol_Lambda_1092,
) {
    if __cond {
        vector_variant_WasmValue_PrintSymbol_emplace_back_variant_WasmValue_PrintSymbol_Lambda_1088::call(
            &raw const __if,
        );
    } else {
        vector_variant_WasmValue_PrintSymbol_emplace_back_variant_WasmValue_PrintSymbol_Lambda_1092::call(
            &raw const __else,
        );
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_c9e4d(
    __cond: bool,
    __if: vector_TestSuite_ptr_emplace_back_TestSuite_ptr_ref_Lambda_1088,
    __else: vector_TestSuite_ptr_emplace_back_TestSuite_ptr_ref_Lambda_1092,
) {
    if __cond {
        vector_TestSuite_ptr_emplace_back_TestSuite_ptr_ref_Lambda_1088::call(&raw const __if);
    } else {
        vector_TestSuite_ptr_emplace_back_TestSuite_ptr_ref_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_5838b(
    __cond: bool,
    __if: vector_TestProperty_emplace_back_TestProperty_ref_Lambda_1088,
    __else: vector_TestProperty_emplace_back_TestProperty_ref_Lambda_1092,
) {
    if __cond {
        vector_TestProperty_emplace_back_TestProperty_ref_Lambda_1088::call(&raw const __if);
    } else {
        vector_TestProperty_emplace_back_TestProperty_ref_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_a2d06(
    __cond: bool,
    __if: vector_TestPartResult_emplace_back_TestPartResult_ref_Lambda_1088,
    __else: vector_TestPartResult_emplace_back_TestPartResult_ref_Lambda_1092,
) {
    if __cond {
        vector_TestPartResult_emplace_back_TestPartResult_ref_Lambda_1088::call(&raw const __if);
    } else {
        vector_TestPartResult_emplace_back_TestPartResult_ref_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_8b596(
    __cond: bool,
    __if: vector_variant_i32_string_emplace_back_i32_ref_Lambda_1088,
    __else: vector_variant_i32_string_emplace_back_i32_ref_Lambda_1092,
) {
    if __cond {
        vector_variant_i32_string_emplace_back_i32_ref_Lambda_1088::call(&raw const __if);
    } else {
        vector_variant_i32_string_emplace_back_i32_ref_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_5d775(
    __cond: bool,
    __if: vector_TraceInfo_emplace_back_TraceInfo_ref_Lambda_1088,
    __else: vector_TraceInfo_emplace_back_TraceInfo_ref_Lambda_1092,
) {
    if __cond {
        vector_TraceInfo_emplace_back_TraceInfo_ref_Lambda_1088::call(&raw const __if);
    } else {
        vector_TraceInfo_emplace_back_TraceInfo_ref_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_ea17c(
    __cond: bool,
    __if: vector_variant_i32_string_emplace_back_const_i8_ptr_Lambda_1088,
    __else: vector_variant_i32_string_emplace_back_const_i8_ptr_Lambda_1092,
) {
    if __cond {
        vector_variant_i32_string_emplace_back_const_i8_ptr_Lambda_1088::call(&raw const __if);
    } else {
        vector_variant_i32_string_emplace_back_const_i8_ptr_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_5e32b(
    __cond: bool,
    __if: vector_unique_ptr_SetupGlobalTask_emplace_back_ConsoleExtension_ptr_Lambda_1088,
    __else: vector_unique_ptr_SetupGlobalTask_emplace_back_ConsoleExtension_ptr_Lambda_1092,
) {
    if __cond {
        vector_unique_ptr_SetupGlobalTask_emplace_back_ConsoleExtension_ptr_Lambda_1088::call(&raw const __if);
    } else {
        vector_unique_ptr_SetupGlobalTask_emplace_back_ConsoleExtension_ptr_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_a9e06(
    __cond: bool,
    __if: vector_path_emplace_back_path_ref_Lambda_1088,
    __else: vector_path_emplace_back_path_ref_Lambda_1092,
) {
    if __cond {
        vector_path_emplace_back_path_ref_Lambda_1088::call(&raw const __if);
    } else {
        vector_path_emplace_back_path_ref_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_1f21c(
    __cond: bool,
    __if: vector_path_emplace_back_path_Lambda_1088,
    __else: vector_path_emplace_back_path_Lambda_1092,
) {
    if __cond {
        vector_path_emplace_back_path_Lambda_1088::call(&raw const __if);
    } else {
        vector_path_emplace_back_path_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_2a4ce(
    __cond: bool,
    __if: vector_EditType_emplace_back_EditType_ref_Lambda_1088,
    __else: vector_EditType_emplace_back_EditType_ref_Lambda_1092,
) {
    if __cond {
        vector_EditType_emplace_back_EditType_ref_Lambda_1088::call(&raw const __if);
    } else {
        vector_EditType_emplace_back_EditType_ref_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_f6149(
    __cond: bool,
    __if: vector_u8_emplace_back_i8_Lambda_1088,
    __else: vector_u8_emplace_back_i8_Lambda_1092,
) {
    if __cond {
        vector_u8_emplace_back_i8_Lambda_1088::call(&raw const __if);
    } else {
        vector_u8_emplace_back_i8_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_1237e(
    __cond: bool,
    __if: vector_Global_Context_emplace_back_Isolate_ptr_Local_Context_ref_Lambda_1088,
    __else: vector_Global_Context_emplace_back_Isolate_ptr_Local_Context_ref_Lambda_1092,
) {
    if __cond {
        vector_Global_Context_emplace_back_Isolate_ptr_Local_Context_ref_Lambda_1088::call(&raw const __if);
    } else {
        vector_Global_Context_emplace_back_Isolate_ptr_Local_Context_ref_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_3cbd9(
    __cond: bool,
    __if: __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_InspectorExtension_ptr_Lambda_1088_5c614,
    __else: __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_InspectorExtension_ptr_Lambda_1092_b553b,
) {
    if __cond {
        __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_InspectorExtension_ptr_Lambda_1088_5c614::call(
            &raw const __if,
        );
    } else {
        __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_InspectorExtension_ptr_Lambda_1092_b553b::call(
            &raw const __else,
        );
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_362c3(
    __cond: bool,
    __if: vector_Environment_ptr_emplace_back_Environment_ptr_ref_Lambda_1088,
    __else: vector_Environment_ptr_emplace_back_Environment_ptr_ref_Lambda_1092,
) {
    if __cond {
        vector_Environment_ptr_emplace_back_Environment_ptr_ref_Lambda_1088::call(&raw const __if);
    } else {
        vector_Environment_ptr_emplace_back_Environment_ptr_ref_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_f3d94(
    __cond: bool,
    __if: vector_V8URLBreakpoint_emplace_back_V8URLBreakpoint_ref_Lambda_1088,
    __else: vector_V8URLBreakpoint_emplace_back_V8URLBreakpoint_ref_Lambda_1092,
) {
    if __cond {
        vector_V8URLBreakpoint_emplace_back_V8URLBreakpoint_ref_Lambda_1088::call(&raw const __if);
    } else {
        vector_V8URLBreakpoint_emplace_back_V8URLBreakpoint_ref_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_8bc3a(
    __cond: bool,
    __if: vector_unique_ptr_SetupGlobalTask_emplace_back_GlobalToStringTagExtension_ptr_Lambda_1088,
    __else: vector_unique_ptr_SetupGlobalTask_emplace_back_GlobalToStringTagExtension_ptr_Lambda_1092,
) {
    if __cond {
        vector_unique_ptr_SetupGlobalTask_emplace_back_GlobalToStringTagExtension_ptr_Lambda_1088::call(
            &raw const __if,
        );
    } else {
        vector_unique_ptr_SetupGlobalTask_emplace_back_GlobalToStringTagExtension_ptr_Lambda_1092::call(
            &raw const __else,
        );
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_0f89d(
    __cond: bool,
    __if: vector_TestInfo_ptr_emplace_back_TestInfo_ptr_ref_Lambda_1088,
    __else: vector_TestInfo_ptr_emplace_back_TestInfo_ptr_ref_Lambda_1092,
) {
    if __cond {
        vector_TestInfo_ptr_emplace_back_TestInfo_ptr_ref_Lambda_1088::call(&raw const __if);
    } else {
        vector_TestInfo_ptr_emplace_back_TestInfo_ptr_ref_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_2a2cc(
    __cond: bool,
    __if: vector_WasmDataSegment_emplace_back_WasmDataSegment_Lambda_1088,
    __else: vector_WasmDataSegment_emplace_back_WasmDataSegment_Lambda_1092,
) {
    if __cond {
        vector_WasmDataSegment_emplace_back_WasmDataSegment_Lambda_1088::call(&raw const __if);
    } else {
        vector_WasmDataSegment_emplace_back_WasmDataSegment_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_578e3(
    __cond: bool,
    __if: vector_WasmTag_emplace_back_aec5_Lambda_1088,
    __else: vector_WasmTag_emplace_back_aec5_Lambda_1092,
) {
    if __cond {
        vector_WasmTag_emplace_back_aec5_Lambda_1088::call(&raw const __if);
    } else {
        vector_WasmTag_emplace_back_aec5_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_8d97e(
    __cond: bool,
    __if: vector_Entry_emplace_back_Entry_ref_Lambda_1088,
    __else: vector_Entry_emplace_back_Entry_ref_Lambda_1092,
) {
    if __cond {
        vector_Entry_emplace_back_Entry_ref_Lambda_1088::call(&raw const __if);
    } else {
        vector_Entry_emplace_back_Entry_ref_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_a1879(
    __cond: bool,
    __if: __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_InspectorExtension_ptr_Lambda_1088_97d96,
    __else: __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_InspectorExtension_ptr_Lambda_1092_454cf,
) {
    if __cond {
        __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_InspectorExtension_ptr_Lambda_1088_97d96::call(
            &raw const __if,
        );
    } else {
        __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_InspectorExtension_ptr_Lambda_1092_454cf::call(
            &raw const __else,
        );
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_c644a(
    __cond: bool,
    __if: vector_TypeDefinition_emplace_back_TypeDefinition_ref_Lambda_1088,
    __else: vector_TypeDefinition_emplace_back_TypeDefinition_ref_Lambda_1092,
) {
    if __cond {
        vector_TypeDefinition_emplace_back_TypeDefinition_ref_Lambda_1088::call(&raw const __if);
    } else {
        vector_TypeDefinition_emplace_back_TypeDefinition_ref_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_f7480(
    __cond: bool,
    __if: vector_ExpectationBase_ptr_emplace_back_ExpectationBase_ptr_ref_Lambda_1088,
    __else: vector_ExpectationBase_ptr_emplace_back_ExpectationBase_ptr_ref_Lambda_1092,
) {
    if __cond {
        vector_ExpectationBase_ptr_emplace_back_ExpectationBase_ptr_ref_Lambda_1088::call(&raw const __if);
    } else {
        vector_ExpectationBase_ptr_emplace_back_ExpectationBase_ptr_ref_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_eb8a4(
    __cond: bool,
    __if: vector_const_ExpectationBase_ptr_emplace_back_ExpectationBase_ptr_ref_Lambda_1088,
    __else: vector_const_ExpectationBase_ptr_emplace_back_ExpectationBase_ptr_ref_Lambda_1092,
) {
    if __cond {
        vector_const_ExpectationBase_ptr_emplace_back_ExpectationBase_ptr_ref_Lambda_1088::call(&raw const __if);
    } else {
        vector_const_ExpectationBase_ptr_emplace_back_ExpectationBase_ptr_ref_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_aa19a(
    __cond: bool,
    __if: vector_unique_ptr_SetupGlobalTask_emplace_back_SetTimeoutExtension_ptr_Lambda_1088,
    __else: vector_unique_ptr_SetupGlobalTask_emplace_back_SetTimeoutExtension_ptr_Lambda_1092,
) {
    if __cond {
        vector_unique_ptr_SetupGlobalTask_emplace_back_SetTimeoutExtension_ptr_Lambda_1088::call(&raw const __if);
    } else {
        vector_unique_ptr_SetupGlobalTask_emplace_back_SetTimeoutExtension_ptr_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_c9aec(
    __cond: bool,
    __if: __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_UtilsExtension_ptr_Lambda_1088_3e323,
    __else: __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_UtilsExtension_ptr_Lambda_1092_4f145,
) {
    if __cond {
        __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_UtilsExtension_ptr_Lambda_1088_3e323::call(&raw const __if);
    } else {
        __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_UtilsExtension_ptr_Lambda_1092_4f145::call(
            &raw const __else,
        );
    }
}

impl vector_const_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn emplace_back_ExpectationBase_ptr_ref(
        this: *mut Self,
        __args: *const *const ExpectationBase,
    ) -> *mut *const ExpectationBase {
        let mut end = __vector_layout_3f63::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_eb8a4(
            Self::size(this) != Self::capacity(this),
            vector_const_ExpectationBase_ptr_emplace_back_ExpectationBase_ptr_ref_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_const_ExpectationBase_ptr_emplace_back_ExpectationBase_ptr_ref_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_3f63::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_path {
    #[inline]
    pub unsafe fn emplace_back_path_ref(this: *mut Self, __args: *const path) -> *mut path {
        let mut end = __vector_layout_path_allocator_path::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_a9e06(
            Self::size(this) != Self::capacity(this),
            vector_path_emplace_back_path_ref_Lambda_1088 { __args, this_: this, __end: &raw mut end },
            vector_path_emplace_back_path_ref_Lambda_1092 { __end: &raw mut end, __args, this_: this },
        );
        __vector_layout_path_allocator_path::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }

    #[inline]
    pub unsafe fn emplace_back_path(this: *mut Self, __args: *mut path) -> *mut path {
        let mut end = __vector_layout_path_allocator_path::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_1f21c(
            Self::size(this) != Self::capacity(this),
            vector_path_emplace_back_path_Lambda_1088 { __args, this_: this, __end: &raw mut end },
            vector_path_emplace_back_path_Lambda_1092 { __end: &raw mut end, __args, this_: this },
        );
        __vector_layout_path_allocator_path::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_pair_WasmValue_WasmValue {
    #[inline]
    pub unsafe fn emplace_back_WasmValue_WasmValue(
        this: *mut Self,
        __args: *mut WasmValue,
        __args_2: *mut WasmValue,
    ) -> *mut pair_WasmValue_WasmValue {
        let mut end = __vector_layout_67a1::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_13980(
            Self::size(this) != Self::capacity(this),
            vector_pair_WasmValue_WasmValue_emplace_back_WasmValue_WasmValue_Lambda_1088 {
                __args_0: __args,
                __args_1: __args_2,
                this_: this,
                __end: &raw mut end,
            },
            vector_pair_WasmValue_WasmValue_emplace_back_WasmValue_WasmValue_Lambda_1092 {
                __end: &raw mut end,
                __args_1: __args,
                __args_2,
                this_: this,
            },
        );
        __vector_layout_67a1::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_unique_ptr_SetupGlobalTask {
    #[inline]
    pub unsafe fn emplace_back_ConsoleExtension_ptr(
        this: *mut Self,
        __args: *mut *mut ConsoleExtension,
    ) -> *mut unique_ptr_SetupGlobalTask {
        let mut end = __vector_layout_0ef9::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_5e32b(
            Self::size(this) != Self::capacity(this),
            vector_unique_ptr_SetupGlobalTask_emplace_back_ConsoleExtension_ptr_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_unique_ptr_SetupGlobalTask_emplace_back_ConsoleExtension_ptr_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_0ef9::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }

    #[inline]
    pub unsafe fn emplace_back_GlobalToStringTagExtension_ptr(
        this: *mut Self,
        __args: *mut *mut GlobalToStringTagExtension,
    ) -> *mut unique_ptr_SetupGlobalTask {
        let mut end = __vector_layout_0ef9::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_8bc3a(
            Self::size(this) != Self::capacity(this),
            vector_unique_ptr_SetupGlobalTask_emplace_back_GlobalToStringTagExtension_ptr_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_unique_ptr_SetupGlobalTask_emplace_back_GlobalToStringTagExtension_ptr_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_0ef9::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_InspectorExtension_ptr_InspectorExtension_ptr_ref_1084_0714d(
        this: *mut Self,
        __args: *mut *mut InspectorExtension,
    ) -> *mut unique_ptr_SetupGlobalTask {
        let mut end = __vector_layout_0ef9::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_a1879(
            Self::size(this) != Self::capacity(this),
            __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_InspectorExtension_ptr_Lambda_1088_97d96 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_InspectorExtension_ptr_Lambda_1092_454cf {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_0ef9::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_InspectorExtension_ptr_InspectorExtension_ptr_ref_1084_50780(
        this: *mut Self,
        __args: *mut *mut crate::test_::fuzzer::inspector_fuzzer::InspectorExtension,
    ) -> *mut unique_ptr_SetupGlobalTask {
        let mut end = __vector_layout_0ef9::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_3cbd9(
            Self::size(this) != Self::capacity(this),
            __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_InspectorExtension_ptr_Lambda_1088_5c614 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_InspectorExtension_ptr_Lambda_1092_b553b {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_0ef9::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_UtilsExtension_ptr_UtilsExtension_ptr_ref_1084_ddfe0(
        this: *mut Self,
        __args: *mut *mut UtilsExtension,
    ) -> *mut unique_ptr_SetupGlobalTask {
        let mut end = __vector_layout_0ef9::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_c9aec(
            Self::size(this) != Self::capacity(this),
            __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_UtilsExtension_ptr_Lambda_1088_3e323 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_UtilsExtension_ptr_Lambda_1092_4f145 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_0ef9::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_UtilsExtension_ptr_UtilsExtension_ptr_ref_1084_7969a(
        this: *mut Self,
        __args: *mut *mut crate::test_::fuzzer::inspector_fuzzer::UtilsExtension,
    ) -> *mut unique_ptr_SetupGlobalTask {
        let mut end = __vector_layout_0ef9::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_3c384(
            Self::size(this) != Self::capacity(this),
            __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_UtilsExtension_ptr_Lambda_1088_455ea {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_UtilsExtension_ptr_Lambda_1092_aaaae {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_0ef9::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }

    #[inline]
    pub unsafe fn emplace_back_SetTimeoutExtension_ptr(
        this: *mut Self,
        __args: *mut *mut SetTimeoutExtension,
    ) -> *mut unique_ptr_SetupGlobalTask {
        let mut end = __vector_layout_0ef9::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_aa19a(
            Self::size(this) != Self::capacity(this),
            vector_unique_ptr_SetupGlobalTask_emplace_back_SetTimeoutExtension_ptr_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_unique_ptr_SetupGlobalTask_emplace_back_SetTimeoutExtension_ptr_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_0ef9::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_variant_i32_string {
    #[inline]
    pub unsafe fn emplace_back_const_i8_ptr(this: *mut Self, __args: *mut *const i8) -> *mut variant_i32_string {
        let mut end = __vector_layout_fd13::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_ea17c(
            Self::size(this) != Self::capacity(this),
            vector_variant_i32_string_emplace_back_const_i8_ptr_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_variant_i32_string_emplace_back_const_i8_ptr_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_fd13::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }

    #[inline]
    pub unsafe fn emplace_back_i32_ref(this: *mut Self, __args: *mut i32) -> *mut variant_i32_string {
        let mut end = __vector_layout_fd13::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_8b596(
            Self::size(this) != Self::capacity(this),
            vector_variant_i32_string_emplace_back_i32_ref_Lambda_1088 { __args, this_: this, __end: &raw mut end },
            vector_variant_i32_string_emplace_back_i32_ref_Lambda_1092 { __end: &raw mut end, __args, this_: this },
        );
        __vector_layout_fd13::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_variant_WasmValue_PrintSymbol {
    #[inline]
    pub unsafe fn emplace_back_variant_WasmValue_PrintSymbol(
        this: *mut Self,
        __args: *mut variant_WasmValue_PrintSymbol,
    ) -> *mut variant_WasmValue_PrintSymbol {
        let mut end = __vector_layout_10d5::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_a94bd(
            Self::size(this) != Self::capacity(this),
            vector_variant_WasmValue_PrintSymbol_emplace_back_variant_WasmValue_PrintSymbol_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_variant_WasmValue_PrintSymbol_emplace_back_variant_WasmValue_PrintSymbol_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_10d5::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_Environment_ptr {
    #[inline]
    pub unsafe fn emplace_back_Environment_ptr_ref(
        this: *mut Self,
        __args: *const *mut Environment,
    ) -> *mut *mut Environment {
        let mut end = __vector_layout_Environment_ptr_8859::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_362c3(
            Self::size(this) != Self::capacity(this),
            vector_Environment_ptr_emplace_back_Environment_ptr_ref_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_Environment_ptr_emplace_back_Environment_ptr_ref_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_Environment_ptr_8859::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_TestEventListener_ptr {
    #[inline]
    pub unsafe fn emplace_back_TestEventListener_ptr_ref(
        this: *mut Self,
        __args: *const *mut TestEventListener,
    ) -> *mut *mut TestEventListener {
        let mut end = __vector_layout_4809::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_50f52(
            Self::size(this) != Self::capacity(this),
            vector_TestEventListener_ptr_emplace_back_TestEventListener_ptr_ref_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_TestEventListener_ptr_emplace_back_TestEventListener_ptr_ref_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_4809::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_TestInfo_ptr {
    #[inline]
    pub unsafe fn emplace_back_TestInfo_ptr_ref(this: *mut Self, __args: *const *mut TestInfo) -> *mut *mut TestInfo {
        let mut end = __vector_layout_TestInfo_ptr_7931::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_0f89d(
            Self::size(this) != Self::capacity(this),
            vector_TestInfo_ptr_emplace_back_TestInfo_ptr_ref_Lambda_1088 { __args, this_: this, __end: &raw mut end },
            vector_TestInfo_ptr_emplace_back_TestInfo_ptr_ref_Lambda_1092 { __end: &raw mut end, __args, this_: this },
        );
        __vector_layout_TestInfo_ptr_7931::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_TestPartResult {
    #[inline]
    pub unsafe fn emplace_back_TestPartResult_ref(
        this: *mut Self,
        __args: *const TestPartResult,
    ) -> *mut TestPartResult {
        let mut end = __vector_layout_TestPartResult_2622::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_a2d06(
            Self::size(this) != Self::capacity(this),
            vector_TestPartResult_emplace_back_TestPartResult_ref_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_TestPartResult_emplace_back_TestPartResult_ref_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_TestPartResult_2622::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_TestProperty {
    #[inline]
    pub unsafe fn emplace_back_TestProperty_ref(this: *mut Self, __args: *const TestProperty) -> *mut TestProperty {
        let mut end = __vector_layout_TestProperty_a912::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_5838b(
            Self::size(this) != Self::capacity(this),
            vector_TestProperty_emplace_back_TestProperty_ref_Lambda_1088 { __args, this_: this, __end: &raw mut end },
            vector_TestProperty_emplace_back_TestProperty_ref_Lambda_1092 { __end: &raw mut end, __args, this_: this },
        );
        __vector_layout_TestProperty_a912::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_TestSuite_ptr {
    #[inline]
    pub unsafe fn emplace_back_TestSuite_ptr_ref(
        this: *mut Self,
        __args: *const *mut TestSuite,
    ) -> *mut *mut TestSuite {
        let mut end = __vector_layout_TestSuite_ptr_2896::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_c9e4d(
            Self::size(this) != Self::capacity(this),
            vector_TestSuite_ptr_emplace_back_TestSuite_ptr_ref_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_TestSuite_ptr_emplace_back_TestSuite_ptr_ref_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_TestSuite_ptr_2896::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_ExpectationBase_ptr {
    #[inline]
    pub unsafe fn emplace_back_ExpectationBase_ptr_ref(
        this: *mut Self,
        __args: *const *mut ExpectationBase,
    ) -> *mut *mut ExpectationBase {
        let mut end = __vector_layout_1546::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_f7480(
            Self::size(this) != Self::capacity(this),
            vector_ExpectationBase_ptr_emplace_back_ExpectationBase_ptr_ref_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_ExpectationBase_ptr_emplace_back_ExpectationBase_ptr_ref_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_1546::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_TraceInfo {
    #[inline]
    pub unsafe fn emplace_back_TraceInfo_ref(this: *mut Self, __args: *const TraceInfo) -> *mut TraceInfo {
        let mut end = __vector_layout_TraceInfo_allocator_TraceInfo::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_5d775(
            Self::size(this) != Self::capacity(this),
            vector_TraceInfo_emplace_back_TraceInfo_ref_Lambda_1088 { __args, this_: this, __end: &raw mut end },
            vector_TraceInfo_emplace_back_TraceInfo_ref_Lambda_1092 { __end: &raw mut end, __args, this_: this },
        );
        __vector_layout_TraceInfo_allocator_TraceInfo::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_EditType {
    #[inline]
    pub unsafe fn emplace_back_EditType_ref(this: *mut Self, __args: *const EditType) -> *mut EditType {
        let mut end = __vector_layout_EditType_allocator_EditType::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_2a4ce(
            Self::size(this) != Self::capacity(this),
            vector_EditType_emplace_back_EditType_ref_Lambda_1088 { __args, this_: this, __end: &raw mut end },
            vector_EditType_emplace_back_EditType_ref_Lambda_1092 { __end: &raw mut end, __args, this_: this },
        );
        __vector_layout_EditType_allocator_EditType::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_u8 {
    #[inline]
    pub unsafe fn emplace_back_i8(this: *mut Self, __args: *mut i8) -> *mut u8 {
        let mut end = __vector_layout_u8_allocator_u8::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_f6149(
            Self::size(this) != Self::capacity(this),
            vector_u8_emplace_back_i8_Lambda_1088 { __args, this_: this, __end: &raw mut end },
            vector_u8_emplace_back_i8_Lambda_1092 { __end: &raw mut end, __args, this_: this },
        );
        __vector_layout_u8_allocator_u8::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_Global_Context {
    #[inline]
    pub unsafe fn emplace_back_Isolate_ptr_Local_Context_ref(
        this: *mut Self,
        __args: *mut *mut Isolate,
        __args_2: *mut Local_Context,
    ) -> *mut Global_Context {
        let mut end = __vector_layout_Global_Context_b81b::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_1237e(
            Self::size(this) != Self::capacity(this),
            vector_Global_Context_emplace_back_Isolate_ptr_Local_Context_ref_Lambda_1088 {
                __args_0: __args,
                __args_1: __args_2,
                this_: this,
                __end: &raw mut end,
            },
            vector_Global_Context_emplace_back_Isolate_ptr_Local_Context_ref_Lambda_1092 {
                __end: &raw mut end,
                __args_1: __args,
                __args_2,
                this_: this,
            },
        );
        __vector_layout_Global_Context_b81b::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_Entry {
    #[inline]
    pub unsafe fn emplace_back_Entry_ref(
        this: *mut Self,
        __args: *const InstructionStatistics_Entry,
    ) -> *mut InstructionStatistics_Entry {
        let mut end = __vector_layout_Entry_allocator_Entry::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_8d97e(
            Self::size(this) != Self::capacity(this),
            vector_Entry_emplace_back_Entry_ref_Lambda_1088 { __args, this_: this, __end: &raw mut end },
            vector_Entry_emplace_back_Entry_ref_Lambda_1092 { __end: &raw mut end, __args, this_: this },
        );
        __vector_layout_Entry_allocator_Entry::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_LabelInfo {
    #[inline]
    pub unsafe fn emplace_back_usize_usize_u32(
        this: *mut Self,
        __args: *mut usize,
        __args_2: *mut usize,
        __args_3: *mut u32,
    ) -> *mut LabelInfo {
        let mut end = __vector_layout_LabelInfo_allocator_LabelInfo::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_22904(
            Self::size(this) != Self::capacity(this),
            vector_LabelInfo_emplace_back_usize_usize_u32_Lambda_1088 {
                __args_0: __args,
                __args_1: __args_2,
                __args_2: __args_3,
                this_: this,
                __end: &raw mut end,
            },
            vector_LabelInfo_emplace_back_usize_usize_u32_Lambda_1092 {
                __end: &raw mut end,
                __args_1: __args,
                __args_2,
                __args_3,
                this_: this,
            },
        );
        __vector_layout_LabelInfo_allocator_LabelInfo::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_TypeDefinition {
    #[inline]
    pub unsafe fn emplace_back_TypeDefinition_ref(
        this: *mut Self,
        __args: *const TypeDefinition,
    ) -> *mut TypeDefinition {
        let mut end = __vector_layout_TypeDefinition_c199::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_c644a(
            Self::size(this) != Self::capacity(this),
            vector_TypeDefinition_emplace_back_TypeDefinition_ref_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_TypeDefinition_emplace_back_TypeDefinition_ref_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_TypeDefinition_c199::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_WasmDataSegment {
    #[inline]
    pub unsafe fn emplace_back_WasmDataSegment(this: *mut Self, __args: *mut WasmDataSegment) -> *mut WasmDataSegment {
        let mut end = __vector_layout_WasmDataSegment_3388::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_2a2cc(
            Self::size(this) != Self::capacity(this),
            vector_WasmDataSegment_emplace_back_WasmDataSegment_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_WasmDataSegment_emplace_back_WasmDataSegment_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_WasmDataSegment_3388::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_WasmTag {
    #[inline]
    pub unsafe fn emplace_back_aec5(
        this: *mut Self,
        __args: *mut *const FunctionSig,
        __args_2: *mut ModuleTypeIndex,
    ) -> *mut WasmTag {
        let mut end = __vector_layout_WasmTag_allocator_WasmTag::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_578e3(
            Self::size(this) != Self::capacity(this),
            vector_WasmTag_emplace_back_aec5_Lambda_1088 {
                __args_0: __args,
                __args_1: __args_2,
                this_: this,
                __end: &raw mut end,
            },
            vector_WasmTag_emplace_back_aec5_Lambda_1092 {
                __end: &raw mut end,
                __args_1: __args,
                __args_2,
                this_: this,
            },
        );
        __vector_layout_WasmTag_allocator_WasmTag::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_V8URLBreakpoint {
    #[inline]
    pub unsafe fn emplace_back_V8URLBreakpoint_ref(
        this: *mut Self,
        __args: *const V8URLBreakpoint,
    ) -> *mut V8URLBreakpoint {
        let mut end = __vector_layout_V8URLBreakpoint_7452::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_f3d94(
            Self::size(this) != Self::capacity(this),
            vector_V8URLBreakpoint_emplace_back_V8URLBreakpoint_ref_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_V8URLBreakpoint_emplace_back_V8URLBreakpoint_ref_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_V8URLBreakpoint_7452::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TestProperty_emplace_back_TestProperty_ref_Lambda_1088 {
    pub __args: *const TestProperty,
    pub this_: *mut vector_TestProperty,
    pub __end: *mut *mut TestProperty,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Entry_emplace_back_Entry_ref_Lambda_1088 {
    pub __args: *const InstructionStatistics_Entry,
    pub this_: *mut vector_Entry,
    pub __end: *mut *mut InstructionStatistics_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_path_emplace_back_path_ref_Lambda_1088 {
    pub __args: *const path,
    pub this_: *mut vector_path,
    pub __end: *mut *mut path,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TypeDefinition_emplace_back_TypeDefinition_ref_Lambda_1088 {
    pub __args: *const TypeDefinition,
    pub this_: *mut vector_TypeDefinition,
    pub __end: *mut *mut TypeDefinition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TestPartResult_emplace_back_TestPartResult_ref_Lambda_1088 {
    pub __args: *const TestPartResult,
    pub this_: *mut vector_TestPartResult,
    pub __end: *mut *mut TestPartResult,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TraceInfo_emplace_back_TraceInfo_ref_Lambda_1088 {
    pub __args: *const TraceInfo,
    pub this_: *mut vector_TraceInfo,
    pub __end: *mut *mut TraceInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_V8URLBreakpoint_emplace_back_V8URLBreakpoint_ref_Lambda_1088 {
    pub __args: *const V8URLBreakpoint,
    pub this_: *mut vector_V8URLBreakpoint,
    pub __end: *mut *mut V8URLBreakpoint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_EditType_emplace_back_EditType_ref_Lambda_1088 {
    pub __args: *const EditType,
    pub this_: *mut vector_EditType,
    pub __end: *mut *mut EditType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_const_ExpectationBase_ptr_emplace_back_ExpectationBase_ptr_ref_Lambda_1088 {
    pub __args: *const *const ExpectationBase,
    pub this_: *mut vector_const_ExpectationBase_ptr,
    pub __end: *mut *mut *const ExpectationBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_ExpectationBase_ptr_emplace_back_ExpectationBase_ptr_ref_Lambda_1088 {
    pub __args: *const *mut ExpectationBase,
    pub this_: *mut vector_ExpectationBase_ptr,
    pub __end: *mut *mut *mut ExpectationBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TestInfo_ptr_emplace_back_TestInfo_ptr_ref_Lambda_1088 {
    pub __args: *const *mut TestInfo,
    pub this_: *mut vector_TestInfo_ptr,
    pub __end: *mut *mut *mut TestInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TestSuite_ptr_emplace_back_TestSuite_ptr_ref_Lambda_1088 {
    pub __args: *const *mut TestSuite,
    pub this_: *mut vector_TestSuite_ptr,
    pub __end: *mut *mut *mut TestSuite,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TestEventListener_ptr_emplace_back_TestEventListener_ptr_ref_Lambda_1088 {
    pub __args: *const *mut TestEventListener,
    pub this_: *mut vector_TestEventListener_ptr,
    pub __end: *mut *mut *mut TestEventListener,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Environment_ptr_emplace_back_Environment_ptr_ref_Lambda_1088 {
    pub __args: *const *mut Environment,
    pub this_: *mut vector_Environment_ptr,
    pub __end: *mut *mut *mut Environment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_WasmDataSegment_emplace_back_WasmDataSegment_Lambda_1088 {
    pub __args: *mut WasmDataSegment,
    pub this_: *mut vector_WasmDataSegment,
    pub __end: *mut *mut WasmDataSegment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_path_emplace_back_path_Lambda_1088 {
    pub __args: *mut path,
    pub this_: *mut vector_path,
    pub __end: *mut *mut path,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_variant_WasmValue_PrintSymbol_emplace_back_variant_WasmValue_PrintSymbol_Lambda_1088 {
    pub __args: *mut variant_WasmValue_PrintSymbol,
    pub this_: *mut vector_variant_WasmValue_PrintSymbol,
    pub __end: *mut *mut variant_WasmValue_PrintSymbol,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_variant_i32_string_emplace_back_const_i8_ptr_Lambda_1088 {
    pub __args: *mut *const i8,
    pub this_: *mut vector_variant_i32_string,
    pub __end: *mut *mut variant_i32_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_InspectorExtension_ptr_Lambda_1088_97d96 {
    pub __args: *mut *mut InspectorExtension,
    pub this_: *mut vector_unique_ptr_SetupGlobalTask,
    pub __end: *mut *mut unique_ptr_SetupGlobalTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_SetupGlobalTask_emplace_back_GlobalToStringTagExtension_ptr_Lambda_1088 {
    pub __args: *mut *mut GlobalToStringTagExtension,
    pub this_: *mut vector_unique_ptr_SetupGlobalTask,
    pub __end: *mut *mut unique_ptr_SetupGlobalTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_InspectorExtension_ptr_Lambda_1088_5c614 {
    pub __args: *mut *mut crate::test_::fuzzer::inspector_fuzzer::InspectorExtension,
    pub this_: *mut vector_unique_ptr_SetupGlobalTask,
    pub __end: *mut *mut unique_ptr_SetupGlobalTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_UtilsExtension_ptr_Lambda_1088_3e323 {
    pub __args: *mut *mut UtilsExtension,
    pub this_: *mut vector_unique_ptr_SetupGlobalTask,
    pub __end: *mut *mut unique_ptr_SetupGlobalTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_SetupGlobalTask_emplace_back_SetTimeoutExtension_ptr_Lambda_1088 {
    pub __args: *mut *mut SetTimeoutExtension,
    pub this_: *mut vector_unique_ptr_SetupGlobalTask,
    pub __end: *mut *mut unique_ptr_SetupGlobalTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_SetupGlobalTask_emplace_back_ConsoleExtension_ptr_Lambda_1088 {
    pub __args: *mut *mut ConsoleExtension,
    pub this_: *mut vector_unique_ptr_SetupGlobalTask,
    pub __end: *mut *mut unique_ptr_SetupGlobalTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_UtilsExtension_ptr_Lambda_1088_455ea {
    pub __args: *mut *mut crate::test_::fuzzer::inspector_fuzzer::UtilsExtension,
    pub this_: *mut vector_unique_ptr_SetupGlobalTask,
    pub __end: *mut *mut unique_ptr_SetupGlobalTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_variant_i32_string_emplace_back_i32_ref_Lambda_1088 {
    pub __args: *mut i32,
    pub this_: *mut vector_variant_i32_string,
    pub __end: *mut *mut variant_i32_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_u8_emplace_back_i8_Lambda_1088 {
    pub __args: *mut i8,
    pub this_: *mut vector_u8,
    pub __end: *mut *mut u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_pair_WasmValue_WasmValue_emplace_back_WasmValue_WasmValue_Lambda_1088 {
    pub __args_0: *mut WasmValue,
    pub __args_1: *mut WasmValue,
    pub this_: *mut vector_pair_WasmValue_WasmValue,
    pub __end: *mut *mut pair_WasmValue_WasmValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_WasmTag_emplace_back_aec5_Lambda_1088 {
    pub __args_0: *mut *const FunctionSig,
    pub __args_1: *mut ModuleTypeIndex,
    pub this_: *mut vector_WasmTag,
    pub __end: *mut *mut WasmTag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Global_Context_emplace_back_Isolate_ptr_Local_Context_ref_Lambda_1088 {
    pub __args_0: *mut *mut Isolate,
    pub __args_1: *mut Local_Context,
    pub this_: *mut vector_Global_Context,
    pub __end: *mut *mut Global_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_LabelInfo_emplace_back_usize_usize_u32_Lambda_1088 {
    pub __args_0: *mut usize,
    pub __args_1: *mut usize,
    pub __args_2: *mut u32,
    pub this_: *mut vector_LabelInfo,
    pub __end: *mut *mut LabelInfo,
}

impl vector_const_ExpectationBase_ptr_emplace_back_ExpectationBase_ptr_ref_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_const_ExpectationBase_ptr::__emplace_back_assume_capacity_ExpectationBase_ptr_ref(
            (*this).this_,
            (*this).__args,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_path_emplace_back_path_ref_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_path::__emplace_back_assume_capacity_path_ref((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_path_emplace_back_path_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_path::__emplace_back_assume_capacity_path((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_pair_WasmValue_WasmValue_emplace_back_WasmValue_WasmValue_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_pair_WasmValue_WasmValue::__emplace_back_assume_capacity_WasmValue_WasmValue(
            (*this).this_,
            (*this).__args_0,
            (*this).__args_1,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_unique_ptr_SetupGlobalTask_emplace_back_ConsoleExtension_ptr_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_unique_ptr_SetupGlobalTask::__emplace_back_assume_capacity_ConsoleExtension_ptr(
            (*this).this_,
            (*this).__args,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_unique_ptr_SetupGlobalTask_emplace_back_GlobalToStringTagExtension_ptr_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_unique_ptr_SetupGlobalTask::__emplace_back_assume_capacity_GlobalToStringTagExtension_ptr(
            (*this).this_,
            (*this).__args,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_InspectorExtension_ptr_Lambda_1088_5c614 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_unique_ptr_SetupGlobalTask::__Cr___emplace_back_assume_capacity_InspectorExtension_ptr_InspectorExtension_ptr_ref_473_6da77((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_InspectorExtension_ptr_Lambda_1088_97d96 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_unique_ptr_SetupGlobalTask::__Cr___emplace_back_assume_capacity_InspectorExtension_ptr_InspectorExtension_ptr_ref_473_d0e43((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_UtilsExtension_ptr_Lambda_1088_455ea {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_unique_ptr_SetupGlobalTask::__Cr___emplace_back_assume_capacity_UtilsExtension_ptr_UtilsExtension_ptr_ref_473_23d9b((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_UtilsExtension_ptr_Lambda_1088_3e323 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_unique_ptr_SetupGlobalTask::__Cr___emplace_back_assume_capacity_UtilsExtension_ptr_UtilsExtension_ptr_ref_473_1cf4d((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_unique_ptr_SetupGlobalTask_emplace_back_SetTimeoutExtension_ptr_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_unique_ptr_SetupGlobalTask::__emplace_back_assume_capacity_SetTimeoutExtension_ptr(
            (*this).this_,
            (*this).__args,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_variant_i32_string_emplace_back_const_i8_ptr_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_variant_i32_string::__emplace_back_assume_capacity_const_i8_ptr((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_variant_i32_string_emplace_back_i32_ref_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_variant_i32_string::__emplace_back_assume_capacity_i32_ref((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_variant_WasmValue_PrintSymbol_emplace_back_variant_WasmValue_PrintSymbol_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_variant_WasmValue_PrintSymbol::__emplace_back_assume_capacity_variant_WasmValue_PrintSymbol(
            (*this).this_,
            (*this).__args,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_Environment_ptr_emplace_back_Environment_ptr_ref_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_Environment_ptr::__emplace_back_assume_capacity_Environment_ptr_ref((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_TestEventListener_ptr_emplace_back_TestEventListener_ptr_ref_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_TestEventListener_ptr::__emplace_back_assume_capacity_TestEventListener_ptr_ref(
            (*this).this_,
            (*this).__args,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_TestInfo_ptr_emplace_back_TestInfo_ptr_ref_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_TestInfo_ptr::__emplace_back_assume_capacity_TestInfo_ptr_ref((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_TestPartResult_emplace_back_TestPartResult_ref_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_TestPartResult::__emplace_back_assume_capacity_TestPartResult_ref((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_TestProperty_emplace_back_TestProperty_ref_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_TestProperty::__emplace_back_assume_capacity_TestProperty_ref((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_TestSuite_ptr_emplace_back_TestSuite_ptr_ref_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_TestSuite_ptr::__emplace_back_assume_capacity_TestSuite_ptr_ref((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_ExpectationBase_ptr_emplace_back_ExpectationBase_ptr_ref_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_ExpectationBase_ptr::__emplace_back_assume_capacity_ExpectationBase_ptr_ref(
            (*this).this_,
            (*this).__args,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_TraceInfo_emplace_back_TraceInfo_ref_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_TraceInfo::__emplace_back_assume_capacity_TraceInfo_ref((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_EditType_emplace_back_EditType_ref_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_EditType::__emplace_back_assume_capacity_EditType_ref((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_u8_emplace_back_i8_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_u8::__emplace_back_assume_capacity_i8((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_Global_Context_emplace_back_Isolate_ptr_Local_Context_ref_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_Global_Context::__emplace_back_assume_capacity_Isolate_ptr_Local_Context_ref(
            (*this).this_,
            (*this).__args_0,
            (*this).__args_1,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_Entry_emplace_back_Entry_ref_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_Entry::__emplace_back_assume_capacity_Entry_ref((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_LabelInfo_emplace_back_usize_usize_u32_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_LabelInfo::__emplace_back_assume_capacity_usize_usize_u32(
            (*this).this_,
            (*this).__args_0,
            (*this).__args_1,
            (*this).__args_2,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_TypeDefinition_emplace_back_TypeDefinition_ref_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_TypeDefinition::__emplace_back_assume_capacity_TypeDefinition_ref((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_WasmDataSegment_emplace_back_WasmDataSegment_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_WasmDataSegment::__emplace_back_assume_capacity_WasmDataSegment((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_WasmTag_emplace_back_aec5_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_WasmTag::__emplace_back_assume_capacity_30dc((*this).this_, (*this).__args_0, (*this).__args_1);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_V8URLBreakpoint_emplace_back_V8URLBreakpoint_ref_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_V8URLBreakpoint::__emplace_back_assume_capacity_V8URLBreakpoint_ref((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TestProperty_emplace_back_TestProperty_ref_Lambda_1092 {
    pub __end: *mut *mut TestProperty,
    pub __args: *const TestProperty,
    pub this_: *mut vector_TestProperty,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_WasmDataSegment_emplace_back_WasmDataSegment_Lambda_1092 {
    pub __end: *mut *mut WasmDataSegment,
    pub __args: *mut WasmDataSegment,
    pub this_: *mut vector_WasmDataSegment,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Entry_emplace_back_Entry_ref_Lambda_1092 {
    pub __end: *mut *mut InstructionStatistics_Entry,
    pub __args: *const InstructionStatistics_Entry,
    pub this_: *mut vector_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_path_emplace_back_path_ref_Lambda_1092 {
    pub __end: *mut *mut path,
    pub __args: *const path,
    pub this_: *mut vector_path,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_path_emplace_back_path_Lambda_1092 {
    pub __end: *mut *mut path,
    pub __args: *mut path,
    pub this_: *mut vector_path,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TypeDefinition_emplace_back_TypeDefinition_ref_Lambda_1092 {
    pub __end: *mut *mut TypeDefinition,
    pub __args: *const TypeDefinition,
    pub this_: *mut vector_TypeDefinition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_LabelInfo_emplace_back_usize_usize_u32_Lambda_1092 {
    pub __end: *mut *mut LabelInfo,
    pub __args_1: *mut usize,
    pub __args_2: *mut usize,
    pub __args_3: *mut u32,
    pub this_: *mut vector_LabelInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TestPartResult_emplace_back_TestPartResult_ref_Lambda_1092 {
    pub __end: *mut *mut TestPartResult,
    pub __args: *const TestPartResult,
    pub this_: *mut vector_TestPartResult,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_WasmTag_emplace_back_aec5_Lambda_1092 {
    pub __end: *mut *mut WasmTag,
    pub __args_1: *mut *const FunctionSig,
    pub __args_2: *mut ModuleTypeIndex,
    pub this_: *mut vector_WasmTag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TraceInfo_emplace_back_TraceInfo_ref_Lambda_1092 {
    pub __end: *mut *mut TraceInfo,
    pub __args: *const TraceInfo,
    pub this_: *mut vector_TraceInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_V8URLBreakpoint_emplace_back_V8URLBreakpoint_ref_Lambda_1092 {
    pub __end: *mut *mut V8URLBreakpoint,
    pub __args: *const V8URLBreakpoint,
    pub this_: *mut vector_V8URLBreakpoint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_InspectorExtension_ptr_Lambda_1092_454cf {
    pub __end: *mut *mut unique_ptr_SetupGlobalTask,
    pub __args: *mut *mut InspectorExtension,
    pub this_: *mut vector_unique_ptr_SetupGlobalTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_SetupGlobalTask_emplace_back_GlobalToStringTagExtension_ptr_Lambda_1092 {
    pub __end: *mut *mut unique_ptr_SetupGlobalTask,
    pub __args: *mut *mut GlobalToStringTagExtension,
    pub this_: *mut vector_unique_ptr_SetupGlobalTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_InspectorExtension_ptr_Lambda_1092_b553b {
    pub __end: *mut *mut unique_ptr_SetupGlobalTask,
    pub __args: *mut *mut crate::test_::fuzzer::inspector_fuzzer::InspectorExtension,
    pub this_: *mut vector_unique_ptr_SetupGlobalTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_UtilsExtension_ptr_Lambda_1092_4f145 {
    pub __end: *mut *mut unique_ptr_SetupGlobalTask,
    pub __args: *mut *mut UtilsExtension,
    pub this_: *mut vector_unique_ptr_SetupGlobalTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_SetupGlobalTask_emplace_back_SetTimeoutExtension_ptr_Lambda_1092 {
    pub __end: *mut *mut unique_ptr_SetupGlobalTask,
    pub __args: *mut *mut SetTimeoutExtension,
    pub this_: *mut vector_unique_ptr_SetupGlobalTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_SetupGlobalTask_emplace_back_ConsoleExtension_ptr_Lambda_1092 {
    pub __end: *mut *mut unique_ptr_SetupGlobalTask,
    pub __args: *mut *mut ConsoleExtension,
    pub this_: *mut vector_unique_ptr_SetupGlobalTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_UtilsExtension_ptr_Lambda_1092_aaaae {
    pub __end: *mut *mut unique_ptr_SetupGlobalTask,
    pub __args: *mut *mut crate::test_::fuzzer::inspector_fuzzer::UtilsExtension,
    pub this_: *mut vector_unique_ptr_SetupGlobalTask,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_pair_WasmValue_WasmValue_emplace_back_WasmValue_WasmValue_Lambda_1092 {
    pub __end: *mut *mut pair_WasmValue_WasmValue,
    pub __args_1: *mut WasmValue,
    pub __args_2: *mut WasmValue,
    pub this_: *mut vector_pair_WasmValue_WasmValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Global_Context_emplace_back_Isolate_ptr_Local_Context_ref_Lambda_1092 {
    pub __end: *mut *mut Global_Context,
    pub __args_1: *mut *mut Isolate,
    pub __args_2: *mut Local_Context,
    pub this_: *mut vector_Global_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_variant_WasmValue_PrintSymbol_emplace_back_variant_WasmValue_PrintSymbol_Lambda_1092 {
    pub __end: *mut *mut variant_WasmValue_PrintSymbol,
    pub __args: *mut variant_WasmValue_PrintSymbol,
    pub this_: *mut vector_variant_WasmValue_PrintSymbol,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_EditType_emplace_back_EditType_ref_Lambda_1092 {
    pub __end: *mut *mut EditType,
    pub __args: *const EditType,
    pub this_: *mut vector_EditType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_variant_i32_string_emplace_back_const_i8_ptr_Lambda_1092 {
    pub __end: *mut *mut variant_i32_string,
    pub __args: *mut *const i8,
    pub this_: *mut vector_variant_i32_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_variant_i32_string_emplace_back_i32_ref_Lambda_1092 {
    pub __end: *mut *mut variant_i32_string,
    pub __args: *mut i32,
    pub this_: *mut vector_variant_i32_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_const_ExpectationBase_ptr_emplace_back_ExpectationBase_ptr_ref_Lambda_1092 {
    pub __end: *mut *mut *const ExpectationBase,
    pub __args: *const *const ExpectationBase,
    pub this_: *mut vector_const_ExpectationBase_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_ExpectationBase_ptr_emplace_back_ExpectationBase_ptr_ref_Lambda_1092 {
    pub __end: *mut *mut *mut ExpectationBase,
    pub __args: *const *mut ExpectationBase,
    pub this_: *mut vector_ExpectationBase_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TestInfo_ptr_emplace_back_TestInfo_ptr_ref_Lambda_1092 {
    pub __end: *mut *mut *mut TestInfo,
    pub __args: *const *mut TestInfo,
    pub this_: *mut vector_TestInfo_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TestSuite_ptr_emplace_back_TestSuite_ptr_ref_Lambda_1092 {
    pub __end: *mut *mut *mut TestSuite,
    pub __args: *const *mut TestSuite,
    pub this_: *mut vector_TestSuite_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_TestEventListener_ptr_emplace_back_TestEventListener_ptr_ref_Lambda_1092 {
    pub __end: *mut *mut *mut TestEventListener,
    pub __args: *const *mut TestEventListener,
    pub this_: *mut vector_TestEventListener_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_Environment_ptr_emplace_back_Environment_ptr_ref_Lambda_1092 {
    pub __end: *mut *mut *mut Environment,
    pub __args: *const *mut Environment,
    pub this_: *mut vector_Environment_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_u8_emplace_back_i8_Lambda_1092 {
    pub __end: *mut *mut u8,
    pub __args: *mut i8,
    pub this_: *mut vector_u8,
}

impl vector_const_ExpectationBase_ptr_emplace_back_ExpectationBase_ptr_ref_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_const_ExpectationBase_ptr::__emplace_back_slow_path_ExpectationBase_ptr_ref(
            (*this).this_,
            *(*this).__args,
        );
    }
}

impl vector_path_emplace_back_path_ref_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_path::__emplace_back_slow_path_path_ref((*this).this_, (*this).__args);
    }
}

impl vector_path_emplace_back_path_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_path::__emplace_back_slow_path_path((*this).this_, (*this).__args);
    }
}

impl vector_pair_WasmValue_WasmValue_emplace_back_WasmValue_WasmValue_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_pair_WasmValue_WasmValue::__emplace_back_slow_path_WasmValue_WasmValue(
            (*this).this_,
            (*this).__args_1,
            (*this).__args_2,
        );
    }
}

impl vector_unique_ptr_SetupGlobalTask_emplace_back_ConsoleExtension_ptr_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_unique_ptr_SetupGlobalTask::__emplace_back_slow_path_ConsoleExtension_ptr(
            (*this).this_,
            (*this).__args,
        );
    }
}

impl vector_unique_ptr_SetupGlobalTask_emplace_back_GlobalToStringTagExtension_ptr_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_unique_ptr_SetupGlobalTask::__emplace_back_slow_path_GlobalToStringTagExtension_ptr(
            (*this).this_,
            (*this).__args,
        );
    }
}

impl __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_InspectorExtension_ptr_Lambda_1092_b553b {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_unique_ptr_SetupGlobalTask::__Cr___emplace_back_slow_path_InspectorExtension_ptr_InspectorExtension_ptr_ref_1053_8e763((*this).this_, (*this).__args);
    }
}

impl __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_InspectorExtension_ptr_Lambda_1092_454cf {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_unique_ptr_SetupGlobalTask::__Cr___emplace_back_slow_path_InspectorExtension_ptr_InspectorExtension_ptr_ref_1053_a26e5((*this).this_, (*this).__args);
    }
}

impl __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_UtilsExtension_ptr_Lambda_1092_4f145 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_unique_ptr_SetupGlobalTask::__Cr___emplace_back_slow_path_UtilsExtension_ptr_UtilsExtension_ptr_ref_1053_bdbc8((*this).this_, (*this).__args);
    }
}

impl __Cr_vector_unique_ptr_SetupGlobalTask_emplace_back_UtilsExtension_ptr_Lambda_1092_aaaae {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_unique_ptr_SetupGlobalTask::__Cr___emplace_back_slow_path_UtilsExtension_ptr_UtilsExtension_ptr_ref_1053_d275e((*this).this_, (*this).__args);
    }
}

impl vector_unique_ptr_SetupGlobalTask_emplace_back_SetTimeoutExtension_ptr_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_unique_ptr_SetupGlobalTask::__emplace_back_slow_path_SetTimeoutExtension_ptr(
            (*this).this_,
            (*this).__args,
        );
    }
}

impl vector_variant_i32_string_emplace_back_const_i8_ptr_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end =
            vector_variant_i32_string::__emplace_back_slow_path_const_i8_ptr((*this).this_, (*this).__args);
    }
}

impl vector_variant_i32_string_emplace_back_i32_ref_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_variant_i32_string::__emplace_back_slow_path_i32_ref((*this).this_, (*this).__args);
    }
}

impl vector_variant_WasmValue_PrintSymbol_emplace_back_variant_WasmValue_PrintSymbol_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_variant_WasmValue_PrintSymbol::__emplace_back_slow_path_variant_WasmValue_PrintSymbol(
            (*this).this_,
            (*this).__args,
        );
    }
}

impl vector_Environment_ptr_emplace_back_Environment_ptr_ref_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end =
            vector_Environment_ptr::__emplace_back_slow_path_Environment_ptr_ref((*this).this_, *(*this).__args);
    }
}

impl vector_TestEventListener_ptr_emplace_back_TestEventListener_ptr_ref_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_TestEventListener_ptr::__emplace_back_slow_path_TestEventListener_ptr_ref(
            (*this).this_,
            *(*this).__args,
        );
    }
}

impl vector_TestInfo_ptr_emplace_back_TestInfo_ptr_ref_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_TestInfo_ptr::__emplace_back_slow_path_TestInfo_ptr_ref((*this).this_, *(*this).__args);
    }
}

impl vector_TestPartResult_emplace_back_TestPartResult_ref_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end =
            vector_TestPartResult::__emplace_back_slow_path_TestPartResult_ref((*this).this_, (*this).__args);
    }
}

impl vector_TestProperty_emplace_back_TestProperty_ref_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_TestProperty::__emplace_back_slow_path_TestProperty_ref((*this).this_, (*this).__args);
    }
}

impl vector_TestSuite_ptr_emplace_back_TestSuite_ptr_ref_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end =
            vector_TestSuite_ptr::__emplace_back_slow_path_TestSuite_ptr_ref((*this).this_, *(*this).__args);
    }
}

impl vector_ExpectationBase_ptr_emplace_back_ExpectationBase_ptr_ref_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_ExpectationBase_ptr::__emplace_back_slow_path_ExpectationBase_ptr_ref(
            (*this).this_,
            *(*this).__args,
        );
    }
}

impl vector_TraceInfo_emplace_back_TraceInfo_ref_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_TraceInfo::__emplace_back_slow_path_TraceInfo_ref((*this).this_, (*this).__args);
    }
}

impl vector_EditType_emplace_back_EditType_ref_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_EditType::__emplace_back_slow_path_EditType_ref((*this).this_, *(*this).__args);
    }
}

impl vector_u8_emplace_back_i8_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_u8::__emplace_back_slow_path_i8((*this).this_, *(*this).__args);
    }
}

impl vector_Global_Context_emplace_back_Isolate_ptr_Local_Context_ref_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_Global_Context::__emplace_back_slow_path_Isolate_ptr_Local_Context_ref(
            (*this).this_,
            (*this).__args_1,
            (*this).__args_2,
        );
    }
}

impl vector_Entry_emplace_back_Entry_ref_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_Entry::__emplace_back_slow_path_Entry_ref((*this).this_, *(*this).__args);
    }
}

impl vector_LabelInfo_emplace_back_usize_usize_u32_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_LabelInfo::__emplace_back_slow_path_usize_usize_u32(
            (*this).this_,
            *(*this).__args_1,
            *(*this).__args_2,
            *(*this).__args_3,
        );
    }
}

impl vector_TypeDefinition_emplace_back_TypeDefinition_ref_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end =
            vector_TypeDefinition::__emplace_back_slow_path_TypeDefinition_ref((*this).this_, (*this).__args);
    }
}

impl vector_WasmDataSegment_emplace_back_WasmDataSegment_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end =
            vector_WasmDataSegment::__emplace_back_slow_path_WasmDataSegment((*this).this_, (*this).__args);
    }
}

impl vector_WasmTag_emplace_back_aec5_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end =
            vector_WasmTag::__emplace_back_slow_path_b699((*this).this_, *(*this).__args_1, *(*this).__args_2);
    }
}

impl vector_V8URLBreakpoint_emplace_back_V8URLBreakpoint_ref_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end =
            vector_V8URLBreakpoint::__emplace_back_slow_path_V8URLBreakpoint_ref((*this).this_, (*this).__args);
    }
}

impl vector_TestEventListener_ptr {
    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        __position: __wrap_iter_const_TestEventListener_ptr_ptr,
    ) -> __wrap_iter_TestEventListener_ptr_ptr {
        rt::check!(!op_eq_TestEventListener_ptr_ptr(__position, Self::end(this)), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let ps = op_sub_const_TestEventListener_ptr_ptr(__position, Self::cbegin(this));
        let p: *mut *mut TestEventListener = __vector_layout_4809::__begin_ptr(&raw mut (*this).__layout_).offset(ps);
        Self::__destruct_at_end(
            this,
            move__8684(p.add(1), __vector_layout_4809::__end_ptr(&raw mut (*this).__layout_), p),
        );
        Self::__make_iter(this, p)
    }
}

impl vector_Global_Context {
    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        __first: __wrap_iter_const_Global_Context_ptr,
        __last: __wrap_iter_const_Global_Context_ptr,
    ) -> __wrap_iter_Global_Context_ptr {
        rt::check!(__Cr_op_le_strong_ordering__CmpUnspecifiedParam_20143(op_cmp_const_Global_Context_ptr(__first, __last), _CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1114: libc++ Hardening assertion __first <= __last failed: vector::erase(first, last) called with invalid range\n".as_ptr()));
        let p: *mut Global_Context = __vector_layout_Global_Context_b81b::__begin_ptr(&raw mut (*this).__layout_)
            .offset(op_sub_Global_Context_ptr(__first, Self::begin(this)));
        if !op_eq___wrap_iter_const_Global_Context_ptr_ref(__first, __last) {
            Self::__destruct_at_end(
                this,
                move__a37a(
                    p.offset(op_sub_const_Global_Context_ptr(__last, __first)),
                    __vector_layout_Global_Context_b81b::__end_ptr(&raw mut (*this).__layout_),
                    p,
                ),
            );
        }
        Self::__make_iter(this, p)
    }
}

impl vector_TestSuite_ptr {
    #[inline]
    pub unsafe fn __move_range(
        this: *mut Self,
        __from_s: *mut *mut TestSuite,
        __from_e: *mut *mut TestSuite,
        __to: *mut *mut TestSuite,
    ) {
        let old_last = __vector_layout_TestSuite_ptr_2896::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i: *mut *mut TestSuite = __from_s.offset(n);
            let mut tx = vector_TestSuite_ptr__ConstructTransaction::new(this, rt::ptr_diff(__from_e, i) as usize);
            let ___tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits_allocator_TestSuite_ptr::construct_TestSuite_ptr_TestSuite_ptr_0(
                    *__vector_layout_TestSuite_ptr_2896::__alloc(&raw mut (*this).__layout_),
                    pos,
                    *i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        move_backward_3f48(__from_s, __from_s.offset(n), old_last);
    }
}

impl vector_string {
    #[inline]
    pub unsafe fn __Cr_emplace_string___wrap_iter_const_string_ptr_string_ref_1140_02295(
        this: *mut Self,
        __position: __wrap_iter_const_string_ptr,
        __args: *mut string,
    ) -> __wrap_iter_string_ptr {
        let mut p: *mut string =
            __vector_layout_string_allocator_string::__Cr___begin_ptr_2b3a1(&raw mut (*this).__layout_)
                .offset(op_sub_string_ptr___wrap_iter_const_string_ptr_ref(__position, Self::__Cr_begin_03773(this)));
        if Self::__Cr_size_const_b1cb9(this) != Self::__Cr_capacity_const_e1e9f(this) {
            let end = __vector_layout_string_allocator_string::__Cr___end_ptr_8199f(&raw mut (*this).__layout_);
            if p == end {
                Self::__Cr___emplace_back_assume_capacity_string_string_ref_473_0c434(this, __args);
            } else {
                rt::local!(tmp, __temp_value_string_allocator_string);
                __temp_value_string_allocator_string::__Cr_ctor_string_allocator_string_ref_string_ref_47_86fdf(
                    tmp,
                    __vector_layout_string_allocator_string::__Cr___alloc_24f59(&raw mut (*this).__layout_),
                    __args,
                );
                let ___tmp = rt::guard(tmp);
                Self::__Cr___move_range_string_ptr_string_ptr_string_ptr_af230(this, p, end, p.add(1));
                string::__Cr_op_assign_string_ref_7549b(p, __temp_value_string_allocator_string::__Cr_get_38035(tmp));
            }
        } else {
            rt::local!(v, __split_buffer_string_a8b6);
            __split_buffer_string_a8b6::__Cr_ctor_usize_usize_allocator_string_ref_d9c59(
                v,
                Self::__Cr___recommend_usize_const_290f5(this, Self::__Cr_size_const_b1cb9(this).wrapping_add(1)),
                rt::ptr_diff(
                    p,
                    __vector_layout_string_allocator_string::__Cr___begin_ptr_2b3a1(&raw mut (*this).__layout_),
                ) as usize,
                *__vector_layout_string_allocator_string::__Cr___alloc_24f59(&raw mut (*this).__layout_),
            );
            let ___v = rt::guard(v);
            __split_buffer_string_a8b6::__Cr_emplace_back_string_string_ref_943_f1d06(v, __args);
            p = __vector_layout_string_allocator_string::__Cr___relocate_with_pivot___split_buffer_string_a8b6_ref_string_ptr_d8553(&raw mut (*this).__layout_, v, p);
        }
        Self::__Cr___make_iter_string_ptr_d2791(this, p)
    }
}

impl vector_TestSuite_ptr {
    #[inline]
    pub unsafe fn emplace_TestSuite_ptr_ref(
        this: *mut Self,
        __position: __wrap_iter_const_TestSuite_ptr_ptr,
        __args: *const *mut TestSuite,
    ) -> __wrap_iter_TestSuite_ptr_ptr {
        let mut p: *mut *mut TestSuite = __vector_layout_TestSuite_ptr_2896::__begin_ptr(&raw mut (*this).__layout_)
            .offset(op_sub_TestSuite_ptr_ptr(__position, Self::begin(this)));
        if Self::size(this) != Self::capacity(this) {
            let end = __vector_layout_TestSuite_ptr_2896::__end_ptr(&raw mut (*this).__layout_);
            if p == end {
                Self::__emplace_back_assume_capacity_TestSuite_ptr_ref(this, __args);
            } else {
                rt::local!(tmp, __temp_value_TestSuite_ptr_a8e1);
                __temp_value_TestSuite_ptr_a8e1::ctor_TestSuite_ptr_ref(
                    tmp,
                    __vector_layout_TestSuite_ptr_2896::__alloc(&raw mut (*this).__layout_),
                    *__args,
                );
                Self::__move_range(this, p, end, p.add(1));
                *p = *__temp_value_TestSuite_ptr_a8e1::get(tmp);
            }
        } else {
            rt::local!(v, __split_buffer_TestSuite_ptr_357c);
            __split_buffer_TestSuite_ptr_357c::ctor(
                v,
                Self::__recommend(this, Self::size(this).wrapping_add(1)),
                rt::ptr_diff(p, __vector_layout_TestSuite_ptr_2896::__begin_ptr(&raw mut (*this).__layout_)) as usize,
                *__vector_layout_TestSuite_ptr_2896::__alloc(&raw mut (*this).__layout_),
            );
            let ___v = rt::guard(v);
            __split_buffer_TestSuite_ptr_357c::emplace_back_TestSuite_ptr_ref(v, __args);
            p = __vector_layout_TestSuite_ptr_2896::__relocate_with_pivot(&raw mut (*this).__layout_, v, p);
        }
        Self::__make_iter(this, p)
    }
}

impl vector_shared_ptr_ExpectationBase {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __x: *mut Self) {
        rt::check!(op_eq_b580(*__vector_layout_71b6::__alloc(&raw mut (*this).__layout_), *__vector_layout_71b6::__alloc(&raw mut (*__x).__layout_)), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1312: libc++ Hardening assertion __alloc_traits::propagate_on_container_swap::value || __layout_.__alloc() == __x.__layout_.__alloc() failed: vector::swap: Either propagate_on_container_swap must be true or the allocators must compare equal\n".as_ptr()));
        __vector_layout_71b6::__swap(&raw mut (*this).__layout_, &raw mut (*__x).__layout_);
    }
}

impl vector_string {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __x: *mut Self) {
        rt::check!(op_eq_string_string(*__vector_layout_string_allocator_string::__Cr___alloc_24f59(&raw mut (*this).__layout_), *__vector_layout_string_allocator_string::__Cr___alloc_24f59(&raw mut (*__x).__layout_)), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1312: libc++ Hardening assertion __alloc_traits::propagate_on_container_swap::value || __layout_.__alloc() == __x.__layout_.__alloc() failed: vector::swap: Either propagate_on_container_swap must be true or the allocators must compare equal\n".as_ptr()));
        __vector_layout_string_allocator_string::__swap(&raw mut (*this).__layout_, &raw mut (*__x).__layout_);
    }
}
