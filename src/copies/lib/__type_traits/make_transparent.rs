//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/make_transparent.h

use crate::lib::__functional::operations::{less, less_i32, less_string};
use crate::lib::map::{
    __map_value_compare_string_2888, __map_value_compare_string_5332, __map_value_compare_string_a718,
    __map_value_compare_string_d2b3,
};
use crate::src::ast::modules::SourceTextModuleDescriptor_ModuleRequestComparer;
use crate::src::base::address_region::AddressRegion_StartAddressLess;
use crate::src::compiler::backend::register_allocator_verifier::OperandAsKeyLess;
use crate::src::compiler::code_assembler::CodeAssemblerVariable_ImplComparator;
use crate::src::compiler::js_inlining_heuristic::JSInliningHeuristic_CandidateCompare;
use crate::src::compiler::turboshaft::loop_finder::LoopFinder_BlockCmp;
use crate::src::compiler::turboshaft::wasm_revec_reducer::StoreInfoCompare;
use crate::src::copies::lib::__functional::operations::{
    __Cr_less_BasicBlock_ptr_adf9e, __Cr_less_Segment_18351, __Cr_less_Segment_1d5d8, __Cr_less_Segment_8b330,
    __Cr_less_Segment_c03fa, less_Builtin, less_ElementsKind, less_HeapObjectHeader_ptr, less_InlinedAllocation_ptr,
    less_Node_ptr, less_OpIndex, less_PropertyKey, less_RpoNumber, less_String16, less_Tagged_AccessorPair,
    less_ValueNode_ptr, less_Variable_ptr, less_const_MemoryChunk_ptr, less_shared_ptr_NativeModule, less_string_view,
    less_tuple_ValueNode_ptr_i32, less_u16, less_u32, less_usize, less_void_ptr,
};
use crate::src::copies::lib::map::{
    __map_value_compare_10ec, __map_value_compare_180b, __map_value_compare_1a96, __map_value_compare_2142,
    __map_value_compare_3043, __map_value_compare_4410, __map_value_compare_4dad, __map_value_compare_5165,
    __map_value_compare_5302, __map_value_compare_594b, __map_value_compare_7bdf, __map_value_compare_8202,
    __map_value_compare_99d8, __map_value_compare_BasicBlock_ptr_5259, __map_value_compare_BasicBlock_ptr_b605,
    __map_value_compare_Capture_ptr_1b9d, __map_value_compare_Capture_ptr_ab2b, __map_value_compare_Capture_ptr_b678,
    __map_value_compare_Capture_ptr_c936, __map_value_compare_HeapObjectRef_29c2,
    __map_value_compare_HeapObjectRef_5529, __map_value_compare_HeapObjectRef_6d76,
    __map_value_compare_HeapObjectRef_d714, __map_value_compare_Impl_ptr_3c7b, __map_value_compare_Impl_ptr_dfb2,
    __map_value_compare_Isolate_ptr_2429, __map_value_compare_Isolate_ptr_3ead, __map_value_compare_Isolate_ptr_6182,
    __map_value_compare_Isolate_ptr_6a27, __map_value_compare_Isolate_ptr_9118, __map_value_compare_Isolate_ptr_ebe2,
    __map_value_compare_Key_1ffc, __map_value_compare_Key_c004, __map_value_compare_Label_ptr_2af6,
    __map_value_compare_Label_ptr_f92a, __map_value_compare_MapRef_5314, __map_value_compare_MapRef_69f3,
    __map_value_compare_MoveKey_1410, __map_value_compare_MoveKey_4318, __map_value_compare_MoveKey_a93b,
    __map_value_compare_MoveKey_ac94, __map_value_compare_Node_ptr_1fb5, __map_value_compare_Node_ptr_300a,
    __map_value_compare_Node_ptr_4544, __map_value_compare_Node_ptr_5407, __map_value_compare_Node_ptr_68d1,
    __map_value_compare_Node_ptr_6984, __map_value_compare_Node_ptr_79f7, __map_value_compare_Node_ptr_8d02,
    __map_value_compare_Node_ptr_aeb9, __map_value_compare_Node_ptr_c2bd, __map_value_compare_Node_ptr_c868,
    __map_value_compare_Node_ptr_fd35, __map_value_compare_OpIndex_166f, __map_value_compare_OpIndex_3734,
    __map_value_compare_OpIndex_569c, __map_value_compare_OpIndex_756b, __map_value_compare_OpIndex_c9b7,
    __map_value_compare_OpIndex_cade, __map_value_compare_RootIndex_32e9, __map_value_compare_RootIndex_b159,
    __map_value_compare_RpoNumber_24e5, __map_value_compare_RpoNumber_9b9c, __map_value_compare_RpoNumber_ca10,
    __map_value_compare_RpoNumber_f203, __map_value_compare_String16_1171, __map_value_compare_String16_25e0,
    __map_value_compare_String16_b11b, __map_value_compare_String16_bcbc, __map_value_compare_String16_d1f7,
    __map_value_compare_String16_d590, __map_value_compare_Tagged_Smi_21f5, __map_value_compare_Tagged_Smi_b8ab,
    __map_value_compare_ValueNode_ptr_265f, __map_value_compare_ValueNode_ptr_6497,
    __map_value_compare_ValueNode_ptr_83e5, __map_value_compare_ValueNode_ptr_88fe,
    __map_value_compare_ValueNode_ptr_cfce, __map_value_compare_ValueNode_ptr_e8f6, __map_value_compare_Variable_76ac,
    __map_value_compare_Variable_b6d2, __map_value_compare_Vector_const_u32_3f02,
    __map_value_compare_ZoneObject_ptr_80f5, __map_value_compare_ZoneObject_ptr_b853,
    __map_value_compare_Zone_ptr_238a, __map_value_compare_Zone_ptr_a736, __map_value_compare_a8c2,
    __map_value_compare_aca3, __map_value_compare_ae32, __map_value_compare_b63c, __map_value_compare_c40b,
    __map_value_compare_c6e9, __map_value_compare_c8df, __map_value_compare_const_string_3438,
    __map_value_compare_const_string_f21e, __map_value_compare_const_u8_ptr_d6f8,
    __map_value_compare_const_u8_ptr_f21f, __map_value_compare_dbf7, __map_value_compare_ddad,
    __map_value_compare_dde4, __map_value_compare_e873, __map_value_compare_eac0, __map_value_compare_efad,
    __map_value_compare_f607, __map_value_compare_f64_pair_const_f64_u32_less,
    __map_value_compare_f64_pair_const_f64_u32_less_f64, __map_value_compare_f779, __map_value_compare_fe28,
    __map_value_compare_i32_0ead, __map_value_compare_i32_226a, __map_value_compare_i32_241a,
    __map_value_compare_i32_2bbf, __map_value_compare_i32_2fa5, __map_value_compare_i32_44ca,
    __map_value_compare_i32_5495, __map_value_compare_i32_55cb, __map_value_compare_i32_5747,
    __map_value_compare_i32_580c, __map_value_compare_i32_5f2c, __map_value_compare_i32_658e,
    __map_value_compare_i32_72c5, __map_value_compare_i32_749e, __map_value_compare_i32_74e2,
    __map_value_compare_i32_7e34, __map_value_compare_i32_7ed2, __map_value_compare_i32_8e4f,
    __map_value_compare_i32_9227, __map_value_compare_i32_9473, __map_value_compare_i32_984d,
    __map_value_compare_i32_a15e, __map_value_compare_i32_b0e4, __map_value_compare_i32_b5cc,
    __map_value_compare_i32_b6d2, __map_value_compare_i32_b74a, __map_value_compare_i32_b76b,
    __map_value_compare_i32_c615, __map_value_compare_i32_d0bc, __map_value_compare_i32_d5c7,
    __map_value_compare_i32_d844, __map_value_compare_i32_de4e, __map_value_compare_i32_edf9,
    __map_value_compare_i32_ff67, __map_value_compare_i32_pair_const_i32_JumpInfo_less,
    __map_value_compare_i32_pair_const_i32_Segment_less, __map_value_compare_i32_pair_const_i32_i32_less,
    __map_value_compare_i32_pair_const_i32_i32_less_i32, __map_value_compare_isize_3fd1,
    __map_value_compare_isize_5038, __map_value_compare_isize_84b0, __map_value_compare_isize_f214,
    __map_value_compare_pair_isize_isize_a178, __map_value_compare_pair_isize_isize_db8e,
    __map_value_compare_pair_usize_usize_0008, __map_value_compare_pair_usize_usize_002d,
    __map_value_compare_pair_usize_usize_4e11, __map_value_compare_pair_usize_usize_9346,
    __map_value_compare_string_1227, __map_value_compare_string_19b6, __map_value_compare_string_58b3,
    __map_value_compare_string_627b, __map_value_compare_string_7a73, __map_value_compare_string_8e92,
    __map_value_compare_string_9385, __map_value_compare_string_986c, __map_value_compare_string_b18e,
    __map_value_compare_string_c961, __map_value_compare_string_d562, __map_value_compare_string_dfac,
    __map_value_compare_u32_026d, __map_value_compare_u32_0f89, __map_value_compare_u32_1de1,
    __map_value_compare_u32_2521, __map_value_compare_u32_3056, __map_value_compare_u32_40a2,
    __map_value_compare_u32_450c, __map_value_compare_u32_47bc, __map_value_compare_u32_59e3,
    __map_value_compare_u32_731c, __map_value_compare_u32_767e, __map_value_compare_u32_8433,
    __map_value_compare_u32_8540, __map_value_compare_u32_88bb, __map_value_compare_u32_88e2,
    __map_value_compare_u32_a98f, __map_value_compare_u32_aa33, __map_value_compare_u32_b15f,
    __map_value_compare_u32_b776, __map_value_compare_u32_bf5c, __map_value_compare_u32_c43e,
    __map_value_compare_u32_e5ba, __map_value_compare_u32_pair_const_u32_NameMap_less,
    __map_value_compare_u32_pair_const_u32_bool_less, __map_value_compare_u32_pair_const_u32_bool_less_u32,
    __map_value_compare_u32_pair_const_u32_i32_less, __map_value_compare_u32_pair_const_u32_i32_less_u32,
    __map_value_compare_u32_pair_const_u32_string_less, __map_value_compare_u32_pair_const_u32_u32_less,
    __map_value_compare_u32_pair_const_u32_u32_less_u32, __map_value_compare_u8_pair_const_u8_u8_less,
    __map_value_compare_u8_pair_const_u8_u8_less_u8, __map_value_compare_usize_0939, __map_value_compare_usize_1003,
    __map_value_compare_usize_116c, __map_value_compare_usize_1453, __map_value_compare_usize_2412,
    __map_value_compare_usize_35e0, __map_value_compare_usize_57cc, __map_value_compare_usize_66a1,
    __map_value_compare_usize_72b6, __map_value_compare_usize_76fd, __map_value_compare_usize_842e,
    __map_value_compare_usize_8b61, __map_value_compare_usize_9af6, __map_value_compare_usize_a3ba,
    __map_value_compare_usize_a947, __map_value_compare_usize_bf4e, __map_value_compare_usize_c96a,
    __map_value_compare_usize_cbf3, __map_value_compare_usize_d03d, __map_value_compare_usize_d1f2,
    __map_value_compare_usize_d3a9, __map_value_compare_usize_dd84, __map_value_compare_usize_e4af,
    __map_value_compare_usize_e4e9, __map_value_compare_usize_e9ea, __map_value_compare_usize_eca2,
    __map_value_compare_usize_pair_const_usize_i32_less, __map_value_compare_usize_pair_const_usize_u32_less,
    __map_value_compare_void_ptr_5220, __map_value_compare_void_ptr_7be6, __map_value_compare_void_ptr_ptr_2ec4,
    __map_value_compare_void_ptr_ptr_7f4f,
};
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSet_Struct;
use crate::src::objects::source_text_module::SourceTextModule_AsyncEvaluationOrdinalCompare;

pub unsafe fn __as_transparent_const_string_aea5(
    __comp: *mut __map_value_compare_const_string_3438,
) -> *mut __map_value_compare_const_string_3438 {
    __comp
}

pub unsafe fn __as_transparent_const_string_9f99(
    __comp: *mut __map_value_compare_const_string_f21e,
) -> *mut __map_value_compare_const_string_f21e {
    __comp
}

pub unsafe fn __as_transparent_35d4(__comp: *mut __map_value_compare_fe28) -> *mut __map_value_compare_fe28 { __comp }

pub unsafe fn __as_transparent_a4b0(__comp: *mut __map_value_compare_5302) -> *mut __map_value_compare_5302 { __comp }

pub unsafe fn __as_transparent_9741(__comp: *mut __map_value_compare_c6e9) -> *mut __map_value_compare_c6e9 { __comp }

pub unsafe fn __as_transparent_43a1(
    __comp: *mut SourceTextModuleDescriptor_ModuleRequestComparer,
) -> *mut SourceTextModuleDescriptor_ModuleRequestComparer {
    __comp
}

pub unsafe fn __as_transparent_const_Block_ptr_BlockCmp_0(
    __comp: *mut LoopFinder_BlockCmp,
) -> *mut LoopFinder_BlockCmp {
    __comp
}

pub unsafe fn __as_transparent_WeakCallbackItem_const_Struct_0(
    __comp: *const OldToNewRememberedSet_Struct,
) -> *const OldToNewRememberedSet_Struct {
    __comp
}

pub unsafe fn __as_transparent_7b1d(__comp: *mut __map_value_compare_7bdf) -> *mut __map_value_compare_7bdf { __comp }

pub unsafe fn __as_transparent_AddressRegion_StartAddressLess_0(
    __comp: *mut AddressRegion_StartAddressLess,
) -> *mut AddressRegion_StartAddressLess {
    __comp
}

pub unsafe fn __as_transparent_Vector_const_u32_0fa8(
    __comp: *mut __map_value_compare_Vector_const_u32_3f02,
) -> *mut __map_value_compare_Vector_const_u32_3f02 {
    __comp
}

pub unsafe fn __as_transparent_6167(
    __comp: *mut SourceTextModule_AsyncEvaluationOrdinalCompare,
) -> *mut SourceTextModule_AsyncEvaluationOrdinalCompare {
    __comp
}

pub unsafe fn __as_transparent_Impl_ptr_c811(
    __comp: *mut __map_value_compare_Impl_ptr_dfb2,
) -> *mut __map_value_compare_Impl_ptr_dfb2 {
    __comp
}

pub unsafe fn __as_transparent_Impl_ptr_9e7f(
    __comp: *mut __map_value_compare_Impl_ptr_3c7b,
) -> *mut __map_value_compare_Impl_ptr_3c7b {
    __comp
}

pub unsafe fn __as_transparent_Impl_ptr_ImplComparator_0(
    __comp: *mut CodeAssemblerVariable_ImplComparator,
) -> *mut CodeAssemblerVariable_ImplComparator {
    __comp
}

pub unsafe fn __as_transparent_618a(__comp: *mut __map_value_compare_ae32) -> *mut __map_value_compare_ae32 { __comp }

pub unsafe fn __as_transparent_a0e2(__comp: *mut __map_value_compare_594b) -> *mut __map_value_compare_594b { __comp }

pub unsafe fn __as_transparent_474f(__comp: *mut OperandAsKeyLess) -> *mut OperandAsKeyLess { __comp }

pub unsafe fn __as_transparent_Candidate_CandidateCompare_0(
    __comp: *mut JSInliningHeuristic_CandidateCompare,
) -> *mut JSInliningHeuristic_CandidateCompare {
    __comp
}

pub unsafe fn __as_transparent_e305(__comp: *mut __map_value_compare_b63c) -> *mut __map_value_compare_b63c { __comp }

pub unsafe fn __as_transparent_e304(__comp: *mut StoreInfoCompare) -> *mut StoreInfoCompare { __comp }

pub unsafe fn __as_transparent_Capture_ptr_33de(
    __comp: *mut __map_value_compare_Capture_ptr_ab2b,
) -> *mut __map_value_compare_Capture_ptr_ab2b {
    __comp
}

pub unsafe fn __as_transparent_Capture_ptr_646c(
    __comp: *mut __map_value_compare_Capture_ptr_c936,
) -> *mut __map_value_compare_Capture_ptr_c936 {
    __comp
}

pub unsafe fn __as_transparent_Capture_ptr_b12e(
    __comp: *mut __map_value_compare_Capture_ptr_b678,
) -> *mut __map_value_compare_Capture_ptr_b678 {
    __comp
}

pub unsafe fn __as_transparent_Capture_ptr_7ea0(
    __comp: *mut __map_value_compare_Capture_ptr_1b9d,
) -> *mut __map_value_compare_Capture_ptr_1b9d {
    __comp
}

pub unsafe fn __as_transparent_u16_less_u16_0(p1: less_u16) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_const_u8_ptr_d408(
    p1: __map_value_compare_const_u8_ptr_d6f8,
) -> __map_value_compare_const_u8_ptr_f21f {
    __map_value_compare_const_u8_ptr_f21f::new()
}

pub unsafe fn __as_transparent_a01a(p1: __map_value_compare_180b) -> __map_value_compare_dde4 {
    __map_value_compare_dde4::new()
}

pub unsafe fn __as_transparent_2cc6(p1: less_const_MemoryChunk_ptr) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_void_ptr_ptr_f6d0(
    p1: __map_value_compare_void_ptr_ptr_2ec4,
) -> __map_value_compare_void_ptr_ptr_7f4f {
    __map_value_compare_void_ptr_ptr_7f4f::new()
}

pub unsafe fn __as_transparent_8de9(p1: less_HeapObjectHeader_ptr) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_f64_b8ee(
    p1: __map_value_compare_f64_pair_const_f64_u32_less_f64,
) -> __map_value_compare_f64_pair_const_f64_u32_less {
    __map_value_compare_f64_pair_const_f64_u32_less::new()
}

pub unsafe fn __as_transparent_i32_96af(p1: __map_value_compare_i32_edf9) -> __map_value_compare_i32_2fa5 {
    __map_value_compare_i32_2fa5::new()
}

pub unsafe fn __as_transparent_i32_f308(
    p1: __map_value_compare_i32_c615,
) -> __map_value_compare_i32_pair_const_i32_Segment_less {
    __map_value_compare_i32_pair_const_i32_Segment_less::new()
}

pub unsafe fn __as_transparent_i32_b38c(
    p1: __map_value_compare_i32_pair_const_i32_i32_less_i32,
) -> __map_value_compare_i32_pair_const_i32_i32_less {
    __map_value_compare_i32_pair_const_i32_i32_less::new()
}

pub unsafe fn __as_transparent_i32_c6a5(p1: __map_value_compare_i32_55cb) -> __map_value_compare_i32_8e4f {
    __map_value_compare_i32_8e4f::new()
}

pub unsafe fn __as_transparent_i32_bcc9(p1: __map_value_compare_i32_5747) -> __map_value_compare_i32_b6d2 {
    __map_value_compare_i32_b6d2::new()
}

pub unsafe fn __as_transparent_i32_5462(p1: __map_value_compare_i32_b0e4) -> __map_value_compare_i32_749e {
    __map_value_compare_i32_749e::new()
}

pub unsafe fn __as_transparent_i32_f34f(
    p1: __map_value_compare_i32_b5cc,
) -> __map_value_compare_i32_pair_const_i32_JumpInfo_less {
    __map_value_compare_i32_pair_const_i32_JumpInfo_less::new()
}

pub unsafe fn __as_transparent_i32_7a2c(p1: __map_value_compare_i32_658e) -> __map_value_compare_i32_2bbf {
    __map_value_compare_i32_2bbf::new()
}

pub unsafe fn __as_transparent_i32_d7ed(p1: __map_value_compare_i32_de4e) -> __map_value_compare_i32_9473 {
    __map_value_compare_i32_9473::new()
}

pub unsafe fn __as_transparent_i32_3ea5(p1: __map_value_compare_i32_d0bc) -> __map_value_compare_i32_74e2 {
    __map_value_compare_i32_74e2::new()
}

pub unsafe fn __as_transparent_i32_1963(p1: __map_value_compare_i32_5495) -> __map_value_compare_i32_b76b {
    __map_value_compare_i32_b76b::new()
}

pub unsafe fn __as_transparent_i32_a353(p1: __map_value_compare_i32_0ead) -> __map_value_compare_i32_984d {
    __map_value_compare_i32_984d::new()
}

pub unsafe fn __as_transparent_i32_c00a(p1: __map_value_compare_i32_44ca) -> __map_value_compare_i32_580c {
    __map_value_compare_i32_580c::new()
}

pub unsafe fn __as_transparent_i32_f36f(p1: __map_value_compare_i32_5f2c) -> __map_value_compare_i32_72c5 {
    __map_value_compare_i32_72c5::new()
}

pub unsafe fn __as_transparent_i32_fd2f(p1: __map_value_compare_i32_7ed2) -> __map_value_compare_i32_a15e {
    __map_value_compare_i32_a15e::new()
}

pub unsafe fn __as_transparent_i32_8735(p1: __map_value_compare_i32_7e34) -> __map_value_compare_i32_b74a {
    __map_value_compare_i32_b74a::new()
}

pub unsafe fn __as_transparent_i32_3bc2(p1: __map_value_compare_i32_241a) -> __map_value_compare_i32_226a {
    __map_value_compare_i32_226a::new()
}

pub unsafe fn __as_transparent_i32_ad68(p1: __map_value_compare_i32_9227) -> __map_value_compare_i32_d844 {
    __map_value_compare_i32_d844::new()
}

pub unsafe fn __as_transparent_i32_978a(p1: __map_value_compare_i32_d5c7) -> __map_value_compare_i32_ff67 {
    __map_value_compare_i32_ff67::new()
}

pub unsafe fn __as_transparent_i32_less_i32_0(p1: less_i32) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_isize_3367(p1: __map_value_compare_isize_5038) -> __map_value_compare_isize_84b0 {
    __map_value_compare_isize_84b0::new()
}

pub unsafe fn __as_transparent_isize_a241(p1: __map_value_compare_isize_f214) -> __map_value_compare_isize_3fd1 {
    __map_value_compare_isize_3fd1::new()
}

pub unsafe fn __as_transparent_b3aa(p1: __map_value_compare_ddad) -> __map_value_compare_2142 {
    __map_value_compare_2142::new()
}

pub unsafe fn __as_transparent_f33f(p1: __map_value_compare_f779) -> __map_value_compare_3043 {
    __map_value_compare_3043::new()
}

pub unsafe fn __as_transparent_pair_isize_isize_9812(
    p1: __map_value_compare_pair_isize_isize_a178,
) -> __map_value_compare_pair_isize_isize_db8e {
    __map_value_compare_pair_isize_isize_db8e::new()
}

pub unsafe fn __as_transparent_pair_usize_usize_5b4a(
    p1: __map_value_compare_pair_usize_usize_4e11,
) -> __map_value_compare_pair_usize_usize_9346 {
    __map_value_compare_pair_usize_usize_9346::new()
}

pub unsafe fn __as_transparent_pair_usize_usize_712c(
    p1: __map_value_compare_pair_usize_usize_002d,
) -> __map_value_compare_pair_usize_usize_0008 {
    __map_value_compare_pair_usize_usize_0008::new()
}

pub unsafe fn __as_transparent_2254(p1: __map_value_compare_aca3) -> __map_value_compare_eac0 {
    __map_value_compare_eac0::new()
}

pub unsafe fn __as_transparent_d8f1(p1: __map_value_compare_4dad) -> __map_value_compare_e873 {
    __map_value_compare_e873::new()
}

pub unsafe fn __as_transparent_977b(p1: less_shared_ptr_NativeModule) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_string_5df2(p1: __map_value_compare_string_986c) -> __map_value_compare_string_b18e {
    __map_value_compare_string_b18e::new()
}

pub unsafe fn __as_transparent_string_5c04(p1: __map_value_compare_string_a718) -> __map_value_compare_string_d2b3 {
    __map_value_compare_string_d2b3::__Cr_new_05219()
}

pub unsafe fn __as_transparent_string_1213(p1: __map_value_compare_string_c961) -> __map_value_compare_string_1227 {
    __map_value_compare_string_1227::new()
}

pub unsafe fn __as_transparent_string_7b96(p1: __map_value_compare_string_d562) -> __map_value_compare_string_627b {
    __map_value_compare_string_627b::new()
}

pub unsafe fn __as_transparent_string_f830(p1: __map_value_compare_string_7a73) -> __map_value_compare_string_19b6 {
    __map_value_compare_string_19b6::new()
}

pub unsafe fn __as_transparent_string_fb96(p1: __map_value_compare_string_5332) -> __map_value_compare_string_2888 {
    __map_value_compare_string_2888::__Cr_new_f139f()
}

pub unsafe fn __as_transparent_string_7125(p1: __map_value_compare_string_8e92) -> __map_value_compare_string_9385 {
    __map_value_compare_string_9385::new()
}

pub unsafe fn __as_transparent_string_11b0(p1: __map_value_compare_string_58b3) -> __map_value_compare_string_dfac {
    __map_value_compare_string_dfac::new()
}

pub unsafe fn __as_transparent_string_less_string_0(p1: less_string) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_string_view_less_string_view_0(p1: less_string_view) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_9111(p1: __map_value_compare_dbf7) -> __map_value_compare_a8c2 {
    __map_value_compare_a8c2::new()
}

pub unsafe fn __as_transparent_4620(p1: less_tuple_ValueNode_ptr_i32) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_u8_c332(
    p1: __map_value_compare_u8_pair_const_u8_u8_less_u8,
) -> __map_value_compare_u8_pair_const_u8_u8_less {
    __map_value_compare_u8_pair_const_u8_u8_less::new()
}

pub unsafe fn __as_transparent_u32_f46c(
    p1: __map_value_compare_u32_pair_const_u32_bool_less_u32,
) -> __map_value_compare_u32_pair_const_u32_bool_less {
    __map_value_compare_u32_pair_const_u32_bool_less::new()
}

pub unsafe fn __as_transparent_u32_3b18(
    p1: __map_value_compare_u32_pair_const_u32_i32_less_u32,
) -> __map_value_compare_u32_pair_const_u32_i32_less {
    __map_value_compare_u32_pair_const_u32_i32_less::new()
}

pub unsafe fn __as_transparent_u32_6607(
    p1: __map_value_compare_u32_2521,
) -> __map_value_compare_u32_pair_const_u32_string_less {
    __map_value_compare_u32_pair_const_u32_string_less::new()
}

pub unsafe fn __as_transparent_u32_7b77(p1: __map_value_compare_u32_731c) -> __map_value_compare_u32_8433 {
    __map_value_compare_u32_8433::new()
}

pub unsafe fn __as_transparent_u32_2f5f(p1: __map_value_compare_u32_88bb) -> __map_value_compare_u32_b776 {
    __map_value_compare_u32_b776::new()
}

pub unsafe fn __as_transparent_u32_86ef(p1: __map_value_compare_u32_88e2) -> __map_value_compare_u32_c43e {
    __map_value_compare_u32_c43e::new()
}

pub unsafe fn __as_transparent_u32_f137(
    p1: __map_value_compare_u32_pair_const_u32_u32_less_u32,
) -> __map_value_compare_u32_pair_const_u32_u32_less {
    __map_value_compare_u32_pair_const_u32_u32_less::new()
}

pub unsafe fn __as_transparent_u32_17b6(p1: __map_value_compare_u32_026d) -> __map_value_compare_u32_59e3 {
    __map_value_compare_u32_59e3::new()
}

pub unsafe fn __as_transparent_u32_13da(p1: __map_value_compare_u32_450c) -> __map_value_compare_u32_e5ba {
    __map_value_compare_u32_e5ba::new()
}

pub unsafe fn __as_transparent_u32_e059(p1: __map_value_compare_u32_3056) -> __map_value_compare_u32_47bc {
    __map_value_compare_u32_47bc::new()
}

pub unsafe fn __as_transparent_u32_6964(p1: __map_value_compare_u32_aa33) -> __map_value_compare_u32_bf5c {
    __map_value_compare_u32_bf5c::new()
}

pub unsafe fn __as_transparent_u32_69e9(p1: __map_value_compare_u32_767e) -> __map_value_compare_u32_1de1 {
    __map_value_compare_u32_1de1::new()
}

pub unsafe fn __as_transparent_u32_cf55(
    p1: __map_value_compare_u32_b15f,
) -> __map_value_compare_u32_pair_const_u32_NameMap_less {
    __map_value_compare_u32_pair_const_u32_NameMap_less::new()
}

pub unsafe fn __as_transparent_u32_aaca(p1: __map_value_compare_u32_8540) -> __map_value_compare_u32_a98f {
    __map_value_compare_u32_a98f::new()
}

pub unsafe fn __as_transparent_u32_1828(p1: __map_value_compare_u32_0f89) -> __map_value_compare_u32_40a2 {
    __map_value_compare_u32_40a2::new()
}

pub unsafe fn __as_transparent_u32_less_u32_0(p1: less_u32) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_usize_0f9c(
    p1: __map_value_compare_usize_76fd,
) -> __map_value_compare_usize_pair_const_usize_i32_less {
    __map_value_compare_usize_pair_const_usize_i32_less::new()
}

pub unsafe fn __as_transparent_usize_1bcc(p1: __map_value_compare_usize_a3ba) -> __map_value_compare_usize_8b61 {
    __map_value_compare_usize_8b61::new()
}

pub unsafe fn __as_transparent_usize_23f0(p1: __map_value_compare_usize_1003) -> __map_value_compare_usize_842e {
    __map_value_compare_usize_842e::new()
}

pub unsafe fn __as_transparent_usize_4372(p1: __map_value_compare_usize_cbf3) -> __map_value_compare_usize_d1f2 {
    __map_value_compare_usize_d1f2::new()
}

pub unsafe fn __as_transparent_usize_5012(
    p1: __map_value_compare_usize_e4e9,
) -> __map_value_compare_usize_pair_const_usize_u32_less {
    __map_value_compare_usize_pair_const_usize_u32_less::new()
}

pub unsafe fn __as_transparent_usize_95dd(p1: __map_value_compare_usize_c96a) -> __map_value_compare_usize_2412 {
    __map_value_compare_usize_2412::new()
}

pub unsafe fn __as_transparent_usize_4527(p1: __map_value_compare_usize_1453) -> __map_value_compare_usize_35e0 {
    __map_value_compare_usize_35e0::new()
}

pub unsafe fn __as_transparent_usize_c024(p1: __map_value_compare_usize_e9ea) -> __map_value_compare_usize_0939 {
    __map_value_compare_usize_0939::new()
}

pub unsafe fn __as_transparent_usize_668b(p1: __map_value_compare_usize_a947) -> __map_value_compare_usize_116c {
    __map_value_compare_usize_116c::new()
}

pub unsafe fn __as_transparent_usize_9fe4(p1: __map_value_compare_usize_9af6) -> __map_value_compare_usize_bf4e {
    __map_value_compare_usize_bf4e::new()
}

pub unsafe fn __as_transparent_usize_2c94(p1: __map_value_compare_usize_d3a9) -> __map_value_compare_usize_72b6 {
    __map_value_compare_usize_72b6::new()
}

pub unsafe fn __as_transparent_usize_209b(p1: __map_value_compare_usize_d03d) -> __map_value_compare_usize_66a1 {
    __map_value_compare_usize_66a1::new()
}

pub unsafe fn __as_transparent_usize_70db(p1: __map_value_compare_usize_57cc) -> __map_value_compare_usize_e4af {
    __map_value_compare_usize_e4af::new()
}

pub unsafe fn __as_transparent_usize_9831(p1: __map_value_compare_usize_dd84) -> __map_value_compare_usize_eca2 {
    __map_value_compare_usize_eca2::new()
}

pub unsafe fn __as_transparent_usize_less_usize_0(p1: less_usize) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_Isolate_ptr_08e8(
    p1: __map_value_compare_Isolate_ptr_2429,
) -> __map_value_compare_Isolate_ptr_9118 {
    __map_value_compare_Isolate_ptr_9118::new()
}

pub unsafe fn __as_transparent_Isolate_ptr_2efd(
    p1: __map_value_compare_Isolate_ptr_3ead,
) -> __map_value_compare_Isolate_ptr_6182 {
    __map_value_compare_Isolate_ptr_6182::new()
}

pub unsafe fn __as_transparent_Builtin_less_Builtin_0(p1: less_Builtin) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_ElementsKind_less_ElementsKind_0(p1: less_ElementsKind) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_Isolate_ptr_6956(
    p1: __map_value_compare_Isolate_ptr_6a27,
) -> __map_value_compare_Isolate_ptr_ebe2 {
    __map_value_compare_Isolate_ptr_ebe2::new()
}

pub unsafe fn __as_transparent_Label_ptr_818a(
    p1: __map_value_compare_Label_ptr_2af6,
) -> __map_value_compare_Label_ptr_f92a {
    __map_value_compare_Label_ptr_f92a::new()
}

pub unsafe fn __as_transparent_RootIndex_60b7(
    p1: __map_value_compare_RootIndex_b159,
) -> __map_value_compare_RootIndex_32e9 {
    __map_value_compare_RootIndex_32e9::new()
}

pub unsafe fn __Cr___as_transparent_Segment_less_Segment_0_less_Segment_ref_47_57565(
    p1: __Cr_less_Segment_1d5d8,
) -> less {
    rt::zeroed!(less)
}

pub unsafe fn __Cr___as_transparent_Segment_less_Segment_0_less_Segment_ref_47_6db0f(
    p1: __Cr_less_Segment_8b330,
) -> less {
    rt::zeroed!(less)
}

pub unsafe fn __Cr___as_transparent_Segment_less_Segment_0_less_Segment_ref_47_d5839(
    p1: __Cr_less_Segment_c03fa,
) -> less {
    rt::zeroed!(less)
}

pub unsafe fn __Cr___as_transparent_Segment_less_Segment_0_less_Segment_ref_47_53a1d(
    p1: __Cr_less_Segment_18351,
) -> less {
    rt::zeroed!(less)
}

pub unsafe fn __as_transparent_cdba(p1: less_Tagged_AccessorPair) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_Tagged_Smi_d7f6(
    p1: __map_value_compare_Tagged_Smi_21f5,
) -> __map_value_compare_Tagged_Smi_b8ab {
    __map_value_compare_Tagged_Smi_b8ab::new()
}

pub unsafe fn __as_transparent_Variable_ptr_less_Variable_ptr_0(p1: less_Variable_ptr) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_Zone_ptr_15ed(
    p1: __map_value_compare_Zone_ptr_a736,
) -> __map_value_compare_Zone_ptr_238a {
    __map_value_compare_Zone_ptr_238a::new()
}

pub unsafe fn __as_transparent_ZoneObject_ptr_37b1(
    p1: __map_value_compare_ZoneObject_ptr_b853,
) -> __map_value_compare_ZoneObject_ptr_80f5 {
    __map_value_compare_ZoneObject_ptr_80f5::new()
}

pub unsafe fn __as_transparent_MoveKey_8c76(p1: __map_value_compare_MoveKey_ac94) -> __map_value_compare_MoveKey_a93b {
    __map_value_compare_MoveKey_a93b::new()
}

pub unsafe fn __as_transparent_MoveKey_8af7(p1: __map_value_compare_MoveKey_4318) -> __map_value_compare_MoveKey_1410 {
    __map_value_compare_MoveKey_1410::new()
}

pub unsafe fn __as_transparent_BasicBlock_ptr_3ce6(
    p1: __map_value_compare_BasicBlock_ptr_b605,
) -> __map_value_compare_BasicBlock_ptr_5259 {
    __map_value_compare_BasicBlock_ptr_5259::new()
}

pub unsafe fn __as_transparent_HeapObjectRef_2ed9(
    p1: __map_value_compare_HeapObjectRef_6d76,
) -> __map_value_compare_HeapObjectRef_d714 {
    __map_value_compare_HeapObjectRef_d714::new()
}

pub unsafe fn __as_transparent_HeapObjectRef_e1d7(
    p1: __map_value_compare_HeapObjectRef_5529,
) -> __map_value_compare_HeapObjectRef_29c2 {
    __map_value_compare_HeapObjectRef_29c2::new()
}

pub unsafe fn __as_transparent_25b5(p1: __map_value_compare_99d8) -> __map_value_compare_8202 {
    __map_value_compare_8202::new()
}

pub unsafe fn __as_transparent_MapRef_7e9e(p1: __map_value_compare_MapRef_69f3) -> __map_value_compare_MapRef_5314 {
    __map_value_compare_MapRef_5314::new()
}

pub unsafe fn __as_transparent_Node_ptr_1a26(
    p1: __map_value_compare_Node_ptr_6984,
) -> __map_value_compare_Node_ptr_79f7 {
    __map_value_compare_Node_ptr_79f7::new()
}

pub unsafe fn __as_transparent_Node_ptr_deb1(
    p1: __map_value_compare_Node_ptr_aeb9,
) -> __map_value_compare_Node_ptr_4544 {
    __map_value_compare_Node_ptr_4544::new()
}

pub unsafe fn __as_transparent_Node_ptr_2be1(
    p1: __map_value_compare_Node_ptr_5407,
) -> __map_value_compare_Node_ptr_c2bd {
    __map_value_compare_Node_ptr_c2bd::new()
}

pub unsafe fn __as_transparent_Node_ptr_e578(
    p1: __map_value_compare_Node_ptr_300a,
) -> __map_value_compare_Node_ptr_8d02 {
    __map_value_compare_Node_ptr_8d02::new()
}

pub unsafe fn __as_transparent_Node_ptr_1720(
    p1: __map_value_compare_Node_ptr_fd35,
) -> __map_value_compare_Node_ptr_1fb5 {
    __map_value_compare_Node_ptr_1fb5::new()
}

pub unsafe fn __as_transparent_Node_ptr_c5cf(
    p1: __map_value_compare_Node_ptr_68d1,
) -> __map_value_compare_Node_ptr_c868 {
    __map_value_compare_Node_ptr_c868::new()
}

pub unsafe fn __as_transparent_Node_ptr_less_Node_ptr_0(p1: less_Node_ptr) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_RpoNumber_5086(
    p1: __map_value_compare_RpoNumber_24e5,
) -> __map_value_compare_RpoNumber_f203 {
    __map_value_compare_RpoNumber_f203::new()
}

pub unsafe fn __as_transparent_RpoNumber_d5b9(
    p1: __map_value_compare_RpoNumber_ca10,
) -> __map_value_compare_RpoNumber_9b9c {
    __map_value_compare_RpoNumber_9b9c::new()
}

pub unsafe fn __as_transparent_RpoNumber_less_RpoNumber_0(p1: less_RpoNumber) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_b301(p1: __map_value_compare_5165) -> __map_value_compare_4410 {
    __map_value_compare_4410::new()
}

pub unsafe fn __as_transparent_b167(p1: __map_value_compare_10ec) -> __map_value_compare_c40b {
    __map_value_compare_c40b::new()
}

pub unsafe fn __as_transparent_b022(p1: __map_value_compare_efad) -> __map_value_compare_f607 {
    __map_value_compare_f607::new()
}

pub unsafe fn __as_transparent_Variable_c58f(
    p1: __map_value_compare_Variable_b6d2,
) -> __map_value_compare_Variable_76ac {
    __map_value_compare_Variable_76ac::new()
}

pub unsafe fn __as_transparent_OpIndex_3950(p1: __map_value_compare_OpIndex_cade) -> __map_value_compare_OpIndex_756b {
    __map_value_compare_OpIndex_756b::new()
}

pub unsafe fn __as_transparent_OpIndex_86b4(p1: __map_value_compare_OpIndex_569c) -> __map_value_compare_OpIndex_3734 {
    __map_value_compare_OpIndex_3734::new()
}

pub unsafe fn __as_transparent_OpIndex_e723(p1: __map_value_compare_OpIndex_c9b7) -> __map_value_compare_OpIndex_166f {
    __map_value_compare_OpIndex_166f::new()
}

pub unsafe fn __as_transparent_OpIndex_less_OpIndex_0(p1: less_OpIndex) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_BasicBlock_ptr_9ef6(p1: __Cr_less_BasicBlock_ptr_adf9e) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_d609(p1: __map_value_compare_1a96) -> __map_value_compare_c8df {
    __map_value_compare_c8df::new()
}

pub unsafe fn __as_transparent_3eae(p1: less_InlinedAllocation_ptr) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_PropertyKey_less_PropertyKey_0(p1: less_PropertyKey) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_ValueNode_ptr_116e(
    p1: __map_value_compare_ValueNode_ptr_88fe,
) -> __map_value_compare_ValueNode_ptr_cfce {
    __map_value_compare_ValueNode_ptr_cfce::new()
}

pub unsafe fn __as_transparent_ValueNode_ptr_c8a0(
    p1: __map_value_compare_ValueNode_ptr_e8f6,
) -> __map_value_compare_ValueNode_ptr_6497 {
    __map_value_compare_ValueNode_ptr_6497::new()
}

pub unsafe fn __as_transparent_ValueNode_ptr_e37f(
    p1: __map_value_compare_ValueNode_ptr_265f,
) -> __map_value_compare_ValueNode_ptr_83e5 {
    __map_value_compare_ValueNode_ptr_83e5::new()
}

pub unsafe fn __as_transparent_ValueNode_ptr_e912(p1: less_ValueNode_ptr) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_Key_e89e(p1: __map_value_compare_Key_1ffc) -> __map_value_compare_Key_c004 {
    __map_value_compare_Key_c004::new()
}

pub unsafe fn __as_transparent_String16_1525(
    p1: __map_value_compare_String16_d590,
) -> __map_value_compare_String16_25e0 {
    __map_value_compare_String16_25e0::new()
}

pub unsafe fn __as_transparent_String16_1ad3(
    p1: __map_value_compare_String16_b11b,
) -> __map_value_compare_String16_bcbc {
    __map_value_compare_String16_bcbc::new()
}

pub unsafe fn __as_transparent_String16_57e5(
    p1: __map_value_compare_String16_d1f7,
) -> __map_value_compare_String16_1171 {
    __map_value_compare_String16_1171::new()
}

pub unsafe fn __as_transparent_String16_less_String16_0(p1: less_String16) -> less { rt::zeroed!(less) }

pub unsafe fn __as_transparent_void_ptr_1fdf(
    p1: __map_value_compare_void_ptr_7be6,
) -> __map_value_compare_void_ptr_5220 {
    __map_value_compare_void_ptr_5220::new()
}

pub unsafe fn __as_transparent_void_ptr_less_void_ptr_0(p1: less_void_ptr) -> less { rt::zeroed!(less) }
