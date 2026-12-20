// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::include::v8_array_buffer::BackingStore;
use crate::include::v8_callbacks::LogEventStatus;
use crate::include::v8_embedder_state_scope::EmbedderStateTag;
use crate::include::v8_fast_api_calls::CTypeInfo_Type;
use crate::include::v8_isolate::{Isolate, IsolateGroup};
use crate::include::v8_local_handle::{
    Local_Context, Local_Data, Local_Function, Local_Number, Local_Object, Local_Private, Local_String_, Local_Value,
};
use crate::include::v8_metrics::Recorder_ContextId;
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::PropertyAttribute;
use crate::include::v8_persistent_handle::{
    Global_Context, Global_Function, Global_Object, PersistentBase_Context, PersistentBase_Function,
    PersistentBase_Object,
};
use crate::include::v8_primitive::{
    String__ExternalOneByteStringResource, String__ExternalStringResource, String__ExternalStringResourceBase,
};
use crate::include::v8_profiler::{
    CpuProfile, CpuProfileNode, CpuProfileNode_SourceType, CpuProfileSource, CpuProfilingStatus, HeapGraphEdge_Type,
    HeapGraphNode, HeapGraphNode_Type, HeapSnapshot,
};
use crate::include::v8_promise::{PromiseRejectEvent, Promise_PromiseState};
use crate::include::v8_regexp::RegExp_Flags;
use crate::include::v8_value::Value;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185};
use crate::lib::__optional::optional::optional_usize;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::GCEpoch;
use crate::src::builtins::builtins_promise::{
    PromiseBuiltins_FunctionContextSlot, PromiseBuiltins_PromiseResolvingFunctionContextSlot,
};
use crate::src::compiler::opcodes::IrOpcode_Value;
use crate::src::copies::lib::__vector::comparison::op_eq_string_allocator_string;
use crate::src::execution::embedder_state::EmbedderState;
use crate::src::heap::paged_spaces::PagedSpace;
use crate::src::ic::stub_cache::StubCache_Table;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::module::Module_Status;
use crate::src::objects::tagged::{
    Tagged_5e7b, Tagged_Cell, Tagged_Code, Tagged_FeedbackCell, Tagged_FixedArray, Tagged_FixedArrayBase,
    Tagged_JSGlobalProxy, Tagged_Map, Tagged_Object, Tagged_PropertyArray, Tagged_ReadOnly_False,
    Tagged_ReadOnly_FixedArray, Tagged_ReadOnly_PropertyArray, Tagged_ReadOnly_True, Tagged_ScopeInfo, Tagged_String_,
    Tagged_Symbol, Tagged_Union_JSReceiver_Undefined,
};
use crate::src::profiler::profile_generator::{CodeEntry, ProfileNode};
use crate::test_::cctest::cctest::InitializationState;
use crate::test_::cctest::copies::lib::__optional::comparison::op_eq_usize_usize_0;
use crate::test_::cctest::test_api::{
    AllocationChecker, ContextId, TestGarbagedCollectedData, TestOneByteResource, TestResource,
};
use crate::test_::cctest::test_disasm_regex_helper::RegexParser_Status;
use crate::test_::cctest::test_sampler_api::Sample_Enum;
use crate::test_::shared::copies::src::base::strong_alias::op_cmp;

#[inline(always)]
pub unsafe fn CmpEQImpl_da82(lhs: *mut AllocationChecker, rhs: *mut AllocationChecker) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_Enum_usize(lhs: Sample_Enum, rhs: usize) -> bool { lhs as usize == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_35bd(lhs: *mut TestGarbagedCollectedData, rhs: *mut TestGarbagedCollectedData) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_08cd(lhs: *mut TestGarbagedCollectedData, rhs: *mut rt::c_void) -> bool {
    lhs as *mut rt::c_void == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_5dc6(lhs: *mut TestOneByteResource, rhs: *const String__ExternalOneByteStringResource) -> bool {
    lhs as *const String__ExternalOneByteStringResource == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_e1a0(lhs: *mut TestOneByteResource, rhs: *mut String__ExternalStringResourceBase) -> bool {
    &raw mut (*lhs).base.base == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_TestResource_ptr_ada3(lhs: *mut TestResource, rhs: *mut TestResource) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_TestResource_ptr_5008(
    lhs: *mut TestResource,
    rhs: *mut String__ExternalStringResource,
) -> bool {
    lhs as *mut String__ExternalStringResource == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_TestResource_ptr_e3f4(
    lhs: *mut TestResource,
    rhs: *mut String__ExternalStringResourceBase,
) -> bool {
    &raw mut (*lhs).base.base == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_string_view_ref_string_view_ref(lhs: string_view, rhs: string_view) -> bool {
    op_eq_i8_char_traits_i8_1(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_3735(lhs: *const vector_string, rhs: *const vector_string) -> bool {
    op_eq_string_allocator_string(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_697c(lhs: *const CpuProfileNode, rhs: *const CpuProfileNode) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_71bf(lhs: *const CpuProfileNode, rhs: *mut rt::c_void) -> bool { lhs.is_null() }

#[inline(always)]
pub unsafe fn CmpEQImpl_8971(lhs: *const Global_Context, rhs: *const Local_Context) -> bool {
    PersistentBase_Context::op_eq_Context(lhs as *const PersistentBase_Context, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_1ccd(lhs: *const Global_Function, rhs: *const Local_Function) -> bool {
    PersistentBase_Function::op_eq_Function(lhs as *const PersistentBase_Function, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_cb9d(lhs: *const Global_Object, rhs: *const Local_Object) -> bool {
    PersistentBase_Object::op_eq_Object(lhs as *const PersistentBase_Object, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_4d6a(lhs: *const HeapGraphNode, rhs: *const HeapGraphNode) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_IsolateGroup_ref_ecf4(lhs: *const IsolateGroup, rhs: *const IsolateGroup) -> bool {
    IsolateGroup::op_eq(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Local_Number_ref_50fe(lhs: *const Local_Number, rhs: *const Local_Number) -> bool {
    Local_Number::op_eq_Number(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Local_Object_ref_Local_Value_ref(lhs: *const Local_Object, rhs: *const Local_Value) -> bool {
    Local_Object::op_eq_Value(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Local_Private_ref_Local_Data_ref(lhs: *const Local_Private, rhs: *const Local_Data) -> bool {
    Local_Private::op_eq_Data(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_1f0c(lhs: *const Local_String_, rhs: *const Local_Value) -> bool {
    Local_String_::op_eq_Value(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Local_Value_ref_7a89(lhs: *const Local_Value, rhs: *const Local_String_) -> bool {
    Local_Value::op_eq_String_(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_d0a2(
    lhs: *const String__ExternalStringResourceBase,
    rhs: *const String__ExternalOneByteStringResource,
) -> bool {
    lhs == rhs as *const String__ExternalStringResourceBase
}

#[inline(always)]
pub unsafe fn CmpEQImpl_88c5(
    lhs: *const String__ExternalStringResourceBase,
    rhs: *mut String__ExternalStringResourceBase,
) -> bool {
    lhs == rhs as *const String__ExternalStringResourceBase
}

#[inline(always)]
pub unsafe fn CmpEQImpl_TimeDelta_ref_TimeDelta_ref(lhs: TimeDelta, rhs: TimeDelta) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_Tagged_Code_ref_Tagged_Code_ref(lhs: Tagged_Code, rhs: Tagged_Code) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_d7ec(lhs: Tagged_FeedbackCell, rhs: Tagged_FeedbackCell) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_e41c(lhs: Tagged_FixedArrayBase, rhs: Tagged_FixedArray) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_62bd(lhs: Tagged_JSGlobalProxy, rhs: Tagged_Object) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_6485(lhs: Tagged_Object, rhs: Tagged_Cell) -> bool { lhs.base.op_eq_1_usize(rhs.base.base) }

#[inline(always)]
pub unsafe fn CmpEQImpl_50bd(lhs: Tagged_Object, rhs: Tagged_ReadOnly_True) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_aa9c(lhs: Tagged_Object, rhs: Tagged_ScopeInfo) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_ca60(lhs: Tagged_Object, rhs: Tagged_Union_JSReceiver_Undefined) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_968a(lhs: Tagged_PropertyArray, rhs: Tagged_PropertyArray) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_c5f2(lhs: Tagged_ReadOnly_False, rhs: Tagged_Object) -> bool {
    lhs.base.base.base.op_eq_1_usize(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_57fd(lhs: Tagged_ReadOnly_FixedArray, rhs: Tagged_FixedArrayBase) -> bool {
    lhs.base.base.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_6649(lhs: Tagged_ReadOnly_PropertyArray, rhs: Tagged_PropertyArray) -> bool {
    lhs.base.base.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_66f6(lhs: Tagged_ReadOnly_True, rhs: Tagged_Object) -> bool {
    lhs.base.base.base.op_eq_1_usize(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_55b2(lhs: Tagged_String_, rhs: Tagged_Object) -> bool { lhs.base.base.op_eq_1_usize(rhs.base) }

#[inline(always)]
pub unsafe fn CmpEQImpl_79a0(lhs: Tagged_Symbol, rhs: Tagged_Object) -> bool { lhs.base.base.op_eq_1_usize(rhs.base) }

#[inline(always)]
pub unsafe fn CmpEQImpl_cfbb(lhs: Tagged_5e7b, rhs: Tagged_Map) -> bool { lhs.base.base.op_eq_1_usize(rhs.base.base) }

#[inline(always)]
pub unsafe fn CmpEQImpl_ContextId_ref_ContextId_ref(lhs: Recorder_ContextId, rhs: Recorder_ContextId) -> bool {
    lhs.op_eq(rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_f64_usize(lhs: f64, rhs: usize) -> bool { lhs == rhs as f64 }

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_i8(lhs: i32, rhs: i8) -> bool { lhs == rhs as i32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_i64_f64(lhs: i64, rhs: f64) -> bool { lhs as f64 == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_isize_i64(lhs: isize, rhs: i64) -> bool { lhs as i64 == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_mutrtcvoid_9291(lhs: *mut rt::c_void, rhs: *mut TestGarbagedCollectedData) -> bool {
    rhs.is_null()
}

#[inline(always)]
pub unsafe fn CmpEQImpl_mutrtcvoid_mutrtcvoid(lhs: *mut rt::c_void, rhs: *mut rt::c_void) -> bool {
    std::ptr::null_mut::<rt::c_void>() == std::ptr::null_mut::<rt::c_void>()
}

#[inline(always)]
pub unsafe fn CmpEQImpl_mutrtcvoid_CodeEntry_ptr(lhs: *mut rt::c_void, rhs: *mut CodeEntry) -> bool { rhs.is_null() }

#[inline(always)]
pub unsafe fn CmpEQImpl_u8_ptr_mutrtcvoid(lhs: *mut u8, rhs: *mut rt::c_void) -> bool { lhs.is_null() }

#[inline(always)]
pub unsafe fn CmpEQImpl_u8_u16(lhs: u8, rhs: u16) -> bool { lhs as i32 == rhs as i32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_u32_u8(lhs: u32, rhs: u8) -> bool { lhs == rhs as u32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_usize_optional_usize_ref(lhs: usize, rhs: *const optional_usize) -> bool {
    op_eq_usize_usize_0(&raw const lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_usize_u64(lhs: usize, rhs: u64) -> bool { lhs as u64 == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_BackingStore_ptr_8582(lhs: *mut BackingStore, rhs: *mut BackingStore) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_Type_Type_Type_Type_424_f9447(lhs: CTypeInfo_Type, rhs: CTypeInfo_Type) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_SourceType_SourceType(lhs: CpuProfileNode_SourceType, rhs: CpuProfileNode_SourceType) -> bool {
    lhs as i32 == rhs as i32
}

#[inline(always)]
pub unsafe fn CmpEQImpl_CpuProfileSource_ef92(lhs: CpuProfileSource, rhs: CpuProfileSource) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_593a(lhs: CpuProfilingStatus, rhs: CpuProfilingStatus) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_EmbedderStateTag_f2a4(lhs: EmbedderStateTag, rhs: EmbedderStateTag) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_Type_Type_Type_Type_424_250f3(lhs: HeapGraphEdge_Type, rhs: HeapGraphEdge_Type) -> bool {
    lhs as i32 == rhs as i32
}

#[inline(always)]
pub unsafe fn base_CmpEQImpl_Type_Type_Type_Type_424_fb568(lhs: HeapGraphNode_Type, rhs: HeapGraphNode_Type) -> bool {
    lhs as i32 == rhs as i32
}

#[inline(always)]
pub unsafe fn CmpEQImpl_LogEventStatus_LogEventStatus(lhs: LogEventStatus, rhs: LogEventStatus) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_218a(lhs: *mut MicrotaskQueue, rhs: *mut MicrotaskQueue) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_47eb(lhs: PromiseRejectEvent, rhs: PromiseRejectEvent) -> bool { lhs as i32 == rhs as i32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_1ae4(lhs: PropertyAttribute, rhs: PropertyAttribute) -> bool { lhs as i32 == rhs as i32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_Flags_Flags(lhs: RegExp_Flags, rhs: RegExp_Flags) -> bool { lhs as i32 == rhs as i32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_CodeEntry_ptr_CodeEntry_ptr(lhs: *mut CodeEntry, rhs: *mut CodeEntry) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_a653(lhs: *mut EmbedderState, rhs: *mut EmbedderState) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_Status_Status_Status_Status_424_ec0a7(lhs: Module_Status, rhs: Module_Status) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_PagedSpace_ptr_PagedSpace_ptr(lhs: *mut PagedSpace, rhs: *mut PagedSpace) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_ProfileNode_ptr_ProfileNode_ptr(lhs: *mut ProfileNode, rhs: *mut ProfileNode) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn base_CmpEQImpl_Status_Status_Status_Status_424_c8957(
    lhs: RegexParser_Status,
    rhs: RegexParser_Status,
) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Table_Table(lhs: StubCache_Table, rhs: StubCache_Table) -> bool { lhs as i32 == rhs as i32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_void_ptr_mutrtcvoid(lhs: *mut rt::c_void, rhs: *mut rt::c_void) -> bool { lhs.is_null() }

#[inline(always)]
pub unsafe fn CmpNEImpl_46b7(lhs: InitializationState, rhs: InitializationState) -> bool { lhs as i32 != rhs as i32 }

#[inline(always)]
pub unsafe fn CmpNEImpl_1370(lhs: *const HeapSnapshot, rhs: *const HeapSnapshot) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_Local_Number_ref_57f2(lhs: *const Local_Number, rhs: *const Local_Number) -> bool {
    Local_Number::op_ne_Number(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_082c(lhs: *const Local_String_, rhs: *const Local_String_) -> bool {
    Local_String_::op_ne_String_(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_CpuProfile_ptr_CpuProfile_ptr(lhs: *mut CpuProfile, rhs: *mut CpuProfile) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_Isolate_ptr_Isolate_ptr(lhs: *mut Isolate, rhs: *mut Isolate) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_PromiseState_PromiseState(lhs: Promise_PromiseState, rhs: Promise_PromiseState) -> bool {
    lhs as i32 != rhs as i32
}

#[inline(always)]
pub unsafe fn CmpNEImpl_Value_ptr_Value_ptr(lhs: *mut Value, rhs: *mut Value) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_CpuProfile_ptr_mutrtcvoid(
    lhs: *mut crate::src::profiler::profile_generator::CpuProfile,
    rhs: *mut rt::c_void,
) -> bool {
    !lhs.is_null()
}

#[inline(always)]
pub unsafe fn CmpNEImpl_ProfileNode_ptr_ProfileNode_ptr(lhs: *mut ProfileNode, rhs: *mut ProfileNode) -> bool {
    lhs != rhs
}

#[inline(always)]
pub unsafe fn CmpLEImpl_i32_f64(lhs: i32, rhs: f64) -> bool { lhs as f64 <= rhs }

#[inline(always)]
pub unsafe fn CmpLTImpl_GCEpoch_ref_GCEpoch_ref(lhs: GCEpoch, rhs: GCEpoch) -> bool {
    __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(op_cmp(lhs, rhs), _CmpUnspecifiedParam { _empty: 0 })
}

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_InstanceType(lhs: i32, rhs: InstanceType) -> bool { lhs >= 0 && lhs as u32 == rhs as u32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_FunctionContextSlot(lhs: i32, rhs: PromiseBuiltins_FunctionContextSlot) -> bool {
    lhs >= 0 && lhs as u32 == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_a070(lhs: i32, rhs: PromiseBuiltins_PromiseResolvingFunctionContextSlot) -> bool {
    lhs >= 0 && lhs as u32 == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_i64_usize(lhs: i64, rhs: usize) -> bool { lhs >= 0 && lhs as u64 == rhs as u64 }

#[inline(always)]
pub unsafe fn CmpEQImpl_isize_ContextId(lhs: isize, rhs: ContextId) -> bool { lhs >= 0 && lhs as usize == rhs as usize }

#[inline(always)]
pub unsafe fn CmpEQImpl_isize_u32(lhs: isize, rhs: u32) -> bool { lhs >= 0 && lhs as usize == rhs as usize }

#[inline(always)]
pub unsafe fn CmpEQImpl_i16_Value(lhs: i16, rhs: IrOpcode_Value) -> bool { lhs >= 0 && lhs as u16 as u32 == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_ContextId_isize(lhs: ContextId, rhs: isize) -> bool { CmpEQImpl_isize_ContextId(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_usize_i64(lhs: usize, rhs: i64) -> bool { CmpEQImpl_i64_usize(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_InstanceType_i32(lhs: InstanceType, rhs: i32) -> bool { CmpEQImpl_i32_InstanceType(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_FunctionContextSlot_i32(lhs: PromiseBuiltins_FunctionContextSlot, rhs: i32) -> bool {
    CmpEQImpl_i32_FunctionContextSlot(rhs, lhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_db9f(lhs: PromiseBuiltins_PromiseResolvingFunctionContextSlot, rhs: i32) -> bool {
    CmpEQImpl_i32_a070(rhs, lhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Value_i16(lhs: IrOpcode_Value, rhs: i16) -> bool { CmpEQImpl_i16_Value(rhs, lhs) }
