// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/operations.h

use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_callbacks::CrashKeyId;
use crate::include::v8_isolate::{Isolate, Isolate_UseCounterFeature};
use crate::include::v8_local_handle::Local_SharedArrayBuffer;
use crate::lib::__functional::operations::{equal_to, less, less_i32};
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8, string};
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::{FastTypeIdType, op_eq};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::{
    TNode_Context, TNode_HeapObject, TNode_IntPtrT, TNode_Object, TNode_Uint32T, TNode_Word32T,
};
use crate::src::common::globals::InlineCacheState;
use crate::src::compiler::machine_operator::{StoreRepresentation, op_eq_StoreRepresentation};
use crate::src::compiler::node::Node;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::simplified_operator::{FieldAccess, NumberOperationHint};
use crate::src::copies::lib::__functional::operations::{equal_to_i32, less_OpIndex};
use crate::src::handles::handles::{DirectHandle_HeapObject, Handle_HeapObject};
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::script::Script_Type;
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
use crate::src::tasks::cancelable_task::TryAbortResult;
use crate::src::wasm::value_type::CanonicalTypeIndex;
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterState_Key;
use crate::test_::unittests::copies::lib::__utility::pair::{op_eq_71ed, pair_const_UseCounterFeature_i32};
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::test_::unittests::wasm::run_wasm_simd_unittest::ShuffleKey;
use crate::test_::unittests::wasm::streaming_compilation_unittest::MockPlatform_MockJobHandle;
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable};
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    DictionaryEntry_string, DictionaryEntry_vector_i32, DictionaryEntry_vector_u16, DictionaryEntry_vector_u8,
    op_eq_string, op_eq_vector_i32, op_eq_vector_u16, op_eq_vector_u8,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct plus_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct plus_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct plus_u16 {
    pub _empty: u8,
}

impl plus_f64 {
    #[inline]
    pub unsafe fn call(self, __x: f64, __y: f64) -> f64 { __x + __y }
}

impl plus_u32 {
    #[inline]
    pub unsafe fn call(self, __x: u32, __y: u32) -> u32 { __x.wrapping_add(__y) }
}

impl plus_u16 {
    #[inline]
    pub unsafe fn call(self, __x: u16, __y: u16) -> u16 { __x.wrapping_add(__y) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct minus_f64 {
    pub _empty: u8,
}

impl minus_f64 {
    #[inline]
    pub unsafe fn call(self, __x: f64, __y: f64) -> f64 { __x - __y }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct multiplies_f64 {
    pub _empty: u8,
}

impl multiplies_f64 {
    #[inline]
    pub unsafe fn call(self, __x: f64, __y: f64) -> f64 { __x * __y }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_FastTypeIdType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_const_HeapEntry_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_f32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_DictionaryEntry_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_DictionaryEntry_vector_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_DictionaryEntry_vector_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_DictionaryEntry_vector_u16 {
    pub _empty: u8,
}

impl equal_to_i32 {
    #[inline]
    pub unsafe fn __Cr_op_assign_equal_to_i32_ref_0fc24(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_i64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_i16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_u64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_SnapshotScopeId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_InlineCacheState {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_Type {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_NodeType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_equal_to_MockJobHandle_ptr_adb94 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_equal_to_MockJobHandle_ptr_e8a19 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_CanonicalTypeIndex {
    pub _empty: u8,
}

impl equal_to_FastTypeIdType {
    #[inline]
    pub unsafe fn call(self, __x: FastTypeIdType, __y: FastTypeIdType) -> bool { op_eq(__x, __y) }
}

impl equal_to_const_HeapEntry_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *const HeapEntry, __y: *const HeapEntry) -> bool { __x == __y }
}

impl equal_to_f64 {
    #[inline]
    pub unsafe fn call(self, __x: f64, __y: f64) -> bool { __x == __y }
}

impl equal_to_f32 {
    #[inline]
    pub unsafe fn call(self, __x: f32, __y: f32) -> bool { __x == __y }
}

impl equal_to_DictionaryEntry_string {
    #[inline]
    pub unsafe fn call(self, __x: *const DictionaryEntry_string, __y: *const DictionaryEntry_string) -> bool {
        op_eq_string(__x, __y)
    }
}

impl equal_to_DictionaryEntry_vector_i32 {
    #[inline]
    pub unsafe fn call(self, __x: *const DictionaryEntry_vector_i32, __y: *const DictionaryEntry_vector_i32) -> bool {
        op_eq_vector_i32(__x, __y)
    }
}

impl equal_to_DictionaryEntry_vector_u8 {
    #[inline]
    pub unsafe fn call(self, __x: *const DictionaryEntry_vector_u8, __y: *const DictionaryEntry_vector_u8) -> bool {
        op_eq_vector_u8(__x, __y)
    }
}

impl equal_to_DictionaryEntry_vector_u16 {
    #[inline]
    pub unsafe fn call(self, __x: *const DictionaryEntry_vector_u16, __y: *const DictionaryEntry_vector_u16) -> bool {
        op_eq_vector_u16(__x, __y)
    }
}

impl equal_to_i64 {
    #[inline]
    pub unsafe fn call(self, __x: i64, __y: i64) -> bool { __x == __y }
}

impl equal_to_i16 {
    #[inline]
    pub unsafe fn call(self, __x: i16, __y: i16) -> bool { __x == __y }
}

impl equal_to_i8 {
    #[inline]
    pub unsafe fn call(self, __x: i8, __y: i8) -> bool { __x == __y }
}

impl equal_to_u8 {
    #[inline]
    pub unsafe fn call(self, __x: u8, __y: u8) -> bool { __x == __y }
}

impl equal_to_u64 {
    #[inline]
    pub unsafe fn call(self, __x: u64, __y: u64) -> bool { __x == __y }
}

impl equal_to_u16 {
    #[inline]
    pub unsafe fn call(self, __x: u16, __y: u16) -> bool { __x == __y }
}

impl equal_to_SnapshotScopeId {
    #[inline]
    pub unsafe fn call(self, __x: SnapshotScopeId, __y: SnapshotScopeId) -> bool { __x.op_eq(__y) }
}

impl equal_to_InlineCacheState {
    #[inline]
    pub unsafe fn call(self, __x: InlineCacheState, __y: InlineCacheState) -> bool { __x == __y }
}

impl equal_to_Type {
    #[inline]
    pub unsafe fn call(self, __x: Script_Type, __y: Script_Type) -> bool { __x == __y }
}

impl equal_to_NodeType {
    #[inline]
    pub unsafe fn call(self, __x: NodeType, __y: NodeType) -> bool { __x == __y }
}

impl __Cr_equal_to_MockJobHandle_ptr_e8a19 {
    #[inline]
    pub unsafe fn call(self, __x: *mut MockPlatform_MockJobHandle, __y: *mut MockPlatform_MockJobHandle) -> bool {
        __x == __y
    }
}

impl __Cr_equal_to_MockJobHandle_ptr_adb94 {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *mut crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockJobHandle,
        __y: *mut crate::test_::unittests::wasm::wasm_metrics_unittest::MockPlatform_MockJobHandle,
    ) -> bool {
        __x == __y
    }
}

impl equal_to_CanonicalTypeIndex {
    #[inline]
    pub unsafe fn call(self, __x: CanonicalTypeIndex, __y: CanonicalTypeIndex) -> bool { __x.op_eq(__y) }
}

impl equal_to {
    #[inline]
    pub unsafe fn call_acd8(self, __t: EmbedderStackState, __u: EmbedderStackState) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_f64_ref_f64_ref(self, __t: f64, __u: f64) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_f32_ref_f32_ref(self, __t: f32, __u: f32) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_i32_ref_i32_ref(self, __t: i32, __u: i32) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_isize_ref_isize_ref(self, __t: isize, __u: isize) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_5bf1(
        self,
        __t: pair_const_UseCounterFeature_i32,
        __u: pair_const_UseCounterFeature_i32,
    ) -> bool {
        op_eq_71ed(__t, __u)
    }

    #[inline]
    pub unsafe fn call_string_ref_i8_ptr_ref(self, __t: *const string, __u: *const i8) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8(__t, __u)
    }

    #[inline]
    pub unsafe fn call_u8_ref_u8_ref(self, __t: u8, __u: u8) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_u32_ref_u32_ref(self, __t: u32, __u: u32) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_usize_ref_u32_ref(self, __t: usize, __u: u32) -> bool { __t == __u as usize }

    #[inline]
    pub unsafe fn call_usize_ref_usize_ref(self, __t: usize, __u: usize) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_u16_ref_u16_ref(self, __t: u16, __u: u16) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_09a2(self, __t: *const Local_SharedArrayBuffer, __u: *const Local_SharedArrayBuffer) -> bool {
        Local_SharedArrayBuffer::op_eq_SharedArrayBuffer(__t, __u)
    }

    #[inline]
    pub unsafe fn call_b08e(self, __t: ExternalReference, __u: ExternalReference) -> bool {
        crate::src::codegen::external_reference::op_eq(__t, __u)
    }

    #[inline]
    pub unsafe fn call_73fe(self, __t: Handle_HeapObject, __u: Handle_HeapObject) -> bool {
        crate::test_::unittests::compiler::node_test_utils::op_eq(
            &DirectHandle_HeapObject::new_HeapObject(__t),
            &DirectHandle_HeapObject::new_HeapObject(__u),
        )
    }

    #[inline]
    pub unsafe fn call_c377(self, __t: MachineRepresentation, __u: MachineRepresentation) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_MachineType_ref_MachineType_ref(self, __t: MachineType, __u: MachineType) -> bool {
        __t.op_eq(__u)
    }

    #[inline]
    pub unsafe fn call_d63f(self, __t: TryAbortResult, __u: TryAbortResult) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_FieldAccess_ref_FieldAccess_ref(self, __t: *const FieldAccess, __u: *const FieldAccess) -> bool {
        crate::src::compiler::simplified_operator::op_eq(__t, __u)
    }

    #[inline]
    pub unsafe fn call_f39e(self, __t: NumberOperationHint, __u: NumberOperationHint) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_8a87(self, __t: StoreRepresentation, __u: StoreRepresentation) -> bool {
        op_eq_StoreRepresentation(__t, __u)
    }

    #[inline]
    pub unsafe fn call_Isolate_ptr_ref_Isolate_ptr_ref(self, __t: *mut Isolate, __u: *mut Isolate) -> bool {
        __t == __u
    }

    #[inline]
    pub unsafe fn call_951c(self, __t: *mut BasicBlock, __u: *mut BasicBlock) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_Node_ptr_ref_mutrtcvoid_ref(self, __t: *mut Node, __u: *const *mut rt::c_void) -> bool {
        __t.is_null()
    }

    #[inline]
    pub unsafe fn call_Node_ptr_ref_TNode_Context_ref(self, __t: *mut Node, __u: TNode_Context) -> bool {
        __t == __u.to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_Node_ptr_ref_d0bc(self, __t: *mut Node, __u: TNode_HeapObject) -> bool {
        __t == __u.to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_Node_ptr_ref_TNode_IntPtrT_ref(self, __t: *mut Node, __u: TNode_IntPtrT) -> bool {
        __t == __u.to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_Node_ptr_ref_TNode_Object_ref(self, __t: *mut Node, __u: TNode_Object) -> bool {
        __t == __u.to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_Node_ptr_ref_TNode_Uint32T_ref(self, __t: *mut Node, __u: TNode_Uint32T) -> bool {
        __t == __u.to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_Node_ptr_ref_TNode_Word32T_ref(self, __t: *mut Node, __u: TNode_Word32T) -> bool {
        __t == __u.to_Node_ptr()
    }

    #[inline]
    pub unsafe fn call_Node_ptr_ref_Node_ptr_ref(self, __t: *mut Node, __u: *mut Node) -> bool { __t == __u }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_const_CopyAssignable_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_const_MoveAssignable_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_const_NotAssignable_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_BasePage_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_f32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_i64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_i16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_u64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_CrashKeyId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_UseCounterFeature {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_MachineRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_NormalPage_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_Key {
    pub _empty: u8,
}

impl less_OpIndex {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_Node_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_ShuffleKey {
    pub _empty: u8,
}

impl less_i32 {
    #[inline]
    pub unsafe fn __Cr_call_i32_ref_i32_ref_const_d4e36(self, __x: i32, __y: i32) -> bool { __x < __y }
}

impl less_CrashKeyId {
    #[inline]
    pub unsafe fn call(self, __x: CrashKeyId, __y: CrashKeyId) -> bool { __x < __y }
}

impl less_MachineRepresentation {
    #[inline]
    pub unsafe fn call(self, __x: MachineRepresentation, __y: MachineRepresentation) -> bool { __x < __y }
}

impl crate::src::copies::lib::__functional::operations::less_Node_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut Node, __y: *mut Node) -> bool { __x < __y }
}

impl less_Node_ptr {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *mut crate::src::regexp::regexp_nodes::Node,
        __y: *mut crate::src::regexp::regexp_nodes::Node,
    ) -> bool {
        __x < __y
    }
}

impl less_ShuffleKey {
    #[inline]
    pub unsafe fn call(self, __x: ShuffleKey, __y: ShuffleKey) -> bool { (__x as i32) < __y as i32 }
}

impl less {
    #[inline]
    pub unsafe fn call_e69d(self, __t: Isolate_UseCounterFeature, __u: Isolate_UseCounterFeature) -> bool {
        (__t as i32) < __u as i32
    }

    #[inline]
    pub unsafe fn call_68ef(self, __t: *const CopyAssignable, __u: *const CopyAssignable) -> bool { __t < __u }

    #[inline]
    pub unsafe fn call_71c0(self, __t: MachineRepresentation, __u: MachineRepresentation) -> bool { __t < __u }

    #[inline]
    pub unsafe fn call_1c68(self, __t: *const MoveAssignable, __u: *const MoveAssignable) -> bool { __t < __u }

    #[inline]
    pub unsafe fn call_bfe8(self, __t: *const NotAssignable, __u: *const NotAssignable) -> bool { __t < __u }

    #[inline]
    pub unsafe fn __Cr_call_Key_ref_Key_ref_Key_ref_Key_ref_const_374_4fb3e(
        self,
        __t: InterpreterState_Key,
        __u: InterpreterState_Key,
    ) -> bool {
        __t.op_lt(__u)
    }

    #[inline]
    pub unsafe fn call_ShuffleKey_ref_ShuffleKey_ref(self, __t: ShuffleKey, __u: ShuffleKey) -> bool {
        (__t as i32) < __u as i32
    }

    #[inline]
    pub unsafe fn call_BasePage_ptr_ref_1cf7(self, __t: *mut BasePage, __u: *mut BasePage) -> bool { __t < __u }

    #[inline]
    pub unsafe fn call_3ae9(self, __t: *mut NormalPage, __u: *mut NormalPage) -> bool { __t < __u }

    #[inline]
    pub unsafe fn __Cr_call_Node_ptr_ref_Node_ptr_ref_Node_ptr_ref_Node_ptr_ref_const_374_f751f(
        self,
        __t: *mut crate::src::regexp::regexp_nodes::Node,
        __u: *mut crate::src::regexp::regexp_nodes::Node,
    ) -> bool {
        __t < __u
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_equal_f64 {
    pub _empty: u8,
}

impl less_equal_f64 {
    #[inline]
    pub unsafe fn call(self, __x: f64, __y: f64) -> bool { __x <= __y }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct greater_equal_f64 {
    pub _empty: u8,
}

impl greater_equal_f64 {
    #[inline]
    pub unsafe fn call(self, __x: f64, __y: f64) -> bool { __x >= __y }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct greater_f64 {
    pub _empty: u8,
}

impl greater_f64 {
    #[inline]
    pub unsafe fn call(self, __x: f64, __y: f64) -> bool { __x > __y }
}
