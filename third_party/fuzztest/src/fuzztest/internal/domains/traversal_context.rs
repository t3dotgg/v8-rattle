// Copyright 2026 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h

use crate::imports::ctor_i8_ptr_i32_i8_ptr;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::base::casts::implicit_cast_const_i8_ptr;
use crate::lib::third_party::abseil_cpp::absl::log::internal::check_op::{Check_GTImpl, GetReferenceableValue};
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::{LogMessage, LogMessageFatal};
use crate::lib::third_party::abseil_cpp::absl::log::internal::voidify::Voidify;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::{SourceLocation, SourceLocation_PrivateTag};
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::internal::str_format::bind::FormatSpecTemplate_524292;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::strings::str_format::StrFormat_string_view;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::status::status::ResourceExhaustedError_string_void;
use crate::third_party::abseil_cpp::absl::status::status::Status;
use crate::third_party::fuzztest::src::fuzztest::internal::type_support::{
    GetTypeName_00ee, GetTypeName_0a8a, GetTypeName_0b2a, GetTypeName_0ff6, GetTypeName_13ad, GetTypeName_13e2,
    GetTypeName_1b0d, GetTypeName_1f41, GetTypeName_22b2, GetTypeName_22df, GetTypeName_2a2e, GetTypeName_2b1b,
    GetTypeName_2f93, GetTypeName_3711, GetTypeName_3766, GetTypeName_3828, GetTypeName_3b7b, GetTypeName_4028,
    GetTypeName_40f7, GetTypeName_414c, GetTypeName_4889, GetTypeName_4c19, GetTypeName_4d7a, GetTypeName_4ee3,
    GetTypeName_50cb, GetTypeName_554c, GetTypeName_572e, GetTypeName_590a, GetTypeName_599d, GetTypeName_5c0a,
    GetTypeName_5e56, GetTypeName_6411, GetTypeName_6606, GetTypeName_673f, GetTypeName_6abe, GetTypeName_6b0e,
    GetTypeName_6f6c, GetTypeName_74c9, GetTypeName_74f9, GetTypeName_7c70, GetTypeName_7d29, GetTypeName_8081,
    GetTypeName_840c, GetTypeName_8517, GetTypeName_8f71, GetTypeName_9311, GetTypeName_947d, GetTypeName_978e,
    GetTypeName_9a74, GetTypeName_9aad, GetTypeName_9b97, GetTypeName_9b9d, GetTypeName_9d98,
    GetTypeName_ArbitraryImpl_bool, GetTypeName_ArbitraryImpl_f64, GetTypeName_ArbitraryImpl_i32,
    GetTypeName_ArbitraryImpl_i8, GetTypeName_ArbitraryImpl_u16, GetTypeName_ArbitraryImpl_u32,
    GetTypeName_ArbitraryImpl_u8, GetTypeName_BitFlagCombinationOfImpl_Flag, GetTypeName_Domain_Flags,
    GetTypeName_Domain_Float32, GetTypeName_Domain_FuzzBinopOp, GetTypeName_Domain_FuzzExtMulPairwiseTree,
    GetTypeName_Domain_Module, GetTypeName_Domain_Simd128, GetTypeName_Domain_Value,
    GetTypeName_Domain_vector_FuzzBinopOp, GetTypeName_Domain_vector_u16, GetTypeName_Domain_vector_u8,
    GetTypeName_ElementOfImpl_DefaultExportKind, GetTypeName_ElementOfImpl_DriverActionKind,
    GetTypeName_ElementOfImpl_EdgeKind, GetTypeName_ElementOfImpl_GenericKind, GetTypeName_ElementOfImpl_Nullability,
    GetTypeName_ElementOfImpl_OpKind, GetTypeName_ElementOfImpl_SharedFlag, GetTypeName_ElementOfImpl_ThenSettleKind,
    GetTypeName_ElementOfImpl_Value, GetTypeName_ElementOfImpl_ValueType, GetTypeName_ElementOfImpl_WasmOpcode,
    GetTypeName_ElementOfImpl_WrapperKind, GetTypeName_ElementOfImpl_bool, GetTypeName_ElementOfImpl_i32,
    GetTypeName_ElementOfImpl_i8, GetTypeName_ElementOfImpl_u32, GetTypeName_ElementOfImpl_vector_u16,
    GetTypeName_ElementOfImpl_vector_u8, GetTypeName_FilterImpl_Flags, GetTypeName_FilterImpl_vector_FuzzBinopOp,
    GetTypeName_InGrammarImpl_PatternNode, GetTypeName_InRangeImpl_i32, GetTypeName_InRangeImpl_i8,
    GetTypeName_InRangeImpl_u32, GetTypeName_InRangeImpl_u8, GetTypeName_InRegexpImpl,
    GetTypeName_IndirectDomain_Value, GetTypeName_MapImpl_Lambda_ArbitraryImpl_f64,
    GetTypeName_MapImpl_Lambda_InRangeImpl_i32, GetTypeName_MapImpl_fn_Domain_Value, GetTypeName_OwningDomain_Value,
    GetTypeName_UntypedDomainConcept, GetTypeName_a144, GetTypeName_a4a2, GetTypeName_a618, GetTypeName_a8c4,
    GetTypeName_a996, GetTypeName_aca0, GetTypeName_ad32, GetTypeName_b0e5, GetTypeName_b1a4, GetTypeName_b217,
    GetTypeName_b65c, GetTypeName_b710, GetTypeName_baf9, GetTypeName_bc18, GetTypeName_bd72, GetTypeName_bf56,
    GetTypeName_c117, GetTypeName_c29a, GetTypeName_c9f3, GetTypeName_ce2d, GetTypeName_cf9c, GetTypeName_d407,
    GetTypeName_d476, GetTypeName_d6c6, GetTypeName_dc59, GetTypeName_ddab, GetTypeName_dee8, GetTypeName_e239,
    GetTypeName_e2c7, GetTypeName_e473, GetTypeName_e534, GetTypeName_e681, GetTypeName_ed42, GetTypeName_f495,
    GetTypeName_f5dc, GetTypeName_f8e1, GetTypeName_f9cb, GetTypeName_f9e3, GetTypeName_fc50,
    type_support_internal_GetTypeName_MapImpl_Lambda_InRangeImpl_i8_111_28da4,
    type_support_internal_GetTypeName_MapImpl_Lambda_InRangeImpl_i8_111_e63a1,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalState {
    // The maximum node depth during domain initialization and mutation.
    pub depth_budget: i32,
    // The maximum number of added nodes during domain initialization.
    pub init_budget: i32,
    pub status: Status,
    pub error_trace: vector_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_Domain_Value {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_Domain_vector_u8 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_Domain_vector_u16 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_Domain_vector_FuzzBinopOp {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_Domain_Flags {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_Domain_Float32 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_Domain_Simd128 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_Domain_FuzzBinopOp {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_Domain_FuzzExtMulPairwiseTree {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_Domain_Module {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_IndirectDomain_Value {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_OwningDomain_Value {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_0e7f {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_bdef {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_5e9d {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_8052 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_86ee {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct domain_implementor_TraversalContext_306f_f306f {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_50f0 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_9f93 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_096f {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_9623 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_0ed9 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_53b0 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_562c {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_5c09 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_c595 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_7116 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_6e26 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_6cbe {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_9cf6 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_f452 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_7cef {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_355a {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_adc8 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_2812 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_0269 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_0c96 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_6e6a {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_93f8 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_12ea {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_57ce {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_906d {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_8a38 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_59d3 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_a439 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_8f9e {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_401a {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_c924 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_a842 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ArbitraryImpl_bool {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ArbitraryImpl_i8 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ArbitraryImpl_f64 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ArbitraryImpl_i32 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ArbitraryImpl_u8 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ArbitraryImpl_u32 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ArbitraryImpl_u16 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_377a {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ea2c {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_BitFlagCombinationOfImpl_Flag {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_Value {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_bool {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_i8 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_i32 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_vector_u8 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_vector_u16 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_u32 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_DefaultExportKind {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_DriverActionKind {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_EdgeKind {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_OpKind {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_2876 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_ThenSettleKind {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_WrapperKind {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_SharedFlag {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_e545 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_GenericKind {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_Nullability {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_ValueType {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_WasmOpcode {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_FilterImpl_vector_FuzzBinopOp {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_FilterImpl_Flags {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_InRangeImpl_i8 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_InRangeImpl_i32 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_InRangeImpl_u8 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_InRangeImpl_u32 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_InRegexpImpl {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_edd2 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_MapImpl_Lambda_ArbitraryImpl_f64 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_6e6d {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_cffd {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_bf92c {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_87583 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_33cf {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_fe8b {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_MapImpl_Lambda_InRangeImpl_i32 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_6361 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_16f2 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_6ac7 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_f88f {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_0ba0 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_4fb1 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_291d {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_b6cf {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_MapImpl_fn_Domain_Value {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_70f7 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_41ac {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_896f {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_0c66 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_5509 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_f0f3 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_8017 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_39e7 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_bdaf {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_5c32 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_aba5 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_497f {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_b1e1 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct domain_implementor_TraversalContext_306f_1306f {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_db76 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_4931 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_20ec {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_04e5 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_9371 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_0882 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_6eae {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_194b {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_1e8a {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_4863 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_c2ad {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_92ca {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_02b1 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_fc75 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ae3c {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_74b9 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_621a {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_a930 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_964e {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_9154 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_UntypedDomainConcept {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_4645 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_32a3 {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_8bca {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_InGrammarImpl_PatternNode {
    pub state_: *mut TraversalState,
    pub enter_ok_: bool,
    pub entered_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_Domain_Value_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_IndirectDomain_Value_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_OwningDomain_Value_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_0e7f_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_bdef_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_5e9d_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_8052_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_86ee_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct domain_implementor_TraversalContext_306f_PassthroughTag_bb710 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_50f0_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_9f93_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_096f_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_9623_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_0ed9_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_53b0_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_562c_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_5c09_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_c595_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_7116_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_6e26_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_6cbe_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_9cf6_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_f452_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_7cef_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_355a_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_adc8_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_2812_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_0269_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_0c96_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_6e6a_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_93f8_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_12ea_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_57ce_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_906d_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_8a38_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_59d3_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_a439_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_8f9e_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_401a_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_c924_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_a842_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ArbitraryImpl_bool_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ArbitraryImpl_i8_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ArbitraryImpl_f64_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ArbitraryImpl_i32_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ArbitraryImpl_u8_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ArbitraryImpl_u32_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ArbitraryImpl_u16_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_377a_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ea2c_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_BitFlagCombinationOfImpl_Flag_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_Value_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_bool_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_i8_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_i32_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_vector_u8_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_vector_u16_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_u32_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_DefaultExportKind_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_DriverActionKind_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_EdgeKind_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_OpKind_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_2876_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_ThenSettleKind_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_WrapperKind_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_SharedFlag_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_e545_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_GenericKind_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_Nullability_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_ValueType_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ElementOfImpl_WasmOpcode_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_FilterImpl_vector_FuzzBinopOp_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_FilterImpl_Flags_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_InRangeImpl_i8_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_InRangeImpl_i32_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_InRangeImpl_u8_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_InRangeImpl_u32_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_InRegexpImpl_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_edd2_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_MapImpl_Lambda_ArbitraryImpl_f64_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_6e6d_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_cffd_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_PassthroughTag_af1fc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_PassthroughTag_88b71 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_33cf_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_fe8b_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_MapImpl_Lambda_InRangeImpl_i32_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_6361_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_16f2_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_6ac7_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_f88f_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_0ba0_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_4fb1_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_291d_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_b6cf_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_MapImpl_fn_Domain_Value_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_70f7_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_41ac_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_896f_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_0c66_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_5509_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_f0f3_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_8017_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_39e7_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_bdaf_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_5c32_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_aba5_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_497f_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_b1e1_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct domain_implementor_TraversalContext_306f_PassthroughTag_e3d50 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_db76_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_4931_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_20ec_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_04e5_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_9371_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_0882_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_6eae_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_194b_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_1e8a_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_4863_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_c2ad_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_92ca_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_02b1_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_fc75_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_ae3c_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_74b9_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_621a_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_a930_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_964e_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_9154_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_UntypedDomainConcept_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_4645_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_32a3_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_8bca_PassthroughTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraversalContext_InGrammarImpl_PatternNode_PassthroughTag {
    pub _empty: u8,
}

impl TraversalContext_Domain_Value {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_Domain_Value_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_IndirectDomain_Value {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_IndirectDomain_Value_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_OwningDomain_Value {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_OwningDomain_Value_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_0e7f {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_0e7f_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_bdef {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_bdef_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_5e9d {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_5e9d_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_8052 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_8052_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_86ee {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_86ee_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl domain_implementor_TraversalContext_306f_f306f {
    #[inline]
    pub unsafe fn new(
        state: *mut TraversalState,
        p2: domain_implementor_TraversalContext_306f_PassthroughTag_bb710,
    ) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_50f0 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_50f0_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_9f93 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_9f93_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_096f {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_096f_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_9623 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_9623_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_0ed9 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_0ed9_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_53b0 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_53b0_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_562c {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_562c_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_5c09 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_5c09_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_c595 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_c595_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_7116 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_7116_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_6e26 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_6e26_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_6cbe {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_6cbe_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_9cf6 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_9cf6_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_f452 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_f452_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_7cef {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_7cef_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_355a {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_355a_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_adc8 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_adc8_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_2812 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_2812_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_0269 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_0269_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_0c96 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_0c96_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_6e6a {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_6e6a_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_93f8 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_93f8_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_12ea {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_12ea_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_57ce {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_57ce_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_906d {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_906d_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_8a38 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_8a38_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_59d3 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_59d3_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_a439 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_a439_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_8f9e {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_8f9e_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_401a {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_401a_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_c924 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_c924_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_a842 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_a842_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_ArbitraryImpl_bool {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_ArbitraryImpl_bool_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_ArbitraryImpl_i8 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_ArbitraryImpl_i8_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_ArbitraryImpl_f64 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_ArbitraryImpl_f64_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_ArbitraryImpl_i32 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_ArbitraryImpl_i32_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_ArbitraryImpl_u8 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_ArbitraryImpl_u8_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_ArbitraryImpl_u32 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_ArbitraryImpl_u32_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_ArbitraryImpl_u16 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_ArbitraryImpl_u16_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_377a {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_377a_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_ea2c {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_ea2c_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_BitFlagCombinationOfImpl_Flag {
    #[inline]
    pub unsafe fn new(
        state: *mut TraversalState,
        p2: TraversalContext_BitFlagCombinationOfImpl_Flag_PassthroughTag,
    ) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_ElementOfImpl_Value {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_ElementOfImpl_Value_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_ElementOfImpl_bool {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_ElementOfImpl_bool_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_ElementOfImpl_i8 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_ElementOfImpl_i8_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_ElementOfImpl_i32 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_ElementOfImpl_i32_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_ElementOfImpl_vector_u8 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_ElementOfImpl_vector_u8_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_ElementOfImpl_vector_u16 {
    #[inline]
    pub unsafe fn new(
        state: *mut TraversalState,
        p2: TraversalContext_ElementOfImpl_vector_u16_PassthroughTag,
    ) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_ElementOfImpl_u32 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_ElementOfImpl_u32_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_ElementOfImpl_DefaultExportKind {
    #[inline]
    pub unsafe fn new(
        state: *mut TraversalState,
        p2: TraversalContext_ElementOfImpl_DefaultExportKind_PassthroughTag,
    ) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_ElementOfImpl_DriverActionKind {
    #[inline]
    pub unsafe fn new(
        state: *mut TraversalState,
        p2: TraversalContext_ElementOfImpl_DriverActionKind_PassthroughTag,
    ) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_ElementOfImpl_EdgeKind {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_ElementOfImpl_EdgeKind_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_ElementOfImpl_OpKind {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_ElementOfImpl_OpKind_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_2876 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_2876_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_ElementOfImpl_ThenSettleKind {
    #[inline]
    pub unsafe fn new(
        state: *mut TraversalState,
        p2: TraversalContext_ElementOfImpl_ThenSettleKind_PassthroughTag,
    ) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_ElementOfImpl_WrapperKind {
    #[inline]
    pub unsafe fn new(
        state: *mut TraversalState,
        p2: TraversalContext_ElementOfImpl_WrapperKind_PassthroughTag,
    ) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_ElementOfImpl_SharedFlag {
    #[inline]
    pub unsafe fn new(
        state: *mut TraversalState,
        p2: TraversalContext_ElementOfImpl_SharedFlag_PassthroughTag,
    ) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_e545 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_e545_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_ElementOfImpl_GenericKind {
    #[inline]
    pub unsafe fn new(
        state: *mut TraversalState,
        p2: TraversalContext_ElementOfImpl_GenericKind_PassthroughTag,
    ) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_ElementOfImpl_Nullability {
    #[inline]
    pub unsafe fn new(
        state: *mut TraversalState,
        p2: TraversalContext_ElementOfImpl_Nullability_PassthroughTag,
    ) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_ElementOfImpl_ValueType {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_ElementOfImpl_ValueType_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_ElementOfImpl_WasmOpcode {
    #[inline]
    pub unsafe fn new(
        state: *mut TraversalState,
        p2: TraversalContext_ElementOfImpl_WasmOpcode_PassthroughTag,
    ) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_FilterImpl_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn new(
        state: *mut TraversalState,
        p2: TraversalContext_FilterImpl_vector_FuzzBinopOp_PassthroughTag,
    ) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_FilterImpl_Flags {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_FilterImpl_Flags_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_InRangeImpl_i8 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_InRangeImpl_i8_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_InRangeImpl_i32_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_InRangeImpl_u8 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_InRangeImpl_u8_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_InRangeImpl_u32 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_InRangeImpl_u32_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_InRegexpImpl {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_InRegexpImpl_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_edd2 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_edd2_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_MapImpl_Lambda_ArbitraryImpl_f64 {
    #[inline]
    pub unsafe fn new(
        state: *mut TraversalState,
        p2: TraversalContext_MapImpl_Lambda_ArbitraryImpl_f64_PassthroughTag,
    ) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_6e6d {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_6e6d_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_cffd {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_cffd_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_87583 {
    #[inline]
    pub unsafe fn new(
        state: *mut TraversalState,
        p2: domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_PassthroughTag_af1fc,
    ) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_bf92c {
    #[inline]
    pub unsafe fn new(
        state: *mut TraversalState,
        p2: domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_PassthroughTag_88b71,
    ) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_33cf {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_33cf_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_fe8b {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_fe8b_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_MapImpl_Lambda_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn new(
        state: *mut TraversalState,
        p2: TraversalContext_MapImpl_Lambda_InRangeImpl_i32_PassthroughTag,
    ) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_6361 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_6361_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_16f2 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_16f2_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_6ac7 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_6ac7_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_f88f {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_f88f_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_0ba0 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_0ba0_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_4fb1 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_4fb1_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_291d {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_291d_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_b6cf {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_b6cf_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_MapImpl_fn_Domain_Value {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_MapImpl_fn_Domain_Value_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_70f7 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_70f7_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_41ac {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_41ac_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_896f {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_896f_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_0c66 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_0c66_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_5509 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_5509_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_f0f3 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_f0f3_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_8017 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_8017_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_39e7 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_39e7_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_bdaf {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_bdaf_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_5c32 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_5c32_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_aba5 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_aba5_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_497f {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_497f_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_b1e1 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_b1e1_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl domain_implementor_TraversalContext_306f_1306f {
    #[inline]
    pub unsafe fn new(
        state: *mut TraversalState,
        p2: domain_implementor_TraversalContext_306f_PassthroughTag_e3d50,
    ) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_db76 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_db76_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_4931 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_4931_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_20ec {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_20ec_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_04e5 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_04e5_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_9371 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_9371_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_0882 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_0882_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_6eae {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_6eae_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_194b {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_194b_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_1e8a {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_1e8a_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_4863 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_4863_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_c2ad {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_c2ad_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_92ca {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_92ca_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_02b1 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_02b1_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_fc75 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_fc75_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_ae3c {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_ae3c_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_74b9 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_74b9_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_621a {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_621a_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_a930 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_a930_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_964e {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_964e_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_9154 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_9154_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_UntypedDomainConcept {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_UntypedDomainConcept_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_4645 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_4645_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_32a3 {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_32a3_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_8bca {
    #[inline]
    pub unsafe fn new(state: *mut TraversalState, p2: TraversalContext_8bca_PassthroughTag) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_InGrammarImpl_PatternNode {
    #[inline]
    pub unsafe fn new(
        state: *mut TraversalState,
        p2: TraversalContext_InGrammarImpl_PatternNode_PassthroughTag,
    ) -> Self {
        Self { state_: state, enter_ok_: false, entered_: false }
    }
}

impl TraversalContext_Domain_Value {
    #[inline]
    pub unsafe fn new_3476(other: *const domain_implementor_TraversalContext_306f_f306f) -> Self {
        let mut this = Self {
            state_: domain_implementor_TraversalContext_306f_f306f::state(other),
            enter_ok_: false,
            entered_: false,
        };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_1c49(other: *const TraversalContext_4931) -> Self {
        let mut this = Self { state_: TraversalContext_4931::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_Domain_vector_u8 {
    #[inline]
    pub unsafe fn new_4127(other: *const TraversalContext_562c) -> Self {
        let mut this = Self { state_: TraversalContext_562c::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_Domain_vector_u16 {
    #[inline]
    pub unsafe fn new_9aa7(other: *const TraversalContext_5c09) -> Self {
        let mut this = Self { state_: TraversalContext_5c09::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_Domain_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn new_FilterImpl_vector_FuzzBinopOp(
        other: *const TraversalContext_FilterImpl_vector_FuzzBinopOp,
    ) -> Self {
        let mut this = Self {
            state_: TraversalContext_FilterImpl_vector_FuzzBinopOp::state(other),
            enter_ok_: false,
            entered_: false,
        };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_Domain_Flags {
    #[inline]
    pub unsafe fn new_a14d(other: *const TraversalContext_562c) -> Self {
        let mut this = Self { state_: TraversalContext_562c::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_d723(other: *const TraversalContext_5c09) -> Self {
        let mut this = Self { state_: TraversalContext_5c09::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_FilterImpl_Flags(other: *const TraversalContext_FilterImpl_Flags) -> Self {
        let mut this =
            Self { state_: TraversalContext_FilterImpl_Flags::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_Domain_Float32 {
    #[inline]
    pub unsafe fn new_7b81(other: *const TraversalContext_7cef) -> Self {
        let mut this = Self { state_: TraversalContext_7cef::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_febb(other: *const TraversalContext_355a) -> Self {
        let mut this = Self { state_: TraversalContext_355a::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_Domain_Simd128 {
    #[inline]
    pub unsafe fn new_9e58(other: *const TraversalContext_5e9d) -> Self {
        let mut this = Self { state_: TraversalContext_5e9d::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_f30d(other: *const TraversalContext_8052) -> Self {
        let mut this = Self { state_: TraversalContext_8052::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_2c70(other: *const TraversalContext_86ee) -> Self {
        let mut this = Self { state_: TraversalContext_86ee::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_b0c9(other: *const TraversalContext_adc8) -> Self {
        let mut this = Self { state_: TraversalContext_adc8::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_Domain_FuzzBinopOp {
    #[inline]
    pub unsafe fn new_69c2(other: *const TraversalContext_ae3c) -> Self {
        let mut this = Self { state_: TraversalContext_ae3c::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_Domain_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn new_c883(other: *const TraversalContext_9623) -> Self {
        let mut this = Self { state_: TraversalContext_9623::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_Domain_Module {
    #[inline]
    pub unsafe fn new_779b(other: *const TraversalContext_621a) -> Self {
        let mut this = Self { state_: TraversalContext_621a::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_bdef {
    #[inline]
    pub unsafe fn new_9cac(other: *const TraversalContext_2812) -> Self {
        let mut this = Self { state_: TraversalContext_2812::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_5e9d {
    #[inline]
    pub unsafe fn new_c874(other: *const TraversalContext_0269) -> Self {
        let mut this = Self { state_: TraversalContext_0269::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_8052 {
    #[inline]
    pub unsafe fn new_725e(other: *const TraversalContext_f452) -> Self {
        let mut this = Self { state_: TraversalContext_f452::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_86ee {
    #[inline]
    pub unsafe fn new_da01(other: *const TraversalContext_9623) -> Self {
        let mut this = Self { state_: TraversalContext_9623::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_ac0b(other: *const TraversalContext_2812) -> Self {
        let mut this = Self { state_: TraversalContext_2812::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_0c96 {
    #[inline]
    pub unsafe fn new_d8dd(other: *const TraversalContext_4863) -> Self {
        let mut this = Self { state_: TraversalContext_4863::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_6e6a {
    #[inline]
    pub unsafe fn new_8335(other: *const TraversalContext_c2ad) -> Self {
        let mut this = Self { state_: TraversalContext_c2ad::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_93f8 {
    #[inline]
    pub unsafe fn new_87ec(other: *const TraversalContext_9cf6) -> Self {
        let mut this = Self { state_: TraversalContext_9cf6::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_12ea {
    #[inline]
    pub unsafe fn new_9e18(other: *const TraversalContext_92ca) -> Self {
        let mut this = Self { state_: TraversalContext_92ca::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_57ce {
    #[inline]
    pub unsafe fn new_9f90(other: *const TraversalContext_02b1) -> Self {
        let mut this = Self { state_: TraversalContext_02b1::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_906d {
    #[inline]
    pub unsafe fn new_e6d4(other: *const TraversalContext_12ea) -> Self {
        let mut this = Self { state_: TraversalContext_12ea::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_59d3 {
    #[inline]
    pub unsafe fn new_a161(other: *const TraversalContext_8a38) -> Self {
        let mut this = Self { state_: TraversalContext_8a38::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_e0db(other: *const TraversalContext_74b9) -> Self {
        let mut this = Self { state_: TraversalContext_74b9::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_ArbitraryImpl_bool {
    #[inline]
    pub unsafe fn new_0f7a(other: *const TraversalContext_50f0) -> Self {
        let mut this = Self { state_: TraversalContext_50f0::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_3f38(other: *const TraversalContext_9623) -> Self {
        let mut this = Self { state_: TraversalContext_9623::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_599e(other: *const TraversalContext_f452) -> Self {
        let mut this = Self { state_: TraversalContext_f452::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_b45c(other: *const TraversalContext_2812) -> Self {
        let mut this = Self { state_: TraversalContext_2812::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_30c6(other: *const TraversalContext_0269) -> Self {
        let mut this = Self { state_: TraversalContext_0269::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_2edc(other: *const TraversalContext_59d3) -> Self {
        let mut this = Self { state_: TraversalContext_59d3::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_ArbitraryImpl_i8 {
    #[inline]
    pub unsafe fn new_5b12(other: *const domain_implementor_TraversalContext_306f_1306f) -> Self {
        let mut this = Self {
            state_: domain_implementor_TraversalContext_306f_1306f::state(other),
            enter_ok_: false,
            entered_: false,
        };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_ArbitraryImpl_i32 {
    #[inline]
    pub unsafe fn new_60f9(other: *const TraversalContext_0e7f) -> Self {
        let mut this = Self { state_: TraversalContext_0e7f::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_7665(other: *const TraversalContext_50f0) -> Self {
        let mut this = Self { state_: TraversalContext_50f0::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_04df(other: *const TraversalContext_9f93) -> Self {
        let mut this = Self { state_: TraversalContext_9f93::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_ArbitraryImpl_u8 {
    #[inline]
    pub unsafe fn new_31a7(other: *const TraversalContext_0c96) -> Self {
        let mut this = Self { state_: TraversalContext_0c96::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_0266(other: *const TraversalContext_6e6a) -> Self {
        let mut this = Self { state_: TraversalContext_6e6a::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_4a1e(other: *const TraversalContext_57ce) -> Self {
        let mut this = Self { state_: TraversalContext_57ce::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_55c9(other: *const TraversalContext_906d) -> Self {
        let mut this = Self { state_: TraversalContext_906d::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_a476(other: *const TraversalContext_04e5) -> Self {
        let mut this = Self { state_: TraversalContext_04e5::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_ArbitraryImpl_u16 {
    #[inline]
    pub unsafe fn new_cb74(other: *const TraversalContext_6eae) -> Self {
        let mut this = Self { state_: TraversalContext_6eae::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_ea2c {
    #[inline]
    pub unsafe fn new_0910(other: *const TraversalContext_0ed9) -> Self {
        let mut this = Self { state_: TraversalContext_0ed9::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_ElementOfImpl_bool {
    #[inline]
    pub unsafe fn new_be97(other: *const TraversalContext_c924) -> Self {
        let mut this = Self { state_: TraversalContext_c924::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_ElementOfImpl_DefaultExportKind {
    #[inline]
    pub unsafe fn new_bd91(other: *const TraversalContext_12ea) -> Self {
        let mut this = Self { state_: TraversalContext_12ea::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_ElementOfImpl_DriverActionKind {
    #[inline]
    pub unsafe fn new_9cae(other: *const TraversalContext_0c96) -> Self {
        let mut this = Self { state_: TraversalContext_0c96::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_ElementOfImpl_EdgeKind {
    #[inline]
    pub unsafe fn new_84c8(other: *const TraversalContext_6e6a) -> Self {
        let mut this = Self { state_: TraversalContext_6e6a::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_ElementOfImpl_OpKind {
    #[inline]
    pub unsafe fn new_0561(other: *const TraversalContext_57ce) -> Self {
        let mut this = Self { state_: TraversalContext_57ce::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_0b7b(other: *const TraversalContext_906d) -> Self {
        let mut this = Self { state_: TraversalContext_906d::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_2876 {
    #[inline]
    pub unsafe fn new_0c88(other: *const TraversalContext_fc75) -> Self {
        let mut this = Self { state_: TraversalContext_fc75::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_ElementOfImpl_ThenSettleKind {
    #[inline]
    pub unsafe fn new_e0ec(other: *const TraversalContext_906d) -> Self {
        let mut this = Self { state_: TraversalContext_906d::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_ElementOfImpl_WrapperKind {
    #[inline]
    pub unsafe fn new_8cbc(other: *const TraversalContext_57ce) -> Self {
        let mut this = Self { state_: TraversalContext_57ce::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_ElementOfImpl_ValueType {
    #[inline]
    pub unsafe fn new_6a58(other: *const TraversalContext_401a) -> Self {
        let mut this = Self { state_: TraversalContext_401a::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_ElementOfImpl_WasmOpcode {
    #[inline]
    pub unsafe fn new_e555(other: *const TraversalContext_f452) -> Self {
        let mut this = Self { state_: TraversalContext_f452::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_cf00(other: *const TraversalContext_7cef) -> Self {
        let mut this = Self { state_: TraversalContext_7cef::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_64d5(other: *const TraversalContext_355a) -> Self {
        let mut this = Self { state_: TraversalContext_355a::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_efae(other: *const TraversalContext_adc8) -> Self {
        let mut this = Self { state_: TraversalContext_adc8::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_95a3(other: *const TraversalContext_2812) -> Self {
        let mut this = Self { state_: TraversalContext_2812::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_107a(other: *const TraversalContext_0269) -> Self {
        let mut this = Self { state_: TraversalContext_0269::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_FilterImpl_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn new_568e(other: *const TraversalContext_adc8) -> Self {
        let mut this = Self { state_: TraversalContext_adc8::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_InRangeImpl_i8 {
    #[inline]
    pub unsafe fn new_5ae7(other: *const TraversalContext_db76) -> Self {
        let mut this = Self { state_: TraversalContext_db76::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn new_6653(other: *const TraversalContext_096f) -> Self {
        let mut this = Self { state_: TraversalContext_096f::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_7682(other: *const TraversalContext_9623) -> Self {
        let mut this = Self { state_: TraversalContext_9623::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_7127(other: *const TraversalContext_6e26) -> Self {
        let mut this = Self { state_: TraversalContext_6e26::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_7887(other: *const TraversalContext_f452) -> Self {
        let mut this = Self { state_: TraversalContext_f452::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_41ba(other: *const TraversalContext_2812) -> Self {
        let mut this = Self { state_: TraversalContext_2812::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_1132(other: *const TraversalContext_0269) -> Self {
        let mut this = Self { state_: TraversalContext_0269::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_206c(other: *const TraversalContext_20ec) -> Self {
        let mut this = Self { state_: TraversalContext_20ec::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_InRangeImpl_u8 {
    #[inline]
    pub unsafe fn new_ae16(other: *const TraversalContext_bdef) -> Self {
        let mut this = Self { state_: TraversalContext_bdef::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_f451(other: *const TraversalContext_0269) -> Self {
        let mut this = Self { state_: TraversalContext_0269::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_8bf4(other: *const TraversalContext_12ea) -> Self {
        let mut this = Self { state_: TraversalContext_12ea::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_87583 {
    #[inline]
    pub unsafe fn new_3266(other: *const TraversalContext_9371) -> Self {
        let mut this = Self { state_: TraversalContext_9371::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_bf92c {
    #[inline]
    pub unsafe fn new_aae6(other: *const TraversalContext_194b) -> Self {
        let mut this = Self { state_: TraversalContext_194b::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_fe8b {
    #[inline]
    pub unsafe fn new_a534(other: *const TraversalContext_0882) -> Self {
        let mut this = Self { state_: TraversalContext_0882::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_33cf {
    #[inline]
    pub unsafe fn new_efcc(other: *const TraversalContext_1e8a) -> Self {
        let mut this = Self { state_: TraversalContext_1e8a::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_0ba0 {
    #[inline]
    pub unsafe fn new_d32c(other: *const TraversalContext_964e) -> Self {
        let mut this = Self { state_: TraversalContext_964e::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_4fb1 {
    #[inline]
    pub unsafe fn new_9f1e(other: *const TraversalContext_9154) -> Self {
        let mut this = Self { state_: TraversalContext_9154::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_MapImpl_fn_Domain_Value {
    #[inline]
    pub unsafe fn new_aa3f(other: *const TraversalContext_7116) -> Self {
        let mut this = Self { state_: TraversalContext_7116::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_896f {
    #[inline]
    pub unsafe fn new_47e1(other: *const TraversalContext_a930) -> Self {
        let mut this = Self { state_: TraversalContext_a930::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_5509 {
    #[inline]
    pub unsafe fn new_55f5(other: *const TraversalContext_0269) -> Self {
        let mut this = Self { state_: TraversalContext_0269::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_aba5 {
    #[inline]
    pub unsafe fn new_e545(other: *const TraversalContext_59d3) -> Self {
        let mut this = Self { state_: TraversalContext_59d3::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl domain_implementor_TraversalContext_306f_1306f {
    #[inline]
    pub unsafe fn new_8246(other: *const domain_implementor_TraversalContext_306f_f306f) -> Self {
        let mut this = Self {
            state_: domain_implementor_TraversalContext_306f_f306f::state(other),
            enter_ok_: false,
            entered_: false,
        };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_274d(other: *const TraversalContext_c595) -> Self {
        let mut this = Self { state_: TraversalContext_c595::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_db76 {
    #[inline]
    pub unsafe fn new_3672(other: *const TraversalContext_53b0) -> Self {
        let mut this = Self { state_: TraversalContext_53b0::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_20ec {
    #[inline]
    pub unsafe fn new_7a13(other: *const TraversalContext_6e26) -> Self {
        let mut this = Self { state_: TraversalContext_6e26::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_04e5 {
    #[inline]
    pub unsafe fn new_8da0(other: *const TraversalContext_50f0) -> Self {
        let mut this = Self { state_: TraversalContext_50f0::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_af8d(other: *const TraversalContext_9f93) -> Self {
        let mut this = Self { state_: TraversalContext_9f93::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_4863 {
    #[inline]
    pub unsafe fn new_de73(other: *const TraversalContext_93f8) -> Self {
        let mut this = Self { state_: TraversalContext_93f8::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_c2ad {
    #[inline]
    pub unsafe fn new_d62a(other: *const TraversalContext_12ea) -> Self {
        let mut this = Self { state_: TraversalContext_12ea::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_92ca {
    #[inline]
    pub unsafe fn new_73b8(other: *const TraversalContext_93f8) -> Self {
        let mut this = Self { state_: TraversalContext_93f8::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_02b1 {
    #[inline]
    pub unsafe fn new_ff09(other: *const TraversalContext_12ea) -> Self {
        let mut this = Self { state_: TraversalContext_12ea::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_fc75 {
    #[inline]
    pub unsafe fn new_a01b(other: *const TraversalContext_93f8) -> Self {
        let mut this = Self { state_: TraversalContext_93f8::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_74b9 {
    #[inline]
    pub unsafe fn new_6eb2(other: *const TraversalContext_a842) -> Self {
        let mut this = Self { state_: TraversalContext_a842::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_621a {
    #[inline]
    pub unsafe fn new_abc4(other: *const TraversalContext_6cbe) -> Self {
        let mut this = Self { state_: TraversalContext_6cbe::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_a930 {
    #[inline]
    pub unsafe fn new_b0da(other: *const TraversalContext_8f9e) -> Self {
        let mut this = Self { state_: TraversalContext_8f9e::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_964e {
    #[inline]
    pub unsafe fn new_c5cc(other: *const TraversalContext_c924) -> Self {
        let mut this = Self { state_: TraversalContext_c924::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_9154 {
    #[inline]
    pub unsafe fn new_71f5(other: *const TraversalContext_a439) -> Self {
        let mut this = Self { state_: TraversalContext_a439::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_InGrammarImpl_PatternNode {
    #[inline]
    pub unsafe fn new_602e(other: *const TraversalContext_562c) -> Self {
        let mut this = Self { state_: TraversalContext_562c::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_03fc(other: *const TraversalContext_5c09) -> Self {
        let mut this = Self { state_: TraversalContext_5c09::state(other), enter_ok_: false, entered_: false };
        Self::Enter(&raw mut this);
        this
    }
}

impl TraversalContext_Domain_Value {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_Domain_vector_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_Domain_vector_u16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_Domain_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_Domain_Flags {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_Domain_Float32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_Domain_Simd128 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_Domain_FuzzBinopOp {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_Domain_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_Domain_Module {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_IndirectDomain_Value {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_OwningDomain_Value {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_0e7f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_bdef {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_5e9d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_8052 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_86ee {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl domain_implementor_TraversalContext_306f_f306f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_50f0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_9f93 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_096f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_9623 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_0ed9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_53b0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_562c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_5c09 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_c595 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_7116 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_6e26 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_6cbe {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_9cf6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_f452 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_7cef {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_355a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_adc8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_2812 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_0269 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_0c96 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_6e6a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_93f8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_12ea {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_57ce {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_906d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_8a38 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_59d3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_a439 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_8f9e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_401a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_c924 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_a842 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_ArbitraryImpl_bool {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_ArbitraryImpl_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_ArbitraryImpl_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_ArbitraryImpl_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_ArbitraryImpl_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_ArbitraryImpl_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_ArbitraryImpl_u16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_377a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_ea2c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_BitFlagCombinationOfImpl_Flag {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_ElementOfImpl_Value {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_ElementOfImpl_bool {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_ElementOfImpl_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_ElementOfImpl_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_ElementOfImpl_vector_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_ElementOfImpl_vector_u16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_ElementOfImpl_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_ElementOfImpl_DefaultExportKind {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_ElementOfImpl_DriverActionKind {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_ElementOfImpl_EdgeKind {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_ElementOfImpl_OpKind {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_2876 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_ElementOfImpl_ThenSettleKind {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_ElementOfImpl_WrapperKind {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_ElementOfImpl_SharedFlag {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_e545 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_ElementOfImpl_GenericKind {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_ElementOfImpl_Nullability {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_ElementOfImpl_ValueType {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_ElementOfImpl_WasmOpcode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_FilterImpl_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_FilterImpl_Flags {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_InRangeImpl_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_InRangeImpl_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_InRangeImpl_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_InRegexpImpl {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_edd2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_MapImpl_Lambda_ArbitraryImpl_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_6e6d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_cffd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_bf92c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_87583 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_33cf {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_fe8b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_MapImpl_Lambda_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_6361 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_16f2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_6ac7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_f88f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_0ba0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_4fb1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_291d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_b6cf {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_MapImpl_fn_Domain_Value {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_70f7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_41ac {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_896f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_0c66 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_5509 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_f0f3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_8017 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_39e7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_bdaf {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_5c32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_aba5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_497f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_b1e1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl domain_implementor_TraversalContext_306f_1306f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_db76 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_4931 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_20ec {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_04e5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_9371 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_0882 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_6eae {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_194b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_1e8a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_4863 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_c2ad {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_92ca {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_02b1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_fc75 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_ae3c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_74b9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_621a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_a930 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_964e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_9154 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_UntypedDomainConcept {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_4645 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_32a3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_8bca {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl TraversalContext_InGrammarImpl_PatternNode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Exit(this); }
}

impl domain_implementor_TraversalContext_306f_1306f {
    #[inline]
    pub unsafe fn IsResourceExhausted(this: *const Self) -> bool {
        (*(*this).state_).depth_budget < 0 || (*(*this).state_).init_budget < 0
    }
}

impl TraversalContext_db76 {
    #[inline]
    pub unsafe fn IsResourceExhausted(this: *const Self) -> bool {
        (*(*this).state_).depth_budget < 0 || (*(*this).state_).init_budget < 0
    }
}

impl TraversalContext_4931 {
    #[inline]
    pub unsafe fn IsResourceExhausted(this: *const Self) -> bool {
        (*(*this).state_).depth_budget < 0 || (*(*this).state_).init_budget < 0
    }
}

impl TraversalContext_20ec {
    #[inline]
    pub unsafe fn IsResourceExhausted(this: *const Self) -> bool {
        (*(*this).state_).depth_budget < 0 || (*(*this).state_).init_budget < 0
    }
}

impl TraversalContext_04e5 {
    #[inline]
    pub unsafe fn IsResourceExhausted(this: *const Self) -> bool {
        (*(*this).state_).depth_budget < 0 || (*(*this).state_).init_budget < 0
    }
}

impl TraversalContext_9371 {
    #[inline]
    pub unsafe fn IsResourceExhausted(this: *const Self) -> bool {
        (*(*this).state_).depth_budget < 0 || (*(*this).state_).init_budget < 0
    }
}

impl TraversalContext_0882 {
    #[inline]
    pub unsafe fn IsResourceExhausted(this: *const Self) -> bool {
        (*(*this).state_).depth_budget < 0 || (*(*this).state_).init_budget < 0
    }
}

impl TraversalContext_6eae {
    #[inline]
    pub unsafe fn IsResourceExhausted(this: *const Self) -> bool {
        (*(*this).state_).depth_budget < 0 || (*(*this).state_).init_budget < 0
    }
}

impl TraversalContext_194b {
    #[inline]
    pub unsafe fn IsResourceExhausted(this: *const Self) -> bool {
        (*(*this).state_).depth_budget < 0 || (*(*this).state_).init_budget < 0
    }
}

impl TraversalContext_1e8a {
    #[inline]
    pub unsafe fn IsResourceExhausted(this: *const Self) -> bool {
        (*(*this).state_).depth_budget < 0 || (*(*this).state_).init_budget < 0
    }
}

impl TraversalContext_4863 {
    #[inline]
    pub unsafe fn IsResourceExhausted(this: *const Self) -> bool {
        (*(*this).state_).depth_budget < 0 || (*(*this).state_).init_budget < 0
    }
}

impl TraversalContext_c2ad {
    #[inline]
    pub unsafe fn IsResourceExhausted(this: *const Self) -> bool {
        (*(*this).state_).depth_budget < 0 || (*(*this).state_).init_budget < 0
    }
}

impl TraversalContext_92ca {
    #[inline]
    pub unsafe fn IsResourceExhausted(this: *const Self) -> bool {
        (*(*this).state_).depth_budget < 0 || (*(*this).state_).init_budget < 0
    }
}

impl TraversalContext_02b1 {
    #[inline]
    pub unsafe fn IsResourceExhausted(this: *const Self) -> bool {
        (*(*this).state_).depth_budget < 0 || (*(*this).state_).init_budget < 0
    }
}

impl TraversalContext_fc75 {
    #[inline]
    pub unsafe fn IsResourceExhausted(this: *const Self) -> bool {
        (*(*this).state_).depth_budget < 0 || (*(*this).state_).init_budget < 0
    }
}

impl TraversalContext_ae3c {
    #[inline]
    pub unsafe fn IsResourceExhausted(this: *const Self) -> bool {
        (*(*this).state_).depth_budget < 0 || (*(*this).state_).init_budget < 0
    }
}

impl TraversalContext_74b9 {
    #[inline]
    pub unsafe fn IsResourceExhausted(this: *const Self) -> bool {
        (*(*this).state_).depth_budget < 0 || (*(*this).state_).init_budget < 0
    }
}

impl TraversalContext_621a {
    #[inline]
    pub unsafe fn IsResourceExhausted(this: *const Self) -> bool {
        (*(*this).state_).depth_budget < 0 || (*(*this).state_).init_budget < 0
    }
}

impl TraversalContext_a930 {
    #[inline]
    pub unsafe fn IsResourceExhausted(this: *const Self) -> bool {
        (*(*this).state_).depth_budget < 0 || (*(*this).state_).init_budget < 0
    }
}

impl TraversalContext_964e {
    #[inline]
    pub unsafe fn IsResourceExhausted(this: *const Self) -> bool {
        (*(*this).state_).depth_budget < 0 || (*(*this).state_).init_budget < 0
    }
}

impl TraversalContext_9154 {
    #[inline]
    pub unsafe fn IsResourceExhausted(this: *const Self) -> bool {
        (*(*this).state_).depth_budget < 0 || (*(*this).state_).init_budget < 0
    }
}

impl domain_implementor_TraversalContext_306f_1306f {
    #[inline]
    pub unsafe fn FailWithBudgetExceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(FormatSpecTemplate_524292);
                let mut t_4 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = FormatSpecTemplate_524292::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_ce2d();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                })
            };
        }
    }
}

impl TraversalContext_db76 {
    #[inline]
    pub unsafe fn FailWithBudgetExceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(FormatSpecTemplate_524292);
                let mut t_4 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = FormatSpecTemplate_524292::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_cf9c();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                })
            };
        }
    }
}

impl TraversalContext_4931 {
    #[inline]
    pub unsafe fn FailWithBudgetExceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(FormatSpecTemplate_524292);
                let mut t_4 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = FormatSpecTemplate_524292::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_dc59();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                })
            };
        }
    }
}

impl TraversalContext_20ec {
    #[inline]
    pub unsafe fn FailWithBudgetExceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(FormatSpecTemplate_524292);
                let mut t_4 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = FormatSpecTemplate_524292::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_0a8a();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                })
            };
        }
    }
}

impl TraversalContext_04e5 {
    #[inline]
    pub unsafe fn FailWithBudgetExceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(FormatSpecTemplate_524292);
                let mut t_4 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = FormatSpecTemplate_524292::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_a4a2();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                })
            };
        }
    }
}

impl TraversalContext_9371 {
    #[inline]
    pub unsafe fn FailWithBudgetExceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(FormatSpecTemplate_524292);
                let mut t_4 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = FormatSpecTemplate_524292::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_13ad();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                })
            };
        }
    }
}

impl TraversalContext_0882 {
    #[inline]
    pub unsafe fn FailWithBudgetExceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(FormatSpecTemplate_524292);
                let mut t_4 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = FormatSpecTemplate_524292::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_e473();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                })
            };
        }
    }
}

impl TraversalContext_6eae {
    #[inline]
    pub unsafe fn FailWithBudgetExceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(FormatSpecTemplate_524292);
                let mut t_4 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = FormatSpecTemplate_524292::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_414c();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                })
            };
        }
    }
}

impl TraversalContext_194b {
    #[inline]
    pub unsafe fn FailWithBudgetExceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(FormatSpecTemplate_524292);
                let mut t_4 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = FormatSpecTemplate_524292::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_673f();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                })
            };
        }
    }
}

impl TraversalContext_1e8a {
    #[inline]
    pub unsafe fn FailWithBudgetExceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(FormatSpecTemplate_524292);
                let mut t_4 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = FormatSpecTemplate_524292::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_e681();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                })
            };
        }
    }
}

impl TraversalContext_4863 {
    #[inline]
    pub unsafe fn FailWithBudgetExceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(FormatSpecTemplate_524292);
                let mut t_4 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = FormatSpecTemplate_524292::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_74c9();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                })
            };
        }
    }
}

impl TraversalContext_c2ad {
    #[inline]
    pub unsafe fn FailWithBudgetExceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(FormatSpecTemplate_524292);
                let mut t_4 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = FormatSpecTemplate_524292::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_ed42();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                })
            };
        }
    }
}

impl TraversalContext_92ca {
    #[inline]
    pub unsafe fn FailWithBudgetExceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(FormatSpecTemplate_524292);
                let mut t_4 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = FormatSpecTemplate_524292::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_8081();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                })
            };
        }
    }
}

impl TraversalContext_02b1 {
    #[inline]
    pub unsafe fn FailWithBudgetExceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(FormatSpecTemplate_524292);
                let mut t_4 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = FormatSpecTemplate_524292::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_4d7a();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                })
            };
        }
    }
}

impl TraversalContext_fc75 {
    #[inline]
    pub unsafe fn FailWithBudgetExceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(FormatSpecTemplate_524292);
                let mut t_4 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = FormatSpecTemplate_524292::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_2b1b();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                })
            };
        }
    }
}

impl TraversalContext_ae3c {
    #[inline]
    pub unsafe fn FailWithBudgetExceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(FormatSpecTemplate_524292);
                let mut t_4 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = FormatSpecTemplate_524292::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_ad32();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                })
            };
        }
    }
}

impl TraversalContext_74b9 {
    #[inline]
    pub unsafe fn FailWithBudgetExceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(FormatSpecTemplate_524292);
                let mut t_4 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = FormatSpecTemplate_524292::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_b0e5();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                })
            };
        }
    }
}

impl TraversalContext_621a {
    #[inline]
    pub unsafe fn FailWithBudgetExceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(FormatSpecTemplate_524292);
                let mut t_4 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = FormatSpecTemplate_524292::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_d476();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                })
            };
        }
    }
}

impl TraversalContext_a930 {
    #[inline]
    pub unsafe fn FailWithBudgetExceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(FormatSpecTemplate_524292);
                let mut t_4 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = FormatSpecTemplate_524292::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_3766();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                })
            };
        }
    }
}

impl TraversalContext_964e {
    #[inline]
    pub unsafe fn FailWithBudgetExceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(FormatSpecTemplate_524292);
                let mut t_4 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = FormatSpecTemplate_524292::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_50cb();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                })
            };
        }
    }
}

impl TraversalContext_9154 {
    #[inline]
    pub unsafe fn FailWithBudgetExceeded(this: *mut Self) {
        if Status::ok(&raw const (*(*this).state_).status) {
            {
                let mut t_3 = rt::room!(FormatSpecTemplate_524292);
                let mut t_4 = rt::room!(string_view);
                rt::temp!(t_2, string);
                rt::temp!(t_1, Status);
                Status::absl_op_assign_Status_ref_664f4(&raw mut (*(*this).state_).status, {
                    ResourceExhaustedError_string_void(
                        t_1.p(),
                        {
                            StrFormat_string_view(
                                t_2.p(),
                                {
                                    t_3 = FormatSpecTemplate_524292::new(c"Traversal budget exceeded at %s".as_ptr());
                                    &raw const t_3
                                },
                                {
                                    t_4 = GetTypeName_9311();
                                    &raw const t_4
                                },
                            );
                            t_2.live()
                        },
                        SourceLocation::current(
                            rt::zeroed!(SourceLocation_PrivateTag),
                            66,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                        ),
                    );
                    t_1.live()
                })
            };
        }
    }
}

impl TraversalContext_Domain_Value {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_Domain_vector_u8 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_Domain_vector_u16 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_Domain_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_Domain_Flags {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_Domain_Float32 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_Domain_Simd128 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_Domain_FuzzBinopOp {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_Domain_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_Domain_Module {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_IndirectDomain_Value {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_OwningDomain_Value {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_0e7f {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_bdef {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_5e9d {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_8052 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_86ee {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl domain_implementor_TraversalContext_306f_f306f {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_50f0 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_9f93 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_096f {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_9623 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_0ed9 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_53b0 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_562c {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_5c09 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_c595 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_7116 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_6e26 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_6cbe {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_9cf6 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_f452 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_7cef {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_355a {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_adc8 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_2812 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_0269 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_0c96 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_6e6a {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_93f8 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_12ea {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_57ce {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_906d {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_8a38 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_59d3 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_a439 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_8f9e {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_401a {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_c924 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_a842 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_FilterImpl_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_FilterImpl_Flags {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl domain_implementor_TraversalContext_306f_1306f {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_db76 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_4931 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_20ec {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_04e5 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_9371 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_0882 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_6eae {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_194b {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_1e8a {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_4863 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_c2ad {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_92ca {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_02b1 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_fc75 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_ae3c {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_74b9 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_621a {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_a930 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_964e {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_9154 {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_UntypedDomainConcept {
    #[inline]
    pub unsafe fn state(this: *const Self) -> *mut TraversalState { (*this).state_ }
}

impl TraversalContext_0e7f {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_bdef {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_5e9d {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_8052 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_86ee {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl domain_implementor_TraversalContext_306f_f306f {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_50f0 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_9f93 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_096f {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_9623 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_0ed9 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_53b0 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_562c {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_5c09 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_c595 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_7116 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_6e26 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_6cbe {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_9cf6 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_f452 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_7cef {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_355a {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_adc8 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_2812 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_0269 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_0c96 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_6e6a {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_93f8 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_12ea {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_57ce {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_906d {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_8a38 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_59d3 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_a439 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_8f9e {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_401a {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_c924 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_a842 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_ArbitraryImpl_bool {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_ArbitraryImpl_i8 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_ArbitraryImpl_f64 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_ArbitraryImpl_i32 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_ArbitraryImpl_u8 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_ArbitraryImpl_u32 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_ArbitraryImpl_u16 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_377a {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_ea2c {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_BitFlagCombinationOfImpl_Flag {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_ElementOfImpl_Value {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_ElementOfImpl_bool {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_ElementOfImpl_i8 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_ElementOfImpl_i32 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_ElementOfImpl_vector_u8 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_ElementOfImpl_vector_u16 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_ElementOfImpl_u32 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_ElementOfImpl_DefaultExportKind {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_ElementOfImpl_DriverActionKind {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_ElementOfImpl_EdgeKind {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_ElementOfImpl_OpKind {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_2876 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_ElementOfImpl_ThenSettleKind {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_ElementOfImpl_WrapperKind {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_ElementOfImpl_SharedFlag {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_e545 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_ElementOfImpl_GenericKind {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_ElementOfImpl_Nullability {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_ElementOfImpl_ValueType {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_ElementOfImpl_WasmOpcode {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_FilterImpl_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_FilterImpl_Flags {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_InRangeImpl_i8 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_InRangeImpl_u8 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_InRangeImpl_u32 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_InRegexpImpl {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_edd2 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_MapImpl_Lambda_ArbitraryImpl_f64 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_6e6d {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_cffd {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_bf92c {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_87583 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_33cf {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_fe8b {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_MapImpl_Lambda_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_6361 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_16f2 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_6ac7 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_f88f {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_0ba0 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_4fb1 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_291d {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_b6cf {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_MapImpl_fn_Domain_Value {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_70f7 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_41ac {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_896f {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_0c66 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_5509 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_f0f3 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_8017 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_39e7 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_bdaf {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_5c32 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_aba5 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_497f {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_b1e1 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl domain_implementor_TraversalContext_306f_1306f {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_db76 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_4931 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_20ec {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_04e5 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_9371 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_0882 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_6eae {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_194b {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_1e8a {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_4863 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_c2ad {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_92ca {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_02b1 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_fc75 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_ae3c {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_74b9 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_621a {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_a930 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_964e {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_9154 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_4645 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_32a3 {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_8bca {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_InGrammarImpl_PatternNode {
    #[inline]
    pub unsafe fn status(ret: *mut Status, this: *const Self) {
        *ret = Status::absl_new_Status_ref_6cf16(&raw const (*(*this).state_).status);
    }
}

impl TraversalContext_Domain_Value {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_Domain_vector_u8 {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_Domain_vector_u16 {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_Domain_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_Domain_Flags {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_Domain_Float32 {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_Domain_Simd128 {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_Domain_FuzzBinopOp {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_Domain_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_Domain_Module {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_bdef {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_5e9d {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_8052 {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_86ee {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_0c96 {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_6e6a {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_93f8 {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_12ea {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_57ce {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_906d {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_59d3 {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_ArbitraryImpl_bool {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_ArbitraryImpl_i8 {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_ArbitraryImpl_i32 {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_ArbitraryImpl_u8 {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_ArbitraryImpl_u16 {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_ea2c {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_ElementOfImpl_bool {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_ElementOfImpl_DefaultExportKind {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_ElementOfImpl_DriverActionKind {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_ElementOfImpl_EdgeKind {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_ElementOfImpl_OpKind {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_2876 {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_ElementOfImpl_ThenSettleKind {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_ElementOfImpl_WrapperKind {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_ElementOfImpl_ValueType {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_ElementOfImpl_WasmOpcode {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_FilterImpl_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_InRangeImpl_i8 {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_InRangeImpl_u8 {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_bf92c {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_87583 {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_33cf {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_fe8b {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_0ba0 {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_4fb1 {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_MapImpl_fn_Domain_Value {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_896f {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_5509 {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_aba5 {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl domain_implementor_TraversalContext_306f_1306f {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_db76 {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_20ec {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_04e5 {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_4863 {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_c2ad {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_92ca {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_02b1 {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_fc75 {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_74b9 {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_621a {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_a930 {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_964e {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_9154 {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_InGrammarImpl_PatternNode {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        (*this).entered_ = true;
        (*this).enter_ok_ = Status::ok(&raw const (*(*this).state_).status);
        loop {
            let absl_log_internal_check_op_result = Check_GTImpl(
                GetReferenceableValue((*(*this).state_).depth_budget),
                GetReferenceableValue(i32::MIN),
                c"state_.depth_budget > std::numeric_limits<int>::min()".as_ptr(),
            );
            if absl_log_internal_check_op_result.is_null() {
                break;
            }
            {
                rt::temp!(t_1, LogMessageFatal);
                ctor_i8_ptr_i32_i8_ptr(
                    t_1.p(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/traversal_context.h".as_ptr(),
                    79,
                    implicit_cast_const_i8_ptr(absl_log_internal_check_op_result),
                );
                rt::zeroed!(Voidify).op_land_LogMessage_ref(LogMessage::InternalStream(t_1.live() as *mut LogMessage));
            }
        }
        (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_sub(1);
    }
}

impl TraversalContext_Domain_Value {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_Domain_Value(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_Domain_vector_u8 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_Domain_vector_u8(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_Domain_vector_u16 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_Domain_vector_u16(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_Domain_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_Domain_vector_FuzzBinopOp(),
                        rt::zeroed!(allocator_i8),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_Domain_Flags {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_Domain_Flags(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_Domain_Float32 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_Domain_Float32(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_Domain_Simd128 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_Domain_Simd128(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_Domain_FuzzBinopOp {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_Domain_FuzzBinopOp(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_Domain_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_Domain_FuzzExtMulPairwiseTree(),
                        rt::zeroed!(allocator_i8),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_Domain_Module {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_Domain_Module(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_IndirectDomain_Value {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_IndirectDomain_Value(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_OwningDomain_Value {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_OwningDomain_Value(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_0e7f {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_b217(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_bdef {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_9a74(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_5e9d {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_f9cb(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_8052 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_2a2e(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_86ee {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_7c70(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl domain_implementor_TraversalContext_306f_f306f {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_dee8(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_50f0 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_f8e1(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_9f93 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_3828(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_096f {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_947d(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_9623 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_a8c4(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_0ed9 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_d6c6(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_53b0 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_a144(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_562c {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_b710(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_5c09 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_6f6c(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_c595 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_3b7b(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_7116 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_8f71(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_6e26 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_599d(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_6cbe {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_f9e3(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_9cf6 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_ddab(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_f452 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_40f7(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_7cef {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_9b97(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_355a {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_3711(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_adc8 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_a618(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_2812 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_bc18(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_0269 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_6606(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_0c96 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_b1a4(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_6e6a {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_554c(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_93f8 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_0b2a(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_12ea {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_e534(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_57ce {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_2f93(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_906d {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_22df(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_8a38 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_5c0a(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_59d3 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_9b9d(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_a439 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_e2c7(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_8f9e {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_4889(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_401a {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_6411(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_c924 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_74f9(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_a842 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_fc50(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ArbitraryImpl_bool {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_ArbitraryImpl_bool(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ArbitraryImpl_i8 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_ArbitraryImpl_i8(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ArbitraryImpl_f64 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_ArbitraryImpl_f64(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ArbitraryImpl_i32 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_ArbitraryImpl_i32(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ArbitraryImpl_u8 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_ArbitraryImpl_u8(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ArbitraryImpl_u32 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_ArbitraryImpl_u32(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ArbitraryImpl_u16 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_ArbitraryImpl_u16(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_377a {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_c9f3(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ea2c {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_4ee3(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_BitFlagCombinationOfImpl_Flag {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_BitFlagCombinationOfImpl_Flag(),
                        rt::zeroed!(allocator_i8),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ElementOfImpl_Value {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_ElementOfImpl_Value(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ElementOfImpl_bool {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_ElementOfImpl_bool(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ElementOfImpl_i8 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_ElementOfImpl_i8(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ElementOfImpl_i32 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_ElementOfImpl_i32(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ElementOfImpl_vector_u8 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_vector_u8(),
                        rt::zeroed!(allocator_i8),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ElementOfImpl_vector_u16 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_vector_u16(),
                        rt::zeroed!(allocator_i8),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ElementOfImpl_u32 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_ElementOfImpl_u32(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ElementOfImpl_DefaultExportKind {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_DefaultExportKind(),
                        rt::zeroed!(allocator_i8),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ElementOfImpl_DriverActionKind {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_DriverActionKind(),
                        rt::zeroed!(allocator_i8),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ElementOfImpl_EdgeKind {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_EdgeKind(),
                        rt::zeroed!(allocator_i8),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ElementOfImpl_OpKind {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_ElementOfImpl_OpKind(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_2876 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_bf56(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ElementOfImpl_ThenSettleKind {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_ThenSettleKind(),
                        rt::zeroed!(allocator_i8),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ElementOfImpl_WrapperKind {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_WrapperKind(),
                        rt::zeroed!(allocator_i8),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ElementOfImpl_SharedFlag {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_SharedFlag(),
                        rt::zeroed!(allocator_i8),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_e545 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_a996(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ElementOfImpl_GenericKind {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_GenericKind(),
                        rt::zeroed!(allocator_i8),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ElementOfImpl_Nullability {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_Nullability(),
                        rt::zeroed!(allocator_i8),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ElementOfImpl_ValueType {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_ValueType(),
                        rt::zeroed!(allocator_i8),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ElementOfImpl_WasmOpcode {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_ElementOfImpl_WasmOpcode(),
                        rt::zeroed!(allocator_i8),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_FilterImpl_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_FilterImpl_vector_FuzzBinopOp(),
                        rt::zeroed!(allocator_i8),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_FilterImpl_Flags {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_FilterImpl_Flags(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_InRangeImpl_i8 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_InRangeImpl_i8(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_InRangeImpl_i32(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_InRangeImpl_u8 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_InRangeImpl_u8(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_InRangeImpl_u32 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_InRangeImpl_u32(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_InRegexpImpl {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_InRegexpImpl(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_edd2 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_d407(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_MapImpl_Lambda_ArbitraryImpl_f64 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_MapImpl_Lambda_ArbitraryImpl_f64(),
                        rt::zeroed!(allocator_i8),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_6e6d {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_baf9(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_cffd {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_6abe(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_bf92c {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(
                        t_1.p(),
                        type_support_internal_GetTypeName_MapImpl_Lambda_InRangeImpl_i8_111_e63a1(),
                        rt::zeroed!(allocator_i8),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_87583 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(
                        t_1.p(),
                        type_support_internal_GetTypeName_MapImpl_Lambda_InRangeImpl_i8_111_28da4(),
                        rt::zeroed!(allocator_i8),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_33cf {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_b65c(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_fe8b {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_4028(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_MapImpl_Lambda_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_MapImpl_Lambda_InRangeImpl_i32(),
                        rt::zeroed!(allocator_i8),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_6361 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_9d98(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_16f2 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_6b0e(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_6ac7 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_5e56(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_f88f {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_f5dc(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_0ba0 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_e239(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_4fb1 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_c29a(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_291d {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_1f41(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_b6cf {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_978e(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_MapImpl_fn_Domain_Value {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_MapImpl_fn_Domain_Value(),
                        rt::zeroed!(allocator_i8),
                    );
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_70f7 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_8517(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_41ac {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_1b0d(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_896f {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_22b2(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_0c66 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_aca0(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_5509 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_f495(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_f0f3 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_9aad(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_8017 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_13e2(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_39e7 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_840c(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_bdaf {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_bd72(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_5c32 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_572e(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_aba5 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_c117(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_497f {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_00ee(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_b1e1 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_4c19(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl domain_implementor_TraversalContext_306f_1306f {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_ce2d(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_db76 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_cf9c(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_4931 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_dc59(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_20ec {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_0a8a(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_04e5 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_a4a2(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_9371 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_13ad(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_0882 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_e473(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_6eae {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_414c(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_194b {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_673f(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_1e8a {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_e681(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_4863 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_74c9(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_c2ad {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_ed42(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_92ca {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_8081(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_02b1 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_4d7a(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_fc75 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_2b1b(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_ae3c {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_ad32(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_74b9 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_b0e5(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_621a {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_d476(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_a930 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_3766(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_964e {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_50cb(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_9154 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_9311(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_UntypedDomainConcept {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_UntypedDomainConcept(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_4645 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_0ff6(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_32a3 {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_7d29(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_8bca {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(t_1.p(), GetTypeName_590a(), rt::zeroed!(allocator_i8));
                    t_1.live()
                });
            }
        }
    }
}

impl TraversalContext_InGrammarImpl_PatternNode {
    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        if (*this).entered_ {
            (*(*this).state_).depth_budget = (*(*this).state_).depth_budget.wrapping_add(1);
        }
        if (*this).enter_ok_ && !Status::ok(&raw const (*(*this).state_).status) {
            {
                rt::temp!(t_1, string);
                vector_string::__Cr_push_back_string_ref_206d1(&raw mut (*(*this).state_).error_trace, {
                    string::ctor_string_view_0(
                        t_1.p(),
                        GetTypeName_InGrammarImpl_PatternNode(),
                        rt::zeroed!(allocator_i8),
                    );
                    t_1.live()
                });
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_Domain_Value {
    pub base: TraversalContext_Domain_Value,
}

impl rt::Destroy for InitTraversalContext_Domain_Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_Domain_Value) { InitTraversalContext_Domain_Value::dtor(this) }
}

impl InitTraversalContext_Domain_Value {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_Domain_Value_PassthroughTag) -> Self {
        Self { base: TraversalContext_Domain_Value::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_Domain_Value::dtor(this as *mut TraversalContext_Domain_Value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_Domain_vector_u8 {
    pub base: TraversalContext_Domain_vector_u8,
}

impl rt::Destroy for InitTraversalContext_Domain_vector_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_Domain_vector_u8) {
        InitTraversalContext_Domain_vector_u8::dtor(this)
    }
}

impl InitTraversalContext_Domain_vector_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_Domain_vector_u8::dtor(this as *mut TraversalContext_Domain_vector_u8);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_Domain_vector_u16 {
    pub base: TraversalContext_Domain_vector_u16,
}

impl rt::Destroy for InitTraversalContext_Domain_vector_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_Domain_vector_u16) {
        InitTraversalContext_Domain_vector_u16::dtor(this)
    }
}

impl InitTraversalContext_Domain_vector_u16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_Domain_vector_u16::dtor(this as *mut TraversalContext_Domain_vector_u16);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_Domain_vector_FuzzBinopOp {
    pub base: TraversalContext_Domain_vector_FuzzBinopOp,
}

impl rt::Destroy for InitTraversalContext_Domain_vector_FuzzBinopOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_Domain_vector_FuzzBinopOp) {
        InitTraversalContext_Domain_vector_FuzzBinopOp::dtor(this)
    }
}

impl InitTraversalContext_Domain_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_Domain_vector_FuzzBinopOp::dtor(this as *mut TraversalContext_Domain_vector_FuzzBinopOp);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_Domain_Flags {
    pub base: TraversalContext_Domain_Flags,
}

impl rt::Destroy for InitTraversalContext_Domain_Flags {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_Domain_Flags) { InitTraversalContext_Domain_Flags::dtor(this) }
}

impl InitTraversalContext_Domain_Flags {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_Domain_Flags::dtor(this as *mut TraversalContext_Domain_Flags);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_Domain_Float32 {
    pub base: TraversalContext_Domain_Float32,
}

impl rt::Destroy for InitTraversalContext_Domain_Float32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_Domain_Float32) {
        InitTraversalContext_Domain_Float32::dtor(this)
    }
}

impl InitTraversalContext_Domain_Float32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_Domain_Float32::dtor(this as *mut TraversalContext_Domain_Float32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_Domain_Simd128 {
    pub base: TraversalContext_Domain_Simd128,
}

impl rt::Destroy for InitTraversalContext_Domain_Simd128 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_Domain_Simd128) {
        InitTraversalContext_Domain_Simd128::dtor(this)
    }
}

impl InitTraversalContext_Domain_Simd128 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_Domain_Simd128::dtor(this as *mut TraversalContext_Domain_Simd128);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_Domain_FuzzBinopOp {
    pub base: TraversalContext_Domain_FuzzBinopOp,
}

impl rt::Destroy for InitTraversalContext_Domain_FuzzBinopOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_Domain_FuzzBinopOp) {
        InitTraversalContext_Domain_FuzzBinopOp::dtor(this)
    }
}

impl InitTraversalContext_Domain_FuzzBinopOp {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_Domain_FuzzBinopOp::dtor(this as *mut TraversalContext_Domain_FuzzBinopOp);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_Domain_FuzzExtMulPairwiseTree {
    pub base: TraversalContext_Domain_FuzzExtMulPairwiseTree,
}

impl rt::Destroy for InitTraversalContext_Domain_FuzzExtMulPairwiseTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_Domain_FuzzExtMulPairwiseTree) {
        InitTraversalContext_Domain_FuzzExtMulPairwiseTree::dtor(this)
    }
}

impl InitTraversalContext_Domain_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_Domain_FuzzExtMulPairwiseTree::dtor(
            this as *mut TraversalContext_Domain_FuzzExtMulPairwiseTree,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_Domain_Module {
    pub base: TraversalContext_Domain_Module,
}

impl rt::Destroy for InitTraversalContext_Domain_Module {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_Domain_Module) { InitTraversalContext_Domain_Module::dtor(this) }
}

impl InitTraversalContext_Domain_Module {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_Domain_Module::dtor(this as *mut TraversalContext_Domain_Module);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_IndirectDomain_Value {
    pub base: TraversalContext_IndirectDomain_Value,
}

impl rt::Destroy for InitTraversalContext_IndirectDomain_Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_IndirectDomain_Value) {
        InitTraversalContext_IndirectDomain_Value::dtor(this)
    }
}

impl InitTraversalContext_IndirectDomain_Value {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_IndirectDomain_Value_PassthroughTag) -> Self {
        Self { base: TraversalContext_IndirectDomain_Value::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_IndirectDomain_Value::dtor(this as *mut TraversalContext_IndirectDomain_Value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_OwningDomain_Value {
    pub base: TraversalContext_OwningDomain_Value,
}

impl rt::Destroy for InitTraversalContext_OwningDomain_Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_OwningDomain_Value) {
        InitTraversalContext_OwningDomain_Value::dtor(this)
    }
}

impl InitTraversalContext_OwningDomain_Value {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_OwningDomain_Value_PassthroughTag) -> Self {
        Self { base: TraversalContext_OwningDomain_Value::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_OwningDomain_Value::dtor(this as *mut TraversalContext_OwningDomain_Value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_858b {
    pub base: TraversalContext_0e7f,
}

impl rt::Destroy for InitTraversalContext_858b {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_858b) { InitTraversalContext_858b::dtor(this) }
}

impl InitTraversalContext_858b {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_0e7f_PassthroughTag) -> Self {
        Self { base: TraversalContext_0e7f::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_0e7f::dtor(this as *mut TraversalContext_0e7f); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_bddd {
    pub base: TraversalContext_bdef,
}

impl rt::Destroy for InitTraversalContext_bddd {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_bddd) { InitTraversalContext_bddd::dtor(this) }
}

impl InitTraversalContext_bddd {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_bdef_PassthroughTag) -> Self {
        Self { base: TraversalContext_bdef::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_bdef::dtor(this as *mut TraversalContext_bdef); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_18c0 {
    pub base: TraversalContext_5e9d,
}

impl rt::Destroy for InitTraversalContext_18c0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_18c0) { InitTraversalContext_18c0::dtor(this) }
}

impl InitTraversalContext_18c0 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_5e9d_PassthroughTag) -> Self {
        Self { base: TraversalContext_5e9d::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_5e9d::dtor(this as *mut TraversalContext_5e9d); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_a900 {
    pub base: TraversalContext_8052,
}

impl rt::Destroy for InitTraversalContext_a900 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_a900) { InitTraversalContext_a900::dtor(this) }
}

impl InitTraversalContext_a900 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_8052_PassthroughTag) -> Self {
        Self { base: TraversalContext_8052::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_8052::dtor(this as *mut TraversalContext_8052); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_a902 {
    pub base: TraversalContext_86ee,
}

impl rt::Destroy for InitTraversalContext_a902 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_a902) { InitTraversalContext_a902::dtor(this) }
}

impl InitTraversalContext_a902 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_86ee_PassthroughTag) -> Self {
        Self { base: TraversalContext_86ee::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_86ee::dtor(this as *mut TraversalContext_86ee); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_e03d {
    pub base: domain_implementor_TraversalContext_306f_f306f,
}

impl rt::Destroy for InitTraversalContext_e03d {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_e03d) { InitTraversalContext_e03d::dtor(this) }
}

impl InitTraversalContext_e03d {
    #[inline]
    pub unsafe fn new(
        p1: *mut TraversalState,
        p2: domain_implementor_TraversalContext_306f_PassthroughTag_bb710,
    ) -> Self {
        Self { base: domain_implementor_TraversalContext_306f_f306f::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        domain_implementor_TraversalContext_306f_f306f::dtor(
            this as *mut domain_implementor_TraversalContext_306f_f306f,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_a4e7 {
    pub base: TraversalContext_50f0,
}

impl rt::Destroy for InitTraversalContext_a4e7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_a4e7) { InitTraversalContext_a4e7::dtor(this) }
}

impl InitTraversalContext_a4e7 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_50f0_PassthroughTag) -> Self {
        Self { base: TraversalContext_50f0::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_50f0::dtor(this as *mut TraversalContext_50f0); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_4a15 {
    pub base: TraversalContext_9f93,
}

impl rt::Destroy for InitTraversalContext_4a15 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_4a15) { InitTraversalContext_4a15::dtor(this) }
}

impl InitTraversalContext_4a15 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_9f93_PassthroughTag) -> Self {
        Self { base: TraversalContext_9f93::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_9f93::dtor(this as *mut TraversalContext_9f93); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_f934 {
    pub base: TraversalContext_096f,
}

impl rt::Destroy for InitTraversalContext_f934 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_f934) { InitTraversalContext_f934::dtor(this) }
}

impl InitTraversalContext_f934 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_096f_PassthroughTag) -> Self {
        Self { base: TraversalContext_096f::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_096f::dtor(this as *mut TraversalContext_096f); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_1cef {
    pub base: TraversalContext_9623,
}

impl rt::Destroy for InitTraversalContext_1cef {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_1cef) { InitTraversalContext_1cef::dtor(this) }
}

impl InitTraversalContext_1cef {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_9623_PassthroughTag) -> Self {
        Self { base: TraversalContext_9623::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_9623::dtor(this as *mut TraversalContext_9623); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_6ca7 {
    pub base: TraversalContext_0ed9,
}

impl rt::Destroy for InitTraversalContext_6ca7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_6ca7) { InitTraversalContext_6ca7::dtor(this) }
}

impl InitTraversalContext_6ca7 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_0ed9_PassthroughTag) -> Self {
        Self { base: TraversalContext_0ed9::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_0ed9::dtor(this as *mut TraversalContext_0ed9); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_91b5 {
    pub base: TraversalContext_53b0,
}

impl rt::Destroy for InitTraversalContext_91b5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_91b5) { InitTraversalContext_91b5::dtor(this) }
}

impl InitTraversalContext_91b5 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_53b0_PassthroughTag) -> Self {
        Self { base: TraversalContext_53b0::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_53b0::dtor(this as *mut TraversalContext_53b0); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_9b45 {
    pub base: TraversalContext_562c,
}

impl rt::Destroy for InitTraversalContext_9b45 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_9b45) { InitTraversalContext_9b45::dtor(this) }
}

impl InitTraversalContext_9b45 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_562c_PassthroughTag) -> Self {
        Self { base: TraversalContext_562c::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_562c::dtor(this as *mut TraversalContext_562c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_caab {
    pub base: TraversalContext_5c09,
}

impl rt::Destroy for InitTraversalContext_caab {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_caab) { InitTraversalContext_caab::dtor(this) }
}

impl InitTraversalContext_caab {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_5c09_PassthroughTag) -> Self {
        Self { base: TraversalContext_5c09::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_5c09::dtor(this as *mut TraversalContext_5c09); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_8e16 {
    pub base: TraversalContext_c595,
}

impl rt::Destroy for InitTraversalContext_8e16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_8e16) { InitTraversalContext_8e16::dtor(this) }
}

impl InitTraversalContext_8e16 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_c595_PassthroughTag) -> Self {
        Self { base: TraversalContext_c595::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_c595::dtor(this as *mut TraversalContext_c595); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_9668 {
    pub base: TraversalContext_7116,
}

impl rt::Destroy for InitTraversalContext_9668 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_9668) { InitTraversalContext_9668::dtor(this) }
}

impl InitTraversalContext_9668 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_7116_PassthroughTag) -> Self {
        Self { base: TraversalContext_7116::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_7116::dtor(this as *mut TraversalContext_7116); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_458e {
    pub base: TraversalContext_6e26,
}

impl rt::Destroy for InitTraversalContext_458e {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_458e) { InitTraversalContext_458e::dtor(this) }
}

impl InitTraversalContext_458e {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_6e26_PassthroughTag) -> Self {
        Self { base: TraversalContext_6e26::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_6e26::dtor(this as *mut TraversalContext_6e26); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_8d2c {
    pub base: TraversalContext_6cbe,
}

impl rt::Destroy for InitTraversalContext_8d2c {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_8d2c) { InitTraversalContext_8d2c::dtor(this) }
}

impl InitTraversalContext_8d2c {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_6cbe_PassthroughTag) -> Self {
        Self { base: TraversalContext_6cbe::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_6cbe::dtor(this as *mut TraversalContext_6cbe); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_16c0 {
    pub base: TraversalContext_9cf6,
}

impl rt::Destroy for InitTraversalContext_16c0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_16c0) { InitTraversalContext_16c0::dtor(this) }
}

impl InitTraversalContext_16c0 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_9cf6_PassthroughTag) -> Self {
        Self { base: TraversalContext_9cf6::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_9cf6::dtor(this as *mut TraversalContext_9cf6); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_0963 {
    pub base: TraversalContext_f452,
}

impl rt::Destroy for InitTraversalContext_0963 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_0963) { InitTraversalContext_0963::dtor(this) }
}

impl InitTraversalContext_0963 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_f452_PassthroughTag) -> Self {
        Self { base: TraversalContext_f452::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_f452::dtor(this as *mut TraversalContext_f452); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_3647 {
    pub base: TraversalContext_7cef,
}

impl rt::Destroy for InitTraversalContext_3647 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_3647) { InitTraversalContext_3647::dtor(this) }
}

impl InitTraversalContext_3647 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_7cef_PassthroughTag) -> Self {
        Self { base: TraversalContext_7cef::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_7cef::dtor(this as *mut TraversalContext_7cef); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_6b12 {
    pub base: TraversalContext_355a,
}

impl rt::Destroy for InitTraversalContext_6b12 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_6b12) { InitTraversalContext_6b12::dtor(this) }
}

impl InitTraversalContext_6b12 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_355a_PassthroughTag) -> Self {
        Self { base: TraversalContext_355a::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_355a::dtor(this as *mut TraversalContext_355a); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_8807 {
    pub base: TraversalContext_adc8,
}

impl rt::Destroy for InitTraversalContext_8807 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_8807) { InitTraversalContext_8807::dtor(this) }
}

impl InitTraversalContext_8807 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_adc8_PassthroughTag) -> Self {
        Self { base: TraversalContext_adc8::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_adc8::dtor(this as *mut TraversalContext_adc8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_0657 {
    pub base: TraversalContext_2812,
}

impl rt::Destroy for InitTraversalContext_0657 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_0657) { InitTraversalContext_0657::dtor(this) }
}

impl InitTraversalContext_0657 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_2812_PassthroughTag) -> Self {
        Self { base: TraversalContext_2812::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_2812::dtor(this as *mut TraversalContext_2812); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_16c3 {
    pub base: TraversalContext_0269,
}

impl rt::Destroy for InitTraversalContext_16c3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_16c3) { InitTraversalContext_16c3::dtor(this) }
}

impl InitTraversalContext_16c3 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_0269_PassthroughTag) -> Self {
        Self { base: TraversalContext_0269::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_0269::dtor(this as *mut TraversalContext_0269); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_9755 {
    pub base: TraversalContext_0c96,
}

impl rt::Destroy for InitTraversalContext_9755 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_9755) { InitTraversalContext_9755::dtor(this) }
}

impl InitTraversalContext_9755 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_0c96_PassthroughTag) -> Self {
        Self { base: TraversalContext_0c96::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_0c96::dtor(this as *mut TraversalContext_0c96); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_e67d {
    pub base: TraversalContext_6e6a,
}

impl rt::Destroy for InitTraversalContext_e67d {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_e67d) { InitTraversalContext_e67d::dtor(this) }
}

impl InitTraversalContext_e67d {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_6e6a_PassthroughTag) -> Self {
        Self { base: TraversalContext_6e6a::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_6e6a::dtor(this as *mut TraversalContext_6e6a); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_e1a9 {
    pub base: TraversalContext_93f8,
}

impl rt::Destroy for InitTraversalContext_e1a9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_e1a9) { InitTraversalContext_e1a9::dtor(this) }
}

impl InitTraversalContext_e1a9 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_93f8_PassthroughTag) -> Self {
        Self { base: TraversalContext_93f8::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_93f8::dtor(this as *mut TraversalContext_93f8); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_af53 {
    pub base: TraversalContext_12ea,
}

impl rt::Destroy for InitTraversalContext_af53 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_af53) { InitTraversalContext_af53::dtor(this) }
}

impl InitTraversalContext_af53 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_12ea_PassthroughTag) -> Self {
        Self { base: TraversalContext_12ea::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_12ea::dtor(this as *mut TraversalContext_12ea); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_4274 {
    pub base: TraversalContext_57ce,
}

impl rt::Destroy for InitTraversalContext_4274 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_4274) { InitTraversalContext_4274::dtor(this) }
}

impl InitTraversalContext_4274 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_57ce_PassthroughTag) -> Self {
        Self { base: TraversalContext_57ce::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_57ce::dtor(this as *mut TraversalContext_57ce); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ef43 {
    pub base: TraversalContext_906d,
}

impl rt::Destroy for InitTraversalContext_ef43 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ef43) { InitTraversalContext_ef43::dtor(this) }
}

impl InitTraversalContext_ef43 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_906d_PassthroughTag) -> Self {
        Self { base: TraversalContext_906d::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_906d::dtor(this as *mut TraversalContext_906d); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_591d {
    pub base: TraversalContext_8a38,
}

impl rt::Destroy for InitTraversalContext_591d {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_591d) { InitTraversalContext_591d::dtor(this) }
}

impl InitTraversalContext_591d {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_8a38_PassthroughTag) -> Self {
        Self { base: TraversalContext_8a38::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_8a38::dtor(this as *mut TraversalContext_8a38); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_234f {
    pub base: TraversalContext_59d3,
}

impl rt::Destroy for InitTraversalContext_234f {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_234f) { InitTraversalContext_234f::dtor(this) }
}

impl InitTraversalContext_234f {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_59d3_PassthroughTag) -> Self {
        Self { base: TraversalContext_59d3::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_59d3::dtor(this as *mut TraversalContext_59d3); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_64cc {
    pub base: TraversalContext_a439,
}

impl rt::Destroy for InitTraversalContext_64cc {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_64cc) { InitTraversalContext_64cc::dtor(this) }
}

impl InitTraversalContext_64cc {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_a439_PassthroughTag) -> Self {
        Self { base: TraversalContext_a439::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_a439::dtor(this as *mut TraversalContext_a439); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_110e {
    pub base: TraversalContext_8f9e,
}

impl rt::Destroy for InitTraversalContext_110e {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_110e) { InitTraversalContext_110e::dtor(this) }
}

impl InitTraversalContext_110e {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_8f9e_PassthroughTag) -> Self {
        Self { base: TraversalContext_8f9e::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_8f9e::dtor(this as *mut TraversalContext_8f9e); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_b257 {
    pub base: TraversalContext_401a,
}

impl rt::Destroy for InitTraversalContext_b257 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_b257) { InitTraversalContext_b257::dtor(this) }
}

impl InitTraversalContext_b257 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_401a_PassthroughTag) -> Self {
        Self { base: TraversalContext_401a::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_401a::dtor(this as *mut TraversalContext_401a); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_6823 {
    pub base: TraversalContext_c924,
}

impl rt::Destroy for InitTraversalContext_6823 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_6823) { InitTraversalContext_6823::dtor(this) }
}

impl InitTraversalContext_6823 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_c924_PassthroughTag) -> Self {
        Self { base: TraversalContext_c924::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_c924::dtor(this as *mut TraversalContext_c924); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_9fb0 {
    pub base: TraversalContext_a842,
}

impl rt::Destroy for InitTraversalContext_9fb0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_9fb0) { InitTraversalContext_9fb0::dtor(this) }
}

impl InitTraversalContext_9fb0 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_a842_PassthroughTag) -> Self {
        Self { base: TraversalContext_a842::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_a842::dtor(this as *mut TraversalContext_a842); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ArbitraryImpl_bool {
    pub base: TraversalContext_ArbitraryImpl_bool,
}

impl rt::Destroy for InitTraversalContext_ArbitraryImpl_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ArbitraryImpl_bool) {
        InitTraversalContext_ArbitraryImpl_bool::dtor(this)
    }
}

impl InitTraversalContext_ArbitraryImpl_bool {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_ArbitraryImpl_bool_PassthroughTag) -> Self {
        Self { base: TraversalContext_ArbitraryImpl_bool::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_ArbitraryImpl_bool::dtor(this as *mut TraversalContext_ArbitraryImpl_bool);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ArbitraryImpl_i8 {
    pub base: TraversalContext_ArbitraryImpl_i8,
}

impl rt::Destroy for InitTraversalContext_ArbitraryImpl_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ArbitraryImpl_i8) {
        InitTraversalContext_ArbitraryImpl_i8::dtor(this)
    }
}

impl InitTraversalContext_ArbitraryImpl_i8 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_ArbitraryImpl_i8_PassthroughTag) -> Self {
        Self { base: TraversalContext_ArbitraryImpl_i8::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_ArbitraryImpl_i8::dtor(this as *mut TraversalContext_ArbitraryImpl_i8);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ArbitraryImpl_f64 {
    pub base: TraversalContext_ArbitraryImpl_f64,
}

impl rt::Destroy for InitTraversalContext_ArbitraryImpl_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ArbitraryImpl_f64) {
        InitTraversalContext_ArbitraryImpl_f64::dtor(this)
    }
}

impl InitTraversalContext_ArbitraryImpl_f64 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_ArbitraryImpl_f64_PassthroughTag) -> Self {
        Self { base: TraversalContext_ArbitraryImpl_f64::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_ArbitraryImpl_f64::dtor(this as *mut TraversalContext_ArbitraryImpl_f64);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ArbitraryImpl_i32 {
    pub base: TraversalContext_ArbitraryImpl_i32,
}

impl rt::Destroy for InitTraversalContext_ArbitraryImpl_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ArbitraryImpl_i32) {
        InitTraversalContext_ArbitraryImpl_i32::dtor(this)
    }
}

impl InitTraversalContext_ArbitraryImpl_i32 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_ArbitraryImpl_i32_PassthroughTag) -> Self {
        Self { base: TraversalContext_ArbitraryImpl_i32::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_ArbitraryImpl_i32::dtor(this as *mut TraversalContext_ArbitraryImpl_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ArbitraryImpl_u8 {
    pub base: TraversalContext_ArbitraryImpl_u8,
}

impl rt::Destroy for InitTraversalContext_ArbitraryImpl_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ArbitraryImpl_u8) {
        InitTraversalContext_ArbitraryImpl_u8::dtor(this)
    }
}

impl InitTraversalContext_ArbitraryImpl_u8 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_ArbitraryImpl_u8_PassthroughTag) -> Self {
        Self { base: TraversalContext_ArbitraryImpl_u8::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_ArbitraryImpl_u8::dtor(this as *mut TraversalContext_ArbitraryImpl_u8);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ArbitraryImpl_u32 {
    pub base: TraversalContext_ArbitraryImpl_u32,
}

impl rt::Destroy for InitTraversalContext_ArbitraryImpl_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ArbitraryImpl_u32) {
        InitTraversalContext_ArbitraryImpl_u32::dtor(this)
    }
}

impl InitTraversalContext_ArbitraryImpl_u32 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_ArbitraryImpl_u32_PassthroughTag) -> Self {
        Self { base: TraversalContext_ArbitraryImpl_u32::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_ArbitraryImpl_u32::dtor(this as *mut TraversalContext_ArbitraryImpl_u32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ArbitraryImpl_u16 {
    pub base: TraversalContext_ArbitraryImpl_u16,
}

impl rt::Destroy for InitTraversalContext_ArbitraryImpl_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ArbitraryImpl_u16) {
        InitTraversalContext_ArbitraryImpl_u16::dtor(this)
    }
}

impl InitTraversalContext_ArbitraryImpl_u16 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_ArbitraryImpl_u16_PassthroughTag) -> Self {
        Self { base: TraversalContext_ArbitraryImpl_u16::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_ArbitraryImpl_u16::dtor(this as *mut TraversalContext_ArbitraryImpl_u16);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_c7b9 {
    pub base: TraversalContext_377a,
}

impl rt::Destroy for InitTraversalContext_c7b9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_c7b9) { InitTraversalContext_c7b9::dtor(this) }
}

impl InitTraversalContext_c7b9 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_377a_PassthroughTag) -> Self {
        Self { base: TraversalContext_377a::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_377a::dtor(this as *mut TraversalContext_377a); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ef1f {
    pub base: TraversalContext_ea2c,
}

impl rt::Destroy for InitTraversalContext_ef1f {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ef1f) { InitTraversalContext_ef1f::dtor(this) }
}

impl InitTraversalContext_ef1f {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_ea2c_PassthroughTag) -> Self {
        Self { base: TraversalContext_ea2c::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_ea2c::dtor(this as *mut TraversalContext_ea2c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_BitFlagCombinationOfImpl_Flag {
    pub base: TraversalContext_BitFlagCombinationOfImpl_Flag,
}

impl rt::Destroy for InitTraversalContext_BitFlagCombinationOfImpl_Flag {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_BitFlagCombinationOfImpl_Flag) {
        InitTraversalContext_BitFlagCombinationOfImpl_Flag::dtor(this)
    }
}

impl InitTraversalContext_BitFlagCombinationOfImpl_Flag {
    #[inline]
    pub unsafe fn new(
        p1: *mut TraversalState,
        p2: TraversalContext_BitFlagCombinationOfImpl_Flag_PassthroughTag,
    ) -> Self {
        Self { base: TraversalContext_BitFlagCombinationOfImpl_Flag::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_BitFlagCombinationOfImpl_Flag::dtor(
            this as *mut TraversalContext_BitFlagCombinationOfImpl_Flag,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ElementOfImpl_Value {
    pub base: TraversalContext_ElementOfImpl_Value,
}

impl rt::Destroy for InitTraversalContext_ElementOfImpl_Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ElementOfImpl_Value) {
        InitTraversalContext_ElementOfImpl_Value::dtor(this)
    }
}

impl InitTraversalContext_ElementOfImpl_Value {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_ElementOfImpl_Value_PassthroughTag) -> Self {
        Self { base: TraversalContext_ElementOfImpl_Value::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_ElementOfImpl_Value::dtor(this as *mut TraversalContext_ElementOfImpl_Value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ElementOfImpl_bool {
    pub base: TraversalContext_ElementOfImpl_bool,
}

impl rt::Destroy for InitTraversalContext_ElementOfImpl_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ElementOfImpl_bool) {
        InitTraversalContext_ElementOfImpl_bool::dtor(this)
    }
}

impl InitTraversalContext_ElementOfImpl_bool {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_ElementOfImpl_bool_PassthroughTag) -> Self {
        Self { base: TraversalContext_ElementOfImpl_bool::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_ElementOfImpl_bool::dtor(this as *mut TraversalContext_ElementOfImpl_bool);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ElementOfImpl_i8 {
    pub base: TraversalContext_ElementOfImpl_i8,
}

impl rt::Destroy for InitTraversalContext_ElementOfImpl_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ElementOfImpl_i8) {
        InitTraversalContext_ElementOfImpl_i8::dtor(this)
    }
}

impl InitTraversalContext_ElementOfImpl_i8 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_ElementOfImpl_i8_PassthroughTag) -> Self {
        Self { base: TraversalContext_ElementOfImpl_i8::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_ElementOfImpl_i8::dtor(this as *mut TraversalContext_ElementOfImpl_i8);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ElementOfImpl_i32 {
    pub base: TraversalContext_ElementOfImpl_i32,
}

impl rt::Destroy for InitTraversalContext_ElementOfImpl_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ElementOfImpl_i32) {
        InitTraversalContext_ElementOfImpl_i32::dtor(this)
    }
}

impl InitTraversalContext_ElementOfImpl_i32 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_ElementOfImpl_i32_PassthroughTag) -> Self {
        Self { base: TraversalContext_ElementOfImpl_i32::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_ElementOfImpl_i32::dtor(this as *mut TraversalContext_ElementOfImpl_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ElementOfImpl_vector_u8 {
    pub base: TraversalContext_ElementOfImpl_vector_u8,
}

impl rt::Destroy for InitTraversalContext_ElementOfImpl_vector_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ElementOfImpl_vector_u8) {
        InitTraversalContext_ElementOfImpl_vector_u8::dtor(this)
    }
}

impl InitTraversalContext_ElementOfImpl_vector_u8 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_ElementOfImpl_vector_u8_PassthroughTag) -> Self {
        Self { base: TraversalContext_ElementOfImpl_vector_u8::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_ElementOfImpl_vector_u8::dtor(this as *mut TraversalContext_ElementOfImpl_vector_u8);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ElementOfImpl_vector_u16 {
    pub base: TraversalContext_ElementOfImpl_vector_u16,
}

impl rt::Destroy for InitTraversalContext_ElementOfImpl_vector_u16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ElementOfImpl_vector_u16) {
        InitTraversalContext_ElementOfImpl_vector_u16::dtor(this)
    }
}

impl InitTraversalContext_ElementOfImpl_vector_u16 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_ElementOfImpl_vector_u16_PassthroughTag) -> Self {
        Self { base: TraversalContext_ElementOfImpl_vector_u16::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_ElementOfImpl_vector_u16::dtor(this as *mut TraversalContext_ElementOfImpl_vector_u16);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ElementOfImpl_u32 {
    pub base: TraversalContext_ElementOfImpl_u32,
}

impl rt::Destroy for InitTraversalContext_ElementOfImpl_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ElementOfImpl_u32) {
        InitTraversalContext_ElementOfImpl_u32::dtor(this)
    }
}

impl InitTraversalContext_ElementOfImpl_u32 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_ElementOfImpl_u32_PassthroughTag) -> Self {
        Self { base: TraversalContext_ElementOfImpl_u32::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_ElementOfImpl_u32::dtor(this as *mut TraversalContext_ElementOfImpl_u32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ElementOfImpl_DefaultExportKind {
    pub base: TraversalContext_ElementOfImpl_DefaultExportKind,
}

impl rt::Destroy for InitTraversalContext_ElementOfImpl_DefaultExportKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ElementOfImpl_DefaultExportKind) {
        InitTraversalContext_ElementOfImpl_DefaultExportKind::dtor(this)
    }
}

impl InitTraversalContext_ElementOfImpl_DefaultExportKind {
    #[inline]
    pub unsafe fn new(
        p1: *mut TraversalState,
        p2: TraversalContext_ElementOfImpl_DefaultExportKind_PassthroughTag,
    ) -> Self {
        Self { base: TraversalContext_ElementOfImpl_DefaultExportKind::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_ElementOfImpl_DefaultExportKind::dtor(
            this as *mut TraversalContext_ElementOfImpl_DefaultExportKind,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ElementOfImpl_DriverActionKind {
    pub base: TraversalContext_ElementOfImpl_DriverActionKind,
}

impl rt::Destroy for InitTraversalContext_ElementOfImpl_DriverActionKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ElementOfImpl_DriverActionKind) {
        InitTraversalContext_ElementOfImpl_DriverActionKind::dtor(this)
    }
}

impl InitTraversalContext_ElementOfImpl_DriverActionKind {
    #[inline]
    pub unsafe fn new(
        p1: *mut TraversalState,
        p2: TraversalContext_ElementOfImpl_DriverActionKind_PassthroughTag,
    ) -> Self {
        Self { base: TraversalContext_ElementOfImpl_DriverActionKind::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_ElementOfImpl_DriverActionKind::dtor(
            this as *mut TraversalContext_ElementOfImpl_DriverActionKind,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ElementOfImpl_EdgeKind {
    pub base: TraversalContext_ElementOfImpl_EdgeKind,
}

impl rt::Destroy for InitTraversalContext_ElementOfImpl_EdgeKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ElementOfImpl_EdgeKind) {
        InitTraversalContext_ElementOfImpl_EdgeKind::dtor(this)
    }
}

impl InitTraversalContext_ElementOfImpl_EdgeKind {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_ElementOfImpl_EdgeKind_PassthroughTag) -> Self {
        Self { base: TraversalContext_ElementOfImpl_EdgeKind::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_ElementOfImpl_EdgeKind::dtor(this as *mut TraversalContext_ElementOfImpl_EdgeKind);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ElementOfImpl_OpKind {
    pub base: TraversalContext_ElementOfImpl_OpKind,
}

impl rt::Destroy for InitTraversalContext_ElementOfImpl_OpKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ElementOfImpl_OpKind) {
        InitTraversalContext_ElementOfImpl_OpKind::dtor(this)
    }
}

impl InitTraversalContext_ElementOfImpl_OpKind {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_ElementOfImpl_OpKind_PassthroughTag) -> Self {
        Self { base: TraversalContext_ElementOfImpl_OpKind::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_ElementOfImpl_OpKind::dtor(this as *mut TraversalContext_ElementOfImpl_OpKind);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_5a64 {
    pub base: TraversalContext_2876,
}

impl rt::Destroy for InitTraversalContext_5a64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_5a64) { InitTraversalContext_5a64::dtor(this) }
}

impl InitTraversalContext_5a64 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_2876_PassthroughTag) -> Self {
        Self { base: TraversalContext_2876::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_2876::dtor(this as *mut TraversalContext_2876); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ElementOfImpl_ThenSettleKind {
    pub base: TraversalContext_ElementOfImpl_ThenSettleKind,
}

impl rt::Destroy for InitTraversalContext_ElementOfImpl_ThenSettleKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ElementOfImpl_ThenSettleKind) {
        InitTraversalContext_ElementOfImpl_ThenSettleKind::dtor(this)
    }
}

impl InitTraversalContext_ElementOfImpl_ThenSettleKind {
    #[inline]
    pub unsafe fn new(
        p1: *mut TraversalState,
        p2: TraversalContext_ElementOfImpl_ThenSettleKind_PassthroughTag,
    ) -> Self {
        Self { base: TraversalContext_ElementOfImpl_ThenSettleKind::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_ElementOfImpl_ThenSettleKind::dtor(this as *mut TraversalContext_ElementOfImpl_ThenSettleKind);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ElementOfImpl_WrapperKind {
    pub base: TraversalContext_ElementOfImpl_WrapperKind,
}

impl rt::Destroy for InitTraversalContext_ElementOfImpl_WrapperKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ElementOfImpl_WrapperKind) {
        InitTraversalContext_ElementOfImpl_WrapperKind::dtor(this)
    }
}

impl InitTraversalContext_ElementOfImpl_WrapperKind {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_ElementOfImpl_WrapperKind_PassthroughTag) -> Self {
        Self { base: TraversalContext_ElementOfImpl_WrapperKind::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_ElementOfImpl_WrapperKind::dtor(this as *mut TraversalContext_ElementOfImpl_WrapperKind);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ElementOfImpl_SharedFlag {
    pub base: TraversalContext_ElementOfImpl_SharedFlag,
}

impl rt::Destroy for InitTraversalContext_ElementOfImpl_SharedFlag {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ElementOfImpl_SharedFlag) {
        InitTraversalContext_ElementOfImpl_SharedFlag::dtor(this)
    }
}

impl InitTraversalContext_ElementOfImpl_SharedFlag {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_ElementOfImpl_SharedFlag_PassthroughTag) -> Self {
        Self { base: TraversalContext_ElementOfImpl_SharedFlag::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_ElementOfImpl_SharedFlag::dtor(this as *mut TraversalContext_ElementOfImpl_SharedFlag);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_45de {
    pub base: TraversalContext_e545,
}

impl rt::Destroy for InitTraversalContext_45de {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_45de) { InitTraversalContext_45de::dtor(this) }
}

impl InitTraversalContext_45de {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_e545_PassthroughTag) -> Self {
        Self { base: TraversalContext_e545::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_e545::dtor(this as *mut TraversalContext_e545); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ElementOfImpl_GenericKind {
    pub base: TraversalContext_ElementOfImpl_GenericKind,
}

impl rt::Destroy for InitTraversalContext_ElementOfImpl_GenericKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ElementOfImpl_GenericKind) {
        InitTraversalContext_ElementOfImpl_GenericKind::dtor(this)
    }
}

impl InitTraversalContext_ElementOfImpl_GenericKind {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_ElementOfImpl_GenericKind_PassthroughTag) -> Self {
        Self { base: TraversalContext_ElementOfImpl_GenericKind::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_ElementOfImpl_GenericKind::dtor(this as *mut TraversalContext_ElementOfImpl_GenericKind);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ElementOfImpl_Nullability {
    pub base: TraversalContext_ElementOfImpl_Nullability,
}

impl rt::Destroy for InitTraversalContext_ElementOfImpl_Nullability {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ElementOfImpl_Nullability) {
        InitTraversalContext_ElementOfImpl_Nullability::dtor(this)
    }
}

impl InitTraversalContext_ElementOfImpl_Nullability {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_ElementOfImpl_Nullability_PassthroughTag) -> Self {
        Self { base: TraversalContext_ElementOfImpl_Nullability::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_ElementOfImpl_Nullability::dtor(this as *mut TraversalContext_ElementOfImpl_Nullability);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ElementOfImpl_ValueType {
    pub base: TraversalContext_ElementOfImpl_ValueType,
}

impl rt::Destroy for InitTraversalContext_ElementOfImpl_ValueType {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ElementOfImpl_ValueType) {
        InitTraversalContext_ElementOfImpl_ValueType::dtor(this)
    }
}

impl InitTraversalContext_ElementOfImpl_ValueType {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_ElementOfImpl_ValueType_PassthroughTag) -> Self {
        Self { base: TraversalContext_ElementOfImpl_ValueType::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_ElementOfImpl_ValueType::dtor(this as *mut TraversalContext_ElementOfImpl_ValueType);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ElementOfImpl_WasmOpcode {
    pub base: TraversalContext_ElementOfImpl_WasmOpcode,
}

impl rt::Destroy for InitTraversalContext_ElementOfImpl_WasmOpcode {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ElementOfImpl_WasmOpcode) {
        InitTraversalContext_ElementOfImpl_WasmOpcode::dtor(this)
    }
}

impl InitTraversalContext_ElementOfImpl_WasmOpcode {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_ElementOfImpl_WasmOpcode_PassthroughTag) -> Self {
        Self { base: TraversalContext_ElementOfImpl_WasmOpcode::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_ElementOfImpl_WasmOpcode::dtor(this as *mut TraversalContext_ElementOfImpl_WasmOpcode);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_FilterImpl_vector_FuzzBinopOp {
    pub base: TraversalContext_FilterImpl_vector_FuzzBinopOp,
}

impl rt::Destroy for InitTraversalContext_FilterImpl_vector_FuzzBinopOp {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_FilterImpl_vector_FuzzBinopOp) {
        InitTraversalContext_FilterImpl_vector_FuzzBinopOp::dtor(this)
    }
}

impl InitTraversalContext_FilterImpl_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn new(
        p1: *mut TraversalState,
        p2: TraversalContext_FilterImpl_vector_FuzzBinopOp_PassthroughTag,
    ) -> Self {
        Self { base: TraversalContext_FilterImpl_vector_FuzzBinopOp::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_FilterImpl_vector_FuzzBinopOp::dtor(
            this as *mut TraversalContext_FilterImpl_vector_FuzzBinopOp,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_FilterImpl_Flags {
    pub base: TraversalContext_FilterImpl_Flags,
}

impl rt::Destroy for InitTraversalContext_FilterImpl_Flags {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_FilterImpl_Flags) {
        InitTraversalContext_FilterImpl_Flags::dtor(this)
    }
}

impl InitTraversalContext_FilterImpl_Flags {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_FilterImpl_Flags_PassthroughTag) -> Self {
        Self { base: TraversalContext_FilterImpl_Flags::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_FilterImpl_Flags::dtor(this as *mut TraversalContext_FilterImpl_Flags);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_InRangeImpl_i8 {
    pub base: TraversalContext_InRangeImpl_i8,
}

impl rt::Destroy for InitTraversalContext_InRangeImpl_i8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_InRangeImpl_i8) {
        InitTraversalContext_InRangeImpl_i8::dtor(this)
    }
}

impl InitTraversalContext_InRangeImpl_i8 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_InRangeImpl_i8_PassthroughTag) -> Self {
        Self { base: TraversalContext_InRangeImpl_i8::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_InRangeImpl_i8::dtor(this as *mut TraversalContext_InRangeImpl_i8);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_InRangeImpl_i32 {
    pub base: TraversalContext_InRangeImpl_i32,
}

impl rt::Destroy for InitTraversalContext_InRangeImpl_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_InRangeImpl_i32) {
        InitTraversalContext_InRangeImpl_i32::dtor(this)
    }
}

impl InitTraversalContext_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_InRangeImpl_i32_PassthroughTag) -> Self {
        Self { base: TraversalContext_InRangeImpl_i32::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_InRangeImpl_i32::dtor(this as *mut TraversalContext_InRangeImpl_i32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_InRangeImpl_u8 {
    pub base: TraversalContext_InRangeImpl_u8,
}

impl rt::Destroy for InitTraversalContext_InRangeImpl_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_InRangeImpl_u8) {
        InitTraversalContext_InRangeImpl_u8::dtor(this)
    }
}

impl InitTraversalContext_InRangeImpl_u8 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_InRangeImpl_u8_PassthroughTag) -> Self {
        Self { base: TraversalContext_InRangeImpl_u8::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_InRangeImpl_u8::dtor(this as *mut TraversalContext_InRangeImpl_u8);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_InRangeImpl_u32 {
    pub base: TraversalContext_InRangeImpl_u32,
}

impl rt::Destroy for InitTraversalContext_InRangeImpl_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_InRangeImpl_u32) {
        InitTraversalContext_InRangeImpl_u32::dtor(this)
    }
}

impl InitTraversalContext_InRangeImpl_u32 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_InRangeImpl_u32_PassthroughTag) -> Self {
        Self { base: TraversalContext_InRangeImpl_u32::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_InRangeImpl_u32::dtor(this as *mut TraversalContext_InRangeImpl_u32);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_InRegexpImpl {
    pub base: TraversalContext_InRegexpImpl,
}

impl rt::Destroy for InitTraversalContext_InRegexpImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_InRegexpImpl) { InitTraversalContext_InRegexpImpl::dtor(this) }
}

impl InitTraversalContext_InRegexpImpl {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_InRegexpImpl_PassthroughTag) -> Self {
        Self { base: TraversalContext_InRegexpImpl::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_InRegexpImpl::dtor(this as *mut TraversalContext_InRegexpImpl);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_8db8 {
    pub base: TraversalContext_edd2,
}

impl rt::Destroy for InitTraversalContext_8db8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_8db8) { InitTraversalContext_8db8::dtor(this) }
}

impl InitTraversalContext_8db8 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_edd2_PassthroughTag) -> Self {
        Self { base: TraversalContext_edd2::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_edd2::dtor(this as *mut TraversalContext_edd2); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_MapImpl_Lambda_ArbitraryImpl_f64 {
    pub base: TraversalContext_MapImpl_Lambda_ArbitraryImpl_f64,
}

impl rt::Destroy for InitTraversalContext_MapImpl_Lambda_ArbitraryImpl_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_MapImpl_Lambda_ArbitraryImpl_f64) {
        InitTraversalContext_MapImpl_Lambda_ArbitraryImpl_f64::dtor(this)
    }
}

impl InitTraversalContext_MapImpl_Lambda_ArbitraryImpl_f64 {
    #[inline]
    pub unsafe fn new(
        p1: *mut TraversalState,
        p2: TraversalContext_MapImpl_Lambda_ArbitraryImpl_f64_PassthroughTag,
    ) -> Self {
        Self { base: TraversalContext_MapImpl_Lambda_ArbitraryImpl_f64::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_MapImpl_Lambda_ArbitraryImpl_f64::dtor(
            this as *mut TraversalContext_MapImpl_Lambda_ArbitraryImpl_f64,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_7505 {
    pub base: TraversalContext_6e6d,
}

impl rt::Destroy for InitTraversalContext_7505 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_7505) { InitTraversalContext_7505::dtor(this) }
}

impl InitTraversalContext_7505 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_6e6d_PassthroughTag) -> Self {
        Self { base: TraversalContext_6e6d::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_6e6d::dtor(this as *mut TraversalContext_6e6d); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_598e {
    pub base: TraversalContext_cffd,
}

impl rt::Destroy for InitTraversalContext_598e {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_598e) { InitTraversalContext_598e::dtor(this) }
}

impl InitTraversalContext_598e {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_cffd_PassthroughTag) -> Self {
        Self { base: TraversalContext_cffd::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_cffd::dtor(this as *mut TraversalContext_cffd); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct domain_implementor_InitTraversalContext_MapImpl_Lambda_InRangeImpl_i8_fc033 {
    pub base: domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_bf92c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct domain_implementor_InitTraversalContext_MapImpl_Lambda_InRangeImpl_i8_a4729 {
    pub base: domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_87583,
}

impl rt::Destroy for domain_implementor_InitTraversalContext_MapImpl_Lambda_InRangeImpl_i8_fc033 {
    #[inline(always)]
    unsafe fn destroy(this: *mut domain_implementor_InitTraversalContext_MapImpl_Lambda_InRangeImpl_i8_fc033) {
        domain_implementor_InitTraversalContext_MapImpl_Lambda_InRangeImpl_i8_fc033::dtor(this)
    }
}

impl rt::Destroy for domain_implementor_InitTraversalContext_MapImpl_Lambda_InRangeImpl_i8_a4729 {
    #[inline(always)]
    unsafe fn destroy(this: *mut domain_implementor_InitTraversalContext_MapImpl_Lambda_InRangeImpl_i8_a4729) {
        domain_implementor_InitTraversalContext_MapImpl_Lambda_InRangeImpl_i8_a4729::dtor(this)
    }
}

impl domain_implementor_InitTraversalContext_MapImpl_Lambda_InRangeImpl_i8_a4729 {
    #[inline]
    pub unsafe fn new(
        p1: *mut TraversalState,
        p2: domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_PassthroughTag_af1fc,
    ) -> Self {
        Self { base: domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_87583::new(p1, p2) }
    }
}

impl domain_implementor_InitTraversalContext_MapImpl_Lambda_InRangeImpl_i8_fc033 {
    #[inline]
    pub unsafe fn new(
        p1: *mut TraversalState,
        p2: domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_PassthroughTag_88b71,
    ) -> Self {
        Self { base: domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_bf92c::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_bf92c::dtor(
            this as *mut domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_bf92c,
        );
    }
}

impl domain_implementor_InitTraversalContext_MapImpl_Lambda_InRangeImpl_i8_a4729 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_87583::dtor(
            this as *mut domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_87583,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_687d {
    pub base: TraversalContext_33cf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_0965 {
    pub base: TraversalContext_fe8b,
}

impl rt::Destroy for InitTraversalContext_687d {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_687d) { InitTraversalContext_687d::dtor(this) }
}

impl rt::Destroy for InitTraversalContext_0965 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_0965) { InitTraversalContext_0965::dtor(this) }
}

impl InitTraversalContext_687d {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_33cf_PassthroughTag) -> Self {
        Self { base: TraversalContext_33cf::new(p1, p2) }
    }
}

impl InitTraversalContext_0965 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_fe8b_PassthroughTag) -> Self {
        Self { base: TraversalContext_fe8b::new(p1, p2) }
    }
}

impl InitTraversalContext_687d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_33cf::dtor(this as *mut TraversalContext_33cf); }
}

impl InitTraversalContext_0965 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_fe8b::dtor(this as *mut TraversalContext_fe8b); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_MapImpl_Lambda_InRangeImpl_i32 {
    pub base: TraversalContext_MapImpl_Lambda_InRangeImpl_i32,
}

impl rt::Destroy for InitTraversalContext_MapImpl_Lambda_InRangeImpl_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_MapImpl_Lambda_InRangeImpl_i32) {
        InitTraversalContext_MapImpl_Lambda_InRangeImpl_i32::dtor(this)
    }
}

impl InitTraversalContext_MapImpl_Lambda_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn new(
        p1: *mut TraversalState,
        p2: TraversalContext_MapImpl_Lambda_InRangeImpl_i32_PassthroughTag,
    ) -> Self {
        Self { base: TraversalContext_MapImpl_Lambda_InRangeImpl_i32::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_MapImpl_Lambda_InRangeImpl_i32::dtor(
            this as *mut TraversalContext_MapImpl_Lambda_InRangeImpl_i32,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_acfe {
    pub base: TraversalContext_6361,
}

impl rt::Destroy for InitTraversalContext_acfe {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_acfe) { InitTraversalContext_acfe::dtor(this) }
}

impl InitTraversalContext_acfe {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_6361_PassthroughTag) -> Self {
        Self { base: TraversalContext_6361::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_6361::dtor(this as *mut TraversalContext_6361); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_1a58 {
    pub base: TraversalContext_16f2,
}

impl rt::Destroy for InitTraversalContext_1a58 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_1a58) { InitTraversalContext_1a58::dtor(this) }
}

impl InitTraversalContext_1a58 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_16f2_PassthroughTag) -> Self {
        Self { base: TraversalContext_16f2::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_16f2::dtor(this as *mut TraversalContext_16f2); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_05be {
    pub base: TraversalContext_6ac7,
}

impl rt::Destroy for InitTraversalContext_05be {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_05be) { InitTraversalContext_05be::dtor(this) }
}

impl InitTraversalContext_05be {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_6ac7_PassthroughTag) -> Self {
        Self { base: TraversalContext_6ac7::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_6ac7::dtor(this as *mut TraversalContext_6ac7); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_0ee0 {
    pub base: TraversalContext_f88f,
}

impl rt::Destroy for InitTraversalContext_0ee0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_0ee0) { InitTraversalContext_0ee0::dtor(this) }
}

impl InitTraversalContext_0ee0 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_f88f_PassthroughTag) -> Self {
        Self { base: TraversalContext_f88f::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_f88f::dtor(this as *mut TraversalContext_f88f); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_e1fe {
    pub base: TraversalContext_0ba0,
}

impl rt::Destroy for InitTraversalContext_e1fe {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_e1fe) { InitTraversalContext_e1fe::dtor(this) }
}

impl InitTraversalContext_e1fe {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_0ba0_PassthroughTag) -> Self {
        Self { base: TraversalContext_0ba0::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_0ba0::dtor(this as *mut TraversalContext_0ba0); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_2682 {
    pub base: TraversalContext_4fb1,
}

impl rt::Destroy for InitTraversalContext_2682 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_2682) { InitTraversalContext_2682::dtor(this) }
}

impl InitTraversalContext_2682 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_4fb1_PassthroughTag) -> Self {
        Self { base: TraversalContext_4fb1::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_4fb1::dtor(this as *mut TraversalContext_4fb1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_0f6b {
    pub base: TraversalContext_291d,
}

impl rt::Destroy for InitTraversalContext_0f6b {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_0f6b) { InitTraversalContext_0f6b::dtor(this) }
}

impl InitTraversalContext_0f6b {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_291d_PassthroughTag) -> Self {
        Self { base: TraversalContext_291d::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_291d::dtor(this as *mut TraversalContext_291d); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_117c {
    pub base: TraversalContext_b6cf,
}

impl rt::Destroy for InitTraversalContext_117c {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_117c) { InitTraversalContext_117c::dtor(this) }
}

impl InitTraversalContext_117c {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_b6cf_PassthroughTag) -> Self {
        Self { base: TraversalContext_b6cf::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_b6cf::dtor(this as *mut TraversalContext_b6cf); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_MapImpl_fn_Domain_Value {
    pub base: TraversalContext_MapImpl_fn_Domain_Value,
}

impl rt::Destroy for InitTraversalContext_MapImpl_fn_Domain_Value {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_MapImpl_fn_Domain_Value) {
        InitTraversalContext_MapImpl_fn_Domain_Value::dtor(this)
    }
}

impl InitTraversalContext_MapImpl_fn_Domain_Value {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_MapImpl_fn_Domain_Value_PassthroughTag) -> Self {
        Self { base: TraversalContext_MapImpl_fn_Domain_Value::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_MapImpl_fn_Domain_Value::dtor(this as *mut TraversalContext_MapImpl_fn_Domain_Value);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_347c {
    pub base: TraversalContext_70f7,
}

impl rt::Destroy for InitTraversalContext_347c {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_347c) { InitTraversalContext_347c::dtor(this) }
}

impl InitTraversalContext_347c {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_70f7_PassthroughTag) -> Self {
        Self { base: TraversalContext_70f7::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_70f7::dtor(this as *mut TraversalContext_70f7); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_0d76 {
    pub base: TraversalContext_41ac,
}

impl rt::Destroy for InitTraversalContext_0d76 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_0d76) { InitTraversalContext_0d76::dtor(this) }
}

impl InitTraversalContext_0d76 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_41ac_PassthroughTag) -> Self {
        Self { base: TraversalContext_41ac::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_41ac::dtor(this as *mut TraversalContext_41ac); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_13b0 {
    pub base: TraversalContext_896f,
}

impl rt::Destroy for InitTraversalContext_13b0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_13b0) { InitTraversalContext_13b0::dtor(this) }
}

impl InitTraversalContext_13b0 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_896f_PassthroughTag) -> Self {
        Self { base: TraversalContext_896f::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_896f::dtor(this as *mut TraversalContext_896f); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_629f {
    pub base: TraversalContext_0c66,
}

impl rt::Destroy for InitTraversalContext_629f {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_629f) { InitTraversalContext_629f::dtor(this) }
}

impl InitTraversalContext_629f {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_0c66_PassthroughTag) -> Self {
        Self { base: TraversalContext_0c66::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_0c66::dtor(this as *mut TraversalContext_0c66); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_751b {
    pub base: TraversalContext_5509,
}

impl rt::Destroy for InitTraversalContext_751b {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_751b) { InitTraversalContext_751b::dtor(this) }
}

impl InitTraversalContext_751b {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_5509_PassthroughTag) -> Self {
        Self { base: TraversalContext_5509::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_5509::dtor(this as *mut TraversalContext_5509); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_3aad {
    pub base: TraversalContext_f0f3,
}

impl rt::Destroy for InitTraversalContext_3aad {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_3aad) { InitTraversalContext_3aad::dtor(this) }
}

impl InitTraversalContext_3aad {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_f0f3_PassthroughTag) -> Self {
        Self { base: TraversalContext_f0f3::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_f0f3::dtor(this as *mut TraversalContext_f0f3); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_9ec9 {
    pub base: TraversalContext_8017,
}

impl rt::Destroy for InitTraversalContext_9ec9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_9ec9) { InitTraversalContext_9ec9::dtor(this) }
}

impl InitTraversalContext_9ec9 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_8017_PassthroughTag) -> Self {
        Self { base: TraversalContext_8017::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_8017::dtor(this as *mut TraversalContext_8017); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_381f {
    pub base: TraversalContext_39e7,
}

impl rt::Destroy for InitTraversalContext_381f {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_381f) { InitTraversalContext_381f::dtor(this) }
}

impl InitTraversalContext_381f {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_39e7_PassthroughTag) -> Self {
        Self { base: TraversalContext_39e7::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_39e7::dtor(this as *mut TraversalContext_39e7); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_6d41 {
    pub base: TraversalContext_bdaf,
}

impl rt::Destroy for InitTraversalContext_6d41 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_6d41) { InitTraversalContext_6d41::dtor(this) }
}

impl InitTraversalContext_6d41 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_bdaf_PassthroughTag) -> Self {
        Self { base: TraversalContext_bdaf::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_bdaf::dtor(this as *mut TraversalContext_bdaf); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_945d {
    pub base: TraversalContext_5c32,
}

impl rt::Destroy for InitTraversalContext_945d {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_945d) { InitTraversalContext_945d::dtor(this) }
}

impl InitTraversalContext_945d {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_5c32_PassthroughTag) -> Self {
        Self { base: TraversalContext_5c32::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_5c32::dtor(this as *mut TraversalContext_5c32); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_c69f {
    pub base: TraversalContext_aba5,
}

impl rt::Destroy for InitTraversalContext_c69f {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_c69f) { InitTraversalContext_c69f::dtor(this) }
}

impl InitTraversalContext_c69f {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_aba5_PassthroughTag) -> Self {
        Self { base: TraversalContext_aba5::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_aba5::dtor(this as *mut TraversalContext_aba5); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_b6b8 {
    pub base: TraversalContext_497f,
}

impl rt::Destroy for InitTraversalContext_b6b8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_b6b8) { InitTraversalContext_b6b8::dtor(this) }
}

impl InitTraversalContext_b6b8 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_497f_PassthroughTag) -> Self {
        Self { base: TraversalContext_497f::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_497f::dtor(this as *mut TraversalContext_497f); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_d23f {
    pub base: TraversalContext_b1e1,
}

impl rt::Destroy for InitTraversalContext_d23f {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_d23f) { InitTraversalContext_d23f::dtor(this) }
}

impl InitTraversalContext_d23f {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_b1e1_PassthroughTag) -> Self {
        Self { base: TraversalContext_b1e1::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_b1e1::dtor(this as *mut TraversalContext_b1e1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_4785 {
    pub base: domain_implementor_TraversalContext_306f_1306f,
}

impl rt::Destroy for InitTraversalContext_4785 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_4785) { InitTraversalContext_4785::dtor(this) }
}

impl InitTraversalContext_4785 {
    #[inline]
    pub unsafe fn new(
        p1: *mut TraversalState,
        p2: domain_implementor_TraversalContext_306f_PassthroughTag_e3d50,
    ) -> Self {
        Self { base: domain_implementor_TraversalContext_306f_1306f::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        domain_implementor_TraversalContext_306f_1306f::dtor(
            this as *mut domain_implementor_TraversalContext_306f_1306f,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_1a8f {
    pub base: TraversalContext_db76,
}

impl rt::Destroy for InitTraversalContext_1a8f {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_1a8f) { InitTraversalContext_1a8f::dtor(this) }
}

impl InitTraversalContext_1a8f {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_db76_PassthroughTag) -> Self {
        Self { base: TraversalContext_db76::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_db76::dtor(this as *mut TraversalContext_db76); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_3e62 {
    pub base: TraversalContext_4931,
}

impl rt::Destroy for InitTraversalContext_3e62 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_3e62) { InitTraversalContext_3e62::dtor(this) }
}

impl InitTraversalContext_3e62 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_4931_PassthroughTag) -> Self {
        Self { base: TraversalContext_4931::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_4931::dtor(this as *mut TraversalContext_4931); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_cb86 {
    pub base: TraversalContext_20ec,
}

impl rt::Destroy for InitTraversalContext_cb86 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_cb86) { InitTraversalContext_cb86::dtor(this) }
}

impl InitTraversalContext_cb86 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_20ec_PassthroughTag) -> Self {
        Self { base: TraversalContext_20ec::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_20ec::dtor(this as *mut TraversalContext_20ec); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_4243 {
    pub base: TraversalContext_04e5,
}

impl rt::Destroy for InitTraversalContext_4243 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_4243) { InitTraversalContext_4243::dtor(this) }
}

impl InitTraversalContext_4243 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_04e5_PassthroughTag) -> Self {
        Self { base: TraversalContext_04e5::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_04e5::dtor(this as *mut TraversalContext_04e5); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_2094 {
    pub base: TraversalContext_9371,
}

impl rt::Destroy for InitTraversalContext_2094 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_2094) { InitTraversalContext_2094::dtor(this) }
}

impl InitTraversalContext_2094 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_9371_PassthroughTag) -> Self {
        Self { base: TraversalContext_9371::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_9371::dtor(this as *mut TraversalContext_9371); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_788b {
    pub base: TraversalContext_0882,
}

impl rt::Destroy for InitTraversalContext_788b {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_788b) { InitTraversalContext_788b::dtor(this) }
}

impl InitTraversalContext_788b {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_0882_PassthroughTag) -> Self {
        Self { base: TraversalContext_0882::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_0882::dtor(this as *mut TraversalContext_0882); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_b5e0 {
    pub base: TraversalContext_6eae,
}

impl rt::Destroy for InitTraversalContext_b5e0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_b5e0) { InitTraversalContext_b5e0::dtor(this) }
}

impl InitTraversalContext_b5e0 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_6eae_PassthroughTag) -> Self {
        Self { base: TraversalContext_6eae::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_6eae::dtor(this as *mut TraversalContext_6eae); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_5df7 {
    pub base: TraversalContext_194b,
}

impl rt::Destroy for InitTraversalContext_5df7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_5df7) { InitTraversalContext_5df7::dtor(this) }
}

impl InitTraversalContext_5df7 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_194b_PassthroughTag) -> Self {
        Self { base: TraversalContext_194b::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_194b::dtor(this as *mut TraversalContext_194b); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_bb23 {
    pub base: TraversalContext_1e8a,
}

impl rt::Destroy for InitTraversalContext_bb23 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_bb23) { InitTraversalContext_bb23::dtor(this) }
}

impl InitTraversalContext_bb23 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_1e8a_PassthroughTag) -> Self {
        Self { base: TraversalContext_1e8a::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_1e8a::dtor(this as *mut TraversalContext_1e8a); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_67f1 {
    pub base: TraversalContext_4863,
}

impl rt::Destroy for InitTraversalContext_67f1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_67f1) { InitTraversalContext_67f1::dtor(this) }
}

impl InitTraversalContext_67f1 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_4863_PassthroughTag) -> Self {
        Self { base: TraversalContext_4863::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_4863::dtor(this as *mut TraversalContext_4863); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_d64b {
    pub base: TraversalContext_c2ad,
}

impl rt::Destroy for InitTraversalContext_d64b {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_d64b) { InitTraversalContext_d64b::dtor(this) }
}

impl InitTraversalContext_d64b {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_c2ad_PassthroughTag) -> Self {
        Self { base: TraversalContext_c2ad::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_c2ad::dtor(this as *mut TraversalContext_c2ad); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_3c3e {
    pub base: TraversalContext_92ca,
}

impl rt::Destroy for InitTraversalContext_3c3e {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_3c3e) { InitTraversalContext_3c3e::dtor(this) }
}

impl InitTraversalContext_3c3e {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_92ca_PassthroughTag) -> Self {
        Self { base: TraversalContext_92ca::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_92ca::dtor(this as *mut TraversalContext_92ca); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_dd4c {
    pub base: TraversalContext_02b1,
}

impl rt::Destroy for InitTraversalContext_dd4c {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_dd4c) { InitTraversalContext_dd4c::dtor(this) }
}

impl InitTraversalContext_dd4c {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_02b1_PassthroughTag) -> Self {
        Self { base: TraversalContext_02b1::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_02b1::dtor(this as *mut TraversalContext_02b1); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_d169 {
    pub base: TraversalContext_fc75,
}

impl rt::Destroy for InitTraversalContext_d169 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_d169) { InitTraversalContext_d169::dtor(this) }
}

impl InitTraversalContext_d169 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_fc75_PassthroughTag) -> Self {
        Self { base: TraversalContext_fc75::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_fc75::dtor(this as *mut TraversalContext_fc75); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_252e {
    pub base: TraversalContext_ae3c,
}

impl rt::Destroy for InitTraversalContext_252e {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_252e) { InitTraversalContext_252e::dtor(this) }
}

impl InitTraversalContext_252e {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_ae3c_PassthroughTag) -> Self {
        Self { base: TraversalContext_ae3c::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_ae3c::dtor(this as *mut TraversalContext_ae3c); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_842d {
    pub base: TraversalContext_74b9,
}

impl rt::Destroy for InitTraversalContext_842d {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_842d) { InitTraversalContext_842d::dtor(this) }
}

impl InitTraversalContext_842d {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_74b9_PassthroughTag) -> Self {
        Self { base: TraversalContext_74b9::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_74b9::dtor(this as *mut TraversalContext_74b9); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_e249 {
    pub base: TraversalContext_621a,
}

impl rt::Destroy for InitTraversalContext_e249 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_e249) { InitTraversalContext_e249::dtor(this) }
}

impl InitTraversalContext_e249 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_621a_PassthroughTag) -> Self {
        Self { base: TraversalContext_621a::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_621a::dtor(this as *mut TraversalContext_621a); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_ce8f {
    pub base: TraversalContext_a930,
}

impl rt::Destroy for InitTraversalContext_ce8f {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_ce8f) { InitTraversalContext_ce8f::dtor(this) }
}

impl InitTraversalContext_ce8f {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_a930_PassthroughTag) -> Self {
        Self { base: TraversalContext_a930::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_a930::dtor(this as *mut TraversalContext_a930); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_5681 {
    pub base: TraversalContext_964e,
}

impl rt::Destroy for InitTraversalContext_5681 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_5681) { InitTraversalContext_5681::dtor(this) }
}

impl InitTraversalContext_5681 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_964e_PassthroughTag) -> Self {
        Self { base: TraversalContext_964e::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_964e::dtor(this as *mut TraversalContext_964e); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_1318 {
    pub base: TraversalContext_9154,
}

impl rt::Destroy for InitTraversalContext_1318 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_1318) { InitTraversalContext_1318::dtor(this) }
}

impl InitTraversalContext_1318 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_9154_PassthroughTag) -> Self {
        Self { base: TraversalContext_9154::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_9154::dtor(this as *mut TraversalContext_9154); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_UntypedDomainConcept {
    pub base: TraversalContext_UntypedDomainConcept,
}

impl rt::Destroy for InitTraversalContext_UntypedDomainConcept {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_UntypedDomainConcept) {
        InitTraversalContext_UntypedDomainConcept::dtor(this)
    }
}

impl InitTraversalContext_UntypedDomainConcept {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_UntypedDomainConcept_PassthroughTag) -> Self {
        Self { base: TraversalContext_UntypedDomainConcept::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_UntypedDomainConcept::dtor(this as *mut TraversalContext_UntypedDomainConcept);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_8ebc {
    pub base: TraversalContext_4645,
}

impl rt::Destroy for InitTraversalContext_8ebc {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_8ebc) { InitTraversalContext_8ebc::dtor(this) }
}

impl InitTraversalContext_8ebc {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_4645_PassthroughTag) -> Self {
        Self { base: TraversalContext_4645::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_4645::dtor(this as *mut TraversalContext_4645); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_9d82 {
    pub base: TraversalContext_32a3,
}

impl rt::Destroy for InitTraversalContext_9d82 {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_9d82) { InitTraversalContext_9d82::dtor(this) }
}

impl InitTraversalContext_9d82 {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_32a3_PassthroughTag) -> Self {
        Self { base: TraversalContext_32a3::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_32a3::dtor(this as *mut TraversalContext_32a3); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_d26b {
    pub base: TraversalContext_8bca,
}

impl rt::Destroy for InitTraversalContext_d26b {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_d26b) { InitTraversalContext_d26b::dtor(this) }
}

impl InitTraversalContext_d26b {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_8bca_PassthroughTag) -> Self {
        Self { base: TraversalContext_8bca::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TraversalContext_8bca::dtor(this as *mut TraversalContext_8bca); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitTraversalContext_InGrammarImpl_PatternNode {
    pub base: TraversalContext_InGrammarImpl_PatternNode,
}

impl rt::Destroy for InitTraversalContext_InGrammarImpl_PatternNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut InitTraversalContext_InGrammarImpl_PatternNode) {
        InitTraversalContext_InGrammarImpl_PatternNode::dtor(this)
    }
}

impl InitTraversalContext_InGrammarImpl_PatternNode {
    #[inline]
    pub unsafe fn new(p1: *mut TraversalState, p2: TraversalContext_InGrammarImpl_PatternNode_PassthroughTag) -> Self {
        Self { base: TraversalContext_InGrammarImpl_PatternNode::new(p1, p2) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TraversalContext_InGrammarImpl_PatternNode::dtor(this as *mut TraversalContext_InGrammarImpl_PatternNode);
    }
}

impl InitTraversalContext_Domain_Value {
    #[inline]
    pub unsafe fn Passthrough_IndirectDomain_Value(
        ret: *mut Self,
        other: *const InitTraversalContext_IndirectDomain_Value,
    ) {
        *ret = Self::new(
            TraversalContext_IndirectDomain_Value::state(other as *const TraversalContext_IndirectDomain_Value),
            TraversalContext_Domain_Value_PassthroughTag { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn Passthrough_OwningDomain_Value(
        ret: *mut Self,
        other: *const InitTraversalContext_OwningDomain_Value,
    ) {
        *ret = Self::new(
            TraversalContext_OwningDomain_Value::state(other as *const TraversalContext_OwningDomain_Value),
            TraversalContext_Domain_Value_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_IndirectDomain_Value {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_IndirectDomain_Value_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_OwningDomain_Value {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_OwningDomain_Value_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_858b {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_0e7f_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_bddd {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_bdef_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_18c0 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_5e9d_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_a900 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_8052_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_a902 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_86ee_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_e03d {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            domain_implementor_TraversalContext_306f_PassthroughTag_bb710 { _empty: 0 },
        );
    }
}

impl InitTraversalContext_a4e7 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_50f0_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_4a15 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_9f93_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_f934 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_096f_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_1cef {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_9623_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_6ca7 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_0ed9_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_91b5 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_53b0_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_9b45 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_562c_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_caab {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_5c09_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_8e16 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_c595_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_9668 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_7116_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_458e {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_6e26_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_8d2c {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_6cbe_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_16c0 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_9cf6_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_0963 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_f452_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_3647 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_7cef_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_6b12 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_355a_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_8807 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_adc8_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_0657 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_2812_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_16c3 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_0269_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_9755 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_0c96_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_e67d {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_6e6a_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_e1a9 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_93f8_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_af53 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_12ea_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_4274 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_57ce_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_ef43 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_906d_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_591d {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_8a38_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_234f {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_59d3_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_64cc {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_a439_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_110e {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_8f9e_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_b257 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_401a_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_6823 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_c924_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_9fb0 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_a842_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_ArbitraryImpl_bool {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_ArbitraryImpl_bool_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_ArbitraryImpl_i8 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_ArbitraryImpl_i8_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_ArbitraryImpl_f64 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_ArbitraryImpl_f64_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_ArbitraryImpl_i32 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_ArbitraryImpl_i32_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_ArbitraryImpl_u8 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_ArbitraryImpl_u8_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_ArbitraryImpl_u32 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_ArbitraryImpl_u32_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_ArbitraryImpl_u16 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_ArbitraryImpl_u16_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_c7b9 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_377a_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_ef1f {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_ea2c_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_BitFlagCombinationOfImpl_Flag {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_BitFlagCombinationOfImpl_Flag_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_ElementOfImpl_Value {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_ElementOfImpl_Value_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_ElementOfImpl_bool {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_ElementOfImpl_bool_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_ElementOfImpl_i8 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_ElementOfImpl_i8_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_ElementOfImpl_i32 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_ElementOfImpl_i32_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_ElementOfImpl_vector_u8 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_ElementOfImpl_vector_u8_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_ElementOfImpl_vector_u16 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_ElementOfImpl_vector_u16_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_ElementOfImpl_u32 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_ElementOfImpl_u32_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_ElementOfImpl_DefaultExportKind {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_ElementOfImpl_DefaultExportKind_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_ElementOfImpl_DriverActionKind {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_ElementOfImpl_DriverActionKind_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_ElementOfImpl_EdgeKind {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_ElementOfImpl_EdgeKind_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_ElementOfImpl_OpKind {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_ElementOfImpl_OpKind_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_5a64 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_2876_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_ElementOfImpl_ThenSettleKind {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_ElementOfImpl_ThenSettleKind_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_ElementOfImpl_WrapperKind {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_ElementOfImpl_WrapperKind_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_ElementOfImpl_SharedFlag {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_ElementOfImpl_SharedFlag_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_45de {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_e545_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_ElementOfImpl_GenericKind {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_ElementOfImpl_GenericKind_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_ElementOfImpl_Nullability {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_ElementOfImpl_Nullability_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_ElementOfImpl_ValueType {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_ElementOfImpl_ValueType_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_ElementOfImpl_WasmOpcode {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_ElementOfImpl_WasmOpcode_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_FilterImpl_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_FilterImpl_vector_FuzzBinopOp_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_FilterImpl_Flags {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_FilterImpl_Flags_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_InRangeImpl_i8 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_InRangeImpl_i8_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_InRangeImpl_i32_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_InRangeImpl_u8 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_InRangeImpl_u8_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_InRangeImpl_u32 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_InRangeImpl_u32_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_InRegexpImpl {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_InRegexpImpl_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_8db8 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_edd2_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_MapImpl_Lambda_ArbitraryImpl_f64 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_MapImpl_Lambda_ArbitraryImpl_f64_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_7505 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_6e6d_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_598e {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_cffd_PassthroughTag { _empty: 0 },
        );
    }
}

impl domain_implementor_InitTraversalContext_MapImpl_Lambda_InRangeImpl_i8_fc033 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_PassthroughTag_88b71 { _empty: 0 },
        );
    }
}

impl domain_implementor_InitTraversalContext_MapImpl_Lambda_InRangeImpl_i8_a4729 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_PassthroughTag_af1fc { _empty: 0 },
        );
    }
}

impl InitTraversalContext_687d {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_33cf_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_0965 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_fe8b_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_MapImpl_Lambda_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_MapImpl_Lambda_InRangeImpl_i32_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_acfe {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_6361_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_1a58 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_16f2_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_05be {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_6ac7_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_0ee0 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_f88f_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_e1fe {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_0ba0_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_2682 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_4fb1_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_0f6b {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_291d_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_117c {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_b6cf_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_MapImpl_fn_Domain_Value {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_MapImpl_fn_Domain_Value_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_347c {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_70f7_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_0d76 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_41ac_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_13b0 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_896f_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_629f {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_0c66_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_751b {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_5509_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_3aad {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_f0f3_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_9ec9 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_8017_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_381f {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_39e7_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_6d41 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_bdaf_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_945d {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_5c32_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_c69f {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_aba5_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_b6b8 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_497f_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_d23f {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_b1e1_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_4785 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            domain_implementor_TraversalContext_306f_PassthroughTag_e3d50 { _empty: 0 },
        );
    }
}

impl InitTraversalContext_1a8f {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_db76_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_3e62 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_4931_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_cb86 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_20ec_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_4243 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_04e5_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_2094 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_9371_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_788b {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_0882_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_b5e0 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_6eae_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_5df7 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_194b_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_bb23 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_1e8a_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_67f1 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_4863_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_d64b {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_c2ad_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_3c3e {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_92ca_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_dd4c {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_02b1_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_d169 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_fc75_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_252e {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_ae3c_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_842d {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_74b9_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_e249 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_621a_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_ce8f {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_a930_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_5681 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_964e_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_1318 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_9154_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_UntypedDomainConcept {
    #[inline]
    pub unsafe fn Passthrough_Domain_Value(ret: *mut Self, other: *const InitTraversalContext_Domain_Value) {
        *ret = Self::new(
            TraversalContext_Domain_Value::state(other as *const TraversalContext_Domain_Value),
            TraversalContext_UntypedDomainConcept_PassthroughTag { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn Passthrough_Domain_vector_u8(ret: *mut Self, other: *const InitTraversalContext_Domain_vector_u8) {
        *ret = Self::new(
            TraversalContext_Domain_vector_u8::state(other as *const TraversalContext_Domain_vector_u8),
            TraversalContext_UntypedDomainConcept_PassthroughTag { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn Passthrough_Domain_vector_u16(ret: *mut Self, other: *const InitTraversalContext_Domain_vector_u16) {
        *ret = Self::new(
            TraversalContext_Domain_vector_u16::state(other as *const TraversalContext_Domain_vector_u16),
            TraversalContext_UntypedDomainConcept_PassthroughTag { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn Passthrough_Domain_vector_FuzzBinopOp(
        ret: *mut Self,
        other: *const InitTraversalContext_Domain_vector_FuzzBinopOp,
    ) {
        *ret = Self::new(
            TraversalContext_Domain_vector_FuzzBinopOp::state(
                other as *const TraversalContext_Domain_vector_FuzzBinopOp,
            ),
            TraversalContext_UntypedDomainConcept_PassthroughTag { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn Passthrough_Domain_Flags(ret: *mut Self, other: *const InitTraversalContext_Domain_Flags) {
        *ret = Self::new(
            TraversalContext_Domain_Flags::state(other as *const TraversalContext_Domain_Flags),
            TraversalContext_UntypedDomainConcept_PassthroughTag { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn Passthrough_Domain_Float32(ret: *mut Self, other: *const InitTraversalContext_Domain_Float32) {
        *ret = Self::new(
            TraversalContext_Domain_Float32::state(other as *const TraversalContext_Domain_Float32),
            TraversalContext_UntypedDomainConcept_PassthroughTag { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn Passthrough_Domain_Simd128(ret: *mut Self, other: *const InitTraversalContext_Domain_Simd128) {
        *ret = Self::new(
            TraversalContext_Domain_Simd128::state(other as *const TraversalContext_Domain_Simd128),
            TraversalContext_UntypedDomainConcept_PassthroughTag { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn Passthrough_Domain_FuzzBinopOp(
        ret: *mut Self,
        other: *const InitTraversalContext_Domain_FuzzBinopOp,
    ) {
        *ret = Self::new(
            TraversalContext_Domain_FuzzBinopOp::state(other as *const TraversalContext_Domain_FuzzBinopOp),
            TraversalContext_UntypedDomainConcept_PassthroughTag { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn Passthrough_Domain_FuzzExtMulPairwiseTree(
        ret: *mut Self,
        other: *const InitTraversalContext_Domain_FuzzExtMulPairwiseTree,
    ) {
        *ret = Self::new(
            TraversalContext_Domain_FuzzExtMulPairwiseTree::state(
                other as *const TraversalContext_Domain_FuzzExtMulPairwiseTree,
            ),
            TraversalContext_UntypedDomainConcept_PassthroughTag { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn Passthrough_Domain_Module(ret: *mut Self, other: *const InitTraversalContext_Domain_Module) {
        *ret = Self::new(
            TraversalContext_Domain_Module::state(other as *const TraversalContext_Domain_Module),
            TraversalContext_UntypedDomainConcept_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_8ebc {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_4645_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_9d82 {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_32a3_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_d26b {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_8bca_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_InGrammarImpl_PatternNode {
    #[inline]
    pub unsafe fn Passthrough_UntypedDomainConcept(
        ret: *mut Self,
        other: *const InitTraversalContext_UntypedDomainConcept,
    ) {
        *ret = Self::new(
            TraversalContext_UntypedDomainConcept::state(other as *const TraversalContext_UntypedDomainConcept),
            TraversalContext_InGrammarImpl_PatternNode_PassthroughTag { _empty: 0 },
        );
    }
}

impl InitTraversalContext_Domain_Value {
    #[inline]
    pub unsafe fn new_6881(other: *const InitTraversalContext_e03d) -> Self {
        let mut this = Self {
            base: TraversalContext_Domain_Value::new_3476(
                other as *const domain_implementor_TraversalContext_306f_f306f,
            ),
        };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_c278(other: *const InitTraversalContext_3e62) -> Self {
        let mut this = Self { base: TraversalContext_Domain_Value::new_1c49(other as *const TraversalContext_4931) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_Domain_vector_u8 {
    #[inline]
    pub unsafe fn new_292e(other: *const InitTraversalContext_9b45) -> Self {
        let mut this =
            Self { base: TraversalContext_Domain_vector_u8::new_4127(other as *const TraversalContext_562c) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_Domain_vector_u16 {
    #[inline]
    pub unsafe fn new_f7e3(other: *const InitTraversalContext_caab) -> Self {
        let mut this =
            Self { base: TraversalContext_Domain_vector_u16::new_9aa7(other as *const TraversalContext_5c09) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_Domain_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn new_FilterImpl_vector_FuzzBinopOp(
        other: *const InitTraversalContext_FilterImpl_vector_FuzzBinopOp,
    ) -> Self {
        let mut this = Self {
            base: TraversalContext_Domain_vector_FuzzBinopOp::new_FilterImpl_vector_FuzzBinopOp(
                other as *const TraversalContext_FilterImpl_vector_FuzzBinopOp,
            ),
        };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_Domain_Flags {
    #[inline]
    pub unsafe fn new_e9b8(other: *const InitTraversalContext_9b45) -> Self {
        let mut this = Self { base: TraversalContext_Domain_Flags::new_a14d(other as *const TraversalContext_562c) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_e4b1(other: *const InitTraversalContext_caab) -> Self {
        let mut this = Self { base: TraversalContext_Domain_Flags::new_d723(other as *const TraversalContext_5c09) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_FilterImpl_Flags(other: *const InitTraversalContext_FilterImpl_Flags) -> Self {
        let mut this = Self {
            base: TraversalContext_Domain_Flags::new_FilterImpl_Flags(
                other as *const TraversalContext_FilterImpl_Flags,
            ),
        };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_Domain_Float32 {
    #[inline]
    pub unsafe fn new_a91f(other: *const InitTraversalContext_3647) -> Self {
        let mut this = Self { base: TraversalContext_Domain_Float32::new_7b81(other as *const TraversalContext_7cef) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_a4a7(other: *const InitTraversalContext_6b12) -> Self {
        let mut this = Self { base: TraversalContext_Domain_Float32::new_febb(other as *const TraversalContext_355a) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_Domain_Simd128 {
    #[inline]
    pub unsafe fn new_635e(other: *const InitTraversalContext_18c0) -> Self {
        let mut this = Self { base: TraversalContext_Domain_Simd128::new_9e58(other as *const TraversalContext_5e9d) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_d04c(other: *const InitTraversalContext_a900) -> Self {
        let mut this = Self { base: TraversalContext_Domain_Simd128::new_f30d(other as *const TraversalContext_8052) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_c203(other: *const InitTraversalContext_a902) -> Self {
        let mut this = Self { base: TraversalContext_Domain_Simd128::new_2c70(other as *const TraversalContext_86ee) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_e12a(other: *const InitTraversalContext_8807) -> Self {
        let mut this = Self { base: TraversalContext_Domain_Simd128::new_b0c9(other as *const TraversalContext_adc8) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_Domain_FuzzBinopOp {
    #[inline]
    pub unsafe fn new_2a28(other: *const InitTraversalContext_252e) -> Self {
        let mut this =
            Self { base: TraversalContext_Domain_FuzzBinopOp::new_69c2(other as *const TraversalContext_ae3c) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_Domain_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn new_5468(other: *const InitTraversalContext_1cef) -> Self {
        let mut this = Self {
            base: TraversalContext_Domain_FuzzExtMulPairwiseTree::new_c883(other as *const TraversalContext_9623),
        };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_Domain_Module {
    #[inline]
    pub unsafe fn new_d7a7(other: *const InitTraversalContext_e249) -> Self {
        let mut this = Self { base: TraversalContext_Domain_Module::new_779b(other as *const TraversalContext_621a) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_bddd {
    #[inline]
    pub unsafe fn new_df97(other: *const InitTraversalContext_0657) -> Self {
        let mut this = Self { base: TraversalContext_bdef::new_9cac(other as *const TraversalContext_2812) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_18c0 {
    #[inline]
    pub unsafe fn new_d95f(other: *const InitTraversalContext_16c3) -> Self {
        let mut this = Self { base: TraversalContext_5e9d::new_c874(other as *const TraversalContext_0269) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_a900 {
    #[inline]
    pub unsafe fn new_f1bc(other: *const InitTraversalContext_0963) -> Self {
        let mut this = Self { base: TraversalContext_8052::new_725e(other as *const TraversalContext_f452) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_a902 {
    #[inline]
    pub unsafe fn new_61f8(other: *const InitTraversalContext_1cef) -> Self {
        let mut this = Self { base: TraversalContext_86ee::new_da01(other as *const TraversalContext_9623) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_4ed1(other: *const InitTraversalContext_0657) -> Self {
        let mut this = Self { base: TraversalContext_86ee::new_ac0b(other as *const TraversalContext_2812) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_9755 {
    #[inline]
    pub unsafe fn new_50da(other: *const InitTraversalContext_67f1) -> Self {
        let mut this = Self { base: TraversalContext_0c96::new_d8dd(other as *const TraversalContext_4863) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_e67d {
    #[inline]
    pub unsafe fn new_069a(other: *const InitTraversalContext_d64b) -> Self {
        let mut this = Self { base: TraversalContext_6e6a::new_8335(other as *const TraversalContext_c2ad) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_e1a9 {
    #[inline]
    pub unsafe fn new_cd6e(other: *const InitTraversalContext_16c0) -> Self {
        let mut this = Self { base: TraversalContext_93f8::new_87ec(other as *const TraversalContext_9cf6) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_af53 {
    #[inline]
    pub unsafe fn new_3c80(other: *const InitTraversalContext_3c3e) -> Self {
        let mut this = Self { base: TraversalContext_12ea::new_9e18(other as *const TraversalContext_92ca) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_4274 {
    #[inline]
    pub unsafe fn new_7a70(other: *const InitTraversalContext_dd4c) -> Self {
        let mut this = Self { base: TraversalContext_57ce::new_9f90(other as *const TraversalContext_02b1) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_ef43 {
    #[inline]
    pub unsafe fn new_bc98(other: *const InitTraversalContext_af53) -> Self {
        let mut this = Self { base: TraversalContext_906d::new_e6d4(other as *const TraversalContext_12ea) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_234f {
    #[inline]
    pub unsafe fn new_6795(other: *const InitTraversalContext_591d) -> Self {
        let mut this = Self { base: TraversalContext_59d3::new_a161(other as *const TraversalContext_8a38) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_7a4a(other: *const InitTraversalContext_842d) -> Self {
        let mut this = Self { base: TraversalContext_59d3::new_e0db(other as *const TraversalContext_74b9) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_ArbitraryImpl_bool {
    #[inline]
    pub unsafe fn new_67a0(other: *const InitTraversalContext_a4e7) -> Self {
        let mut this =
            Self { base: TraversalContext_ArbitraryImpl_bool::new_0f7a(other as *const TraversalContext_50f0) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_00b3(other: *const InitTraversalContext_1cef) -> Self {
        let mut this =
            Self { base: TraversalContext_ArbitraryImpl_bool::new_3f38(other as *const TraversalContext_9623) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_a901(other: *const InitTraversalContext_0963) -> Self {
        let mut this =
            Self { base: TraversalContext_ArbitraryImpl_bool::new_599e(other as *const TraversalContext_f452) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_cb9a(other: *const InitTraversalContext_0657) -> Self {
        let mut this =
            Self { base: TraversalContext_ArbitraryImpl_bool::new_b45c(other as *const TraversalContext_2812) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_4965(other: *const InitTraversalContext_16c3) -> Self {
        let mut this =
            Self { base: TraversalContext_ArbitraryImpl_bool::new_30c6(other as *const TraversalContext_0269) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_f305(other: *const InitTraversalContext_234f) -> Self {
        let mut this =
            Self { base: TraversalContext_ArbitraryImpl_bool::new_2edc(other as *const TraversalContext_59d3) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_ArbitraryImpl_i8 {
    #[inline]
    pub unsafe fn new_d4e5(other: *const InitTraversalContext_4785) -> Self {
        let mut this = Self {
            base: TraversalContext_ArbitraryImpl_i8::new_5b12(
                other as *const domain_implementor_TraversalContext_306f_1306f,
            ),
        };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_ArbitraryImpl_i32 {
    #[inline]
    pub unsafe fn new_a0c3(other: *const InitTraversalContext_858b) -> Self {
        let mut this =
            Self { base: TraversalContext_ArbitraryImpl_i32::new_60f9(other as *const TraversalContext_0e7f) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_a67a(other: *const InitTraversalContext_a4e7) -> Self {
        let mut this =
            Self { base: TraversalContext_ArbitraryImpl_i32::new_7665(other as *const TraversalContext_50f0) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_b7a8(other: *const InitTraversalContext_4a15) -> Self {
        let mut this =
            Self { base: TraversalContext_ArbitraryImpl_i32::new_04df(other as *const TraversalContext_9f93) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_ArbitraryImpl_u8 {
    #[inline]
    pub unsafe fn new_5463(other: *const InitTraversalContext_9755) -> Self {
        let mut this =
            Self { base: TraversalContext_ArbitraryImpl_u8::new_31a7(other as *const TraversalContext_0c96) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_86d3(other: *const InitTraversalContext_e67d) -> Self {
        let mut this =
            Self { base: TraversalContext_ArbitraryImpl_u8::new_0266(other as *const TraversalContext_6e6a) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_58d1(other: *const InitTraversalContext_4274) -> Self {
        let mut this =
            Self { base: TraversalContext_ArbitraryImpl_u8::new_4a1e(other as *const TraversalContext_57ce) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_560a(other: *const InitTraversalContext_ef43) -> Self {
        let mut this =
            Self { base: TraversalContext_ArbitraryImpl_u8::new_55c9(other as *const TraversalContext_906d) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_69ce(other: *const InitTraversalContext_4243) -> Self {
        let mut this =
            Self { base: TraversalContext_ArbitraryImpl_u8::new_a476(other as *const TraversalContext_04e5) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_ArbitraryImpl_u16 {
    #[inline]
    pub unsafe fn new_676f(other: *const InitTraversalContext_b5e0) -> Self {
        let mut this =
            Self { base: TraversalContext_ArbitraryImpl_u16::new_cb74(other as *const TraversalContext_6eae) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_ef1f {
    #[inline]
    pub unsafe fn new_c81c(other: *const InitTraversalContext_6ca7) -> Self {
        let mut this = Self { base: TraversalContext_ea2c::new_0910(other as *const TraversalContext_0ed9) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_ElementOfImpl_bool {
    #[inline]
    pub unsafe fn new_ae2f(other: *const InitTraversalContext_6823) -> Self {
        let mut this =
            Self { base: TraversalContext_ElementOfImpl_bool::new_be97(other as *const TraversalContext_c924) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_ElementOfImpl_DefaultExportKind {
    #[inline]
    pub unsafe fn new_c7f9(other: *const InitTraversalContext_af53) -> Self {
        let mut this = Self {
            base: TraversalContext_ElementOfImpl_DefaultExportKind::new_bd91(other as *const TraversalContext_12ea),
        };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_ElementOfImpl_DriverActionKind {
    #[inline]
    pub unsafe fn new_e878(other: *const InitTraversalContext_9755) -> Self {
        let mut this = Self {
            base: TraversalContext_ElementOfImpl_DriverActionKind::new_9cae(other as *const TraversalContext_0c96),
        };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_ElementOfImpl_EdgeKind {
    #[inline]
    pub unsafe fn new_69f5(other: *const InitTraversalContext_e67d) -> Self {
        let mut this =
            Self { base: TraversalContext_ElementOfImpl_EdgeKind::new_84c8(other as *const TraversalContext_6e6a) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_ElementOfImpl_OpKind {
    #[inline]
    pub unsafe fn new_2258(other: *const InitTraversalContext_4274) -> Self {
        let mut this =
            Self { base: TraversalContext_ElementOfImpl_OpKind::new_0561(other as *const TraversalContext_57ce) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_f713(other: *const InitTraversalContext_ef43) -> Self {
        let mut this =
            Self { base: TraversalContext_ElementOfImpl_OpKind::new_0b7b(other as *const TraversalContext_906d) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_5a64 {
    #[inline]
    pub unsafe fn new_2951(other: *const InitTraversalContext_d169) -> Self {
        let mut this = Self { base: TraversalContext_2876::new_0c88(other as *const TraversalContext_fc75) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_ElementOfImpl_ThenSettleKind {
    #[inline]
    pub unsafe fn new_028a(other: *const InitTraversalContext_ef43) -> Self {
        let mut this = Self {
            base: TraversalContext_ElementOfImpl_ThenSettleKind::new_e0ec(other as *const TraversalContext_906d),
        };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_ElementOfImpl_WrapperKind {
    #[inline]
    pub unsafe fn new_495b(other: *const InitTraversalContext_4274) -> Self {
        let mut this =
            Self { base: TraversalContext_ElementOfImpl_WrapperKind::new_8cbc(other as *const TraversalContext_57ce) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_ElementOfImpl_ValueType {
    #[inline]
    pub unsafe fn new_8230(other: *const InitTraversalContext_b257) -> Self {
        let mut this =
            Self { base: TraversalContext_ElementOfImpl_ValueType::new_6a58(other as *const TraversalContext_401a) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_ElementOfImpl_WasmOpcode {
    #[inline]
    pub unsafe fn new_5b4c(other: *const InitTraversalContext_0963) -> Self {
        let mut this =
            Self { base: TraversalContext_ElementOfImpl_WasmOpcode::new_e555(other as *const TraversalContext_f452) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_7c05(other: *const InitTraversalContext_3647) -> Self {
        let mut this =
            Self { base: TraversalContext_ElementOfImpl_WasmOpcode::new_cf00(other as *const TraversalContext_7cef) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_ac1f(other: *const InitTraversalContext_6b12) -> Self {
        let mut this =
            Self { base: TraversalContext_ElementOfImpl_WasmOpcode::new_64d5(other as *const TraversalContext_355a) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_cfbb(other: *const InitTraversalContext_8807) -> Self {
        let mut this =
            Self { base: TraversalContext_ElementOfImpl_WasmOpcode::new_efae(other as *const TraversalContext_adc8) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_ab39(other: *const InitTraversalContext_0657) -> Self {
        let mut this =
            Self { base: TraversalContext_ElementOfImpl_WasmOpcode::new_95a3(other as *const TraversalContext_2812) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_f7fc(other: *const InitTraversalContext_16c3) -> Self {
        let mut this =
            Self { base: TraversalContext_ElementOfImpl_WasmOpcode::new_107a(other as *const TraversalContext_0269) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_FilterImpl_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn new_0697(other: *const InitTraversalContext_8807) -> Self {
        let mut this = Self {
            base: TraversalContext_FilterImpl_vector_FuzzBinopOp::new_568e(other as *const TraversalContext_adc8),
        };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_InRangeImpl_i8 {
    #[inline]
    pub unsafe fn new_cd57(other: *const InitTraversalContext_1a8f) -> Self {
        let mut this = Self { base: TraversalContext_InRangeImpl_i8::new_5ae7(other as *const TraversalContext_db76) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn new_f5fb(other: *const InitTraversalContext_f934) -> Self {
        let mut this = Self { base: TraversalContext_InRangeImpl_i32::new_6653(other as *const TraversalContext_096f) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_7811(other: *const InitTraversalContext_1cef) -> Self {
        let mut this = Self { base: TraversalContext_InRangeImpl_i32::new_7682(other as *const TraversalContext_9623) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_b21c(other: *const InitTraversalContext_458e) -> Self {
        let mut this = Self { base: TraversalContext_InRangeImpl_i32::new_7127(other as *const TraversalContext_6e26) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_3d25(other: *const InitTraversalContext_0963) -> Self {
        let mut this = Self { base: TraversalContext_InRangeImpl_i32::new_7887(other as *const TraversalContext_f452) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_aacf(other: *const InitTraversalContext_0657) -> Self {
        let mut this = Self { base: TraversalContext_InRangeImpl_i32::new_41ba(other as *const TraversalContext_2812) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_9d9e(other: *const InitTraversalContext_16c3) -> Self {
        let mut this = Self { base: TraversalContext_InRangeImpl_i32::new_1132(other as *const TraversalContext_0269) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_afca(other: *const InitTraversalContext_cb86) -> Self {
        let mut this = Self { base: TraversalContext_InRangeImpl_i32::new_206c(other as *const TraversalContext_20ec) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_InRangeImpl_u8 {
    #[inline]
    pub unsafe fn new_8d48(other: *const InitTraversalContext_bddd) -> Self {
        let mut this = Self { base: TraversalContext_InRangeImpl_u8::new_ae16(other as *const TraversalContext_bdef) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_3569(other: *const InitTraversalContext_16c3) -> Self {
        let mut this = Self { base: TraversalContext_InRangeImpl_u8::new_f451(other as *const TraversalContext_0269) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_2e4f(other: *const InitTraversalContext_af53) -> Self {
        let mut this = Self { base: TraversalContext_InRangeImpl_u8::new_8bf4(other as *const TraversalContext_12ea) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl domain_implementor_InitTraversalContext_MapImpl_Lambda_InRangeImpl_i8_a4729 {
    #[inline]
    pub unsafe fn new_76cd(other: *const InitTraversalContext_2094) -> Self {
        let mut this = Self {
            base: domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_87583::new_3266(
                other as *const TraversalContext_9371,
            ),
        };
        Self::Decrement(&raw mut this);
        this
    }
}

impl domain_implementor_InitTraversalContext_MapImpl_Lambda_InRangeImpl_i8_fc033 {
    #[inline]
    pub unsafe fn new_7ba8(other: *const InitTraversalContext_5df7) -> Self {
        let mut this = Self {
            base: domain_implementor_TraversalContext_MapImpl_Lambda_InRangeImpl_i8_bf92c::new_aae6(
                other as *const TraversalContext_194b,
            ),
        };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_0965 {
    #[inline]
    pub unsafe fn new_282a(other: *const InitTraversalContext_788b) -> Self {
        let mut this = Self { base: TraversalContext_fe8b::new_a534(other as *const TraversalContext_0882) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_687d {
    #[inline]
    pub unsafe fn new_aa51(other: *const InitTraversalContext_bb23) -> Self {
        let mut this = Self { base: TraversalContext_33cf::new_efcc(other as *const TraversalContext_1e8a) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_e1fe {
    #[inline]
    pub unsafe fn new_a3a2(other: *const InitTraversalContext_5681) -> Self {
        let mut this = Self { base: TraversalContext_0ba0::new_d32c(other as *const TraversalContext_964e) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_2682 {
    #[inline]
    pub unsafe fn new_b484(other: *const InitTraversalContext_1318) -> Self {
        let mut this = Self { base: TraversalContext_4fb1::new_9f1e(other as *const TraversalContext_9154) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_MapImpl_fn_Domain_Value {
    #[inline]
    pub unsafe fn new_f95b(other: *const InitTraversalContext_9668) -> Self {
        let mut this =
            Self { base: TraversalContext_MapImpl_fn_Domain_Value::new_aa3f(other as *const TraversalContext_7116) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_13b0 {
    #[inline]
    pub unsafe fn new_79d1(other: *const InitTraversalContext_ce8f) -> Self {
        let mut this = Self { base: TraversalContext_896f::new_47e1(other as *const TraversalContext_a930) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_751b {
    #[inline]
    pub unsafe fn new_b844(other: *const InitTraversalContext_16c3) -> Self {
        let mut this = Self { base: TraversalContext_5509::new_55f5(other as *const TraversalContext_0269) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_c69f {
    #[inline]
    pub unsafe fn new_0057(other: *const InitTraversalContext_234f) -> Self {
        let mut this = Self { base: TraversalContext_aba5::new_e545(other as *const TraversalContext_59d3) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_4785 {
    #[inline]
    pub unsafe fn new_fc28(other: *const InitTraversalContext_e03d) -> Self {
        let mut this = Self {
            base: domain_implementor_TraversalContext_306f_1306f::new_8246(
                other as *const domain_implementor_TraversalContext_306f_f306f,
            ),
        };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_8573(other: *const InitTraversalContext_8e16) -> Self {
        let mut this = Self {
            base: domain_implementor_TraversalContext_306f_1306f::new_274d(other as *const TraversalContext_c595),
        };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_1a8f {
    #[inline]
    pub unsafe fn new_c64f(other: *const InitTraversalContext_91b5) -> Self {
        let mut this = Self { base: TraversalContext_db76::new_3672(other as *const TraversalContext_53b0) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_cb86 {
    #[inline]
    pub unsafe fn new_53c0(other: *const InitTraversalContext_458e) -> Self {
        let mut this = Self { base: TraversalContext_20ec::new_7a13(other as *const TraversalContext_6e26) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_4243 {
    #[inline]
    pub unsafe fn new_3a7d(other: *const InitTraversalContext_a4e7) -> Self {
        let mut this = Self { base: TraversalContext_04e5::new_8da0(other as *const TraversalContext_50f0) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_5626(other: *const InitTraversalContext_4a15) -> Self {
        let mut this = Self { base: TraversalContext_04e5::new_af8d(other as *const TraversalContext_9f93) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_67f1 {
    #[inline]
    pub unsafe fn new_367d(other: *const InitTraversalContext_e1a9) -> Self {
        let mut this = Self { base: TraversalContext_4863::new_de73(other as *const TraversalContext_93f8) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_d64b {
    #[inline]
    pub unsafe fn new_15a1(other: *const InitTraversalContext_af53) -> Self {
        let mut this = Self { base: TraversalContext_c2ad::new_d62a(other as *const TraversalContext_12ea) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_3c3e {
    #[inline]
    pub unsafe fn new_7e8d(other: *const InitTraversalContext_e1a9) -> Self {
        let mut this = Self { base: TraversalContext_92ca::new_73b8(other as *const TraversalContext_93f8) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_dd4c {
    #[inline]
    pub unsafe fn new_696f(other: *const InitTraversalContext_af53) -> Self {
        let mut this = Self { base: TraversalContext_02b1::new_ff09(other as *const TraversalContext_12ea) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_d169 {
    #[inline]
    pub unsafe fn new_20a8(other: *const InitTraversalContext_e1a9) -> Self {
        let mut this = Self { base: TraversalContext_fc75::new_a01b(other as *const TraversalContext_93f8) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_842d {
    #[inline]
    pub unsafe fn new_0034(other: *const InitTraversalContext_9fb0) -> Self {
        let mut this = Self { base: TraversalContext_74b9::new_6eb2(other as *const TraversalContext_a842) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_e249 {
    #[inline]
    pub unsafe fn new_ae71(other: *const InitTraversalContext_8d2c) -> Self {
        let mut this = Self { base: TraversalContext_621a::new_abc4(other as *const TraversalContext_6cbe) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_ce8f {
    #[inline]
    pub unsafe fn new_facd(other: *const InitTraversalContext_110e) -> Self {
        let mut this = Self { base: TraversalContext_a930::new_b0da(other as *const TraversalContext_8f9e) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_5681 {
    #[inline]
    pub unsafe fn new_83f9(other: *const InitTraversalContext_6823) -> Self {
        let mut this = Self { base: TraversalContext_964e::new_c5cc(other as *const TraversalContext_c924) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_1318 {
    #[inline]
    pub unsafe fn new_3424(other: *const InitTraversalContext_64cc) -> Self {
        let mut this = Self { base: TraversalContext_9154::new_71f5(other as *const TraversalContext_a439) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_InGrammarImpl_PatternNode {
    #[inline]
    pub unsafe fn new_633c(other: *const InitTraversalContext_9b45) -> Self {
        let mut this =
            Self { base: TraversalContext_InGrammarImpl_PatternNode::new_602e(other as *const TraversalContext_562c) };
        Self::Decrement(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn new_b2fd(other: *const InitTraversalContext_caab) -> Self {
        let mut this =
            Self { base: TraversalContext_InGrammarImpl_PatternNode::new_03fc(other as *const TraversalContext_5c09) };
        Self::Decrement(&raw mut this);
        this
    }
}

impl InitTraversalContext_Domain_Value {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_Domain_vector_u8 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_Domain_vector_u16 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_Domain_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_Domain_Flags {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_Domain_Float32 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_Domain_Simd128 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_Domain_FuzzBinopOp {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_Domain_FuzzExtMulPairwiseTree {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_Domain_Module {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_bddd {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_18c0 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_a900 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_a902 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_9755 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_e67d {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_e1a9 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_af53 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_4274 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_ef43 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_234f {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_ArbitraryImpl_bool {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_ArbitraryImpl_i8 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_ArbitraryImpl_i32 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_ArbitraryImpl_u8 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_ArbitraryImpl_u16 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_ef1f {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_ElementOfImpl_bool {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_ElementOfImpl_DefaultExportKind {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_ElementOfImpl_DriverActionKind {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_ElementOfImpl_EdgeKind {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_ElementOfImpl_OpKind {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_5a64 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_ElementOfImpl_ThenSettleKind {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_ElementOfImpl_WrapperKind {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_ElementOfImpl_ValueType {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_ElementOfImpl_WasmOpcode {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_FilterImpl_vector_FuzzBinopOp {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_InRangeImpl_i8 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_InRangeImpl_i32 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_InRangeImpl_u8 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl domain_implementor_InitTraversalContext_MapImpl_Lambda_InRangeImpl_i8_fc033 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl domain_implementor_InitTraversalContext_MapImpl_Lambda_InRangeImpl_i8_a4729 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_687d {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_0965 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_e1fe {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_2682 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_MapImpl_fn_Domain_Value {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_13b0 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_751b {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_c69f {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_4785 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_1a8f {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_cb86 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_4243 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_67f1 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_d64b {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_3c3e {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_dd4c {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_d169 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_842d {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_e249 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_ce8f {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_5681 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_1318 {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}

impl InitTraversalContext_InGrammarImpl_PatternNode {
    #[inline]
    pub unsafe fn Decrement(this: *mut Self) {
        if (*(*this).base.state_).init_budget >= 0 {
            (*(*this).base.state_).init_budget = (*(*this).base.state_).init_budget.wrapping_sub(1);
        }
    }
}
