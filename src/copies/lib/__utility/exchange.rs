//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/exchange.h

use crate::include::cppgc::custom_space::CustomSpaceIndex;
use crate::include::cppgc::heap_statistics::{HeapStatistics_ObjectStatsEntry, HeapStatistics_PageStatistics};
use crate::include::v8_inspector::V8URLBreakpoint;
use crate::include::v8_profiler::{AllocationProfile_Allocation, AllocationProfile_Node, CpuProfileDeoptFrame};
use crate::lib::__memory::shared_ptr::{__Cr_shared_ptr_BackingStore_908c5, shared_ptr_StackFrame};
use crate::lib::__utility::exchange::{__exchange_usize_i32, __exchange_usize_ptr_mutrtcvoid};
use crate::lib::regex::csub_match;
use crate::lib::string::string;
use crate::src::codegen::reglist_base::{RegListBase_Register, RegListBase_XMMRegister};
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::OptimizingCompileDispatcher;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Domain_886c1, __Cr_unique_ptr_SearchMatch_f5056, unique_ptr_CustomSpaceBase,
    unique_ptr_UpdatingItem,
};
use crate::src::copies::lib::__optional::optional::__Cr_optional_PendingSplice_15152;
use crate::src::copies::lib::__utility::pair::{
    pair_Handle_String__Handle_Object, pair_ParallelWorkItem_MutablePage_ptr, pair_usize_const_i8_ptr,
};
use crate::src::copies::lib::__vector::vector::{vector_DeferredCodeInfo_ptr, vector_Handle_HeapObject, vector_u8};
use crate::src::debug::debug_coverage::{CoverageBlock, CoverageFunction};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandleUnchecked_AccessorPair, DirectHandle_InternalizedString, Handle_HeapObject};
use crate::src::heap::base::worklist::{
    Worklist_EphemeronPairItem_64_Segment, Worklist_Ephemeron_64_Segment, Worklist_Tagged_HeapObject_64_Segment,
};
use crate::src::heap::cppgc_internal::free_list::FreeList_Block;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::value_mirror::PrivatePropertyMirror;
use crate::src::libsampler::sampler::Sampler;
use crate::src::maglev::maglev_code_gen_state::DeferredCodeInfo;
use crate::src::maglev::maglev_code_generator::{
    ParallelMoveResolver_Register_0_GapMoveTargets, ParallelMoveResolver_Register_1_GapMoveTargets,
    ParallelMoveResolver_XMMRegister_0_GapMoveTargets,
};
use crate::src::maglev::maglev_ir::Node;
use crate::src::maglev::maglev_pre_regalloc_codegen_processors::LiveRangeAndNextUseProcessor_LoopUsedNodes;
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
use crate::src::objects::js_date_time_format::PatternMap;
use crate::src::objects::js_duration_format::Part;
use crate::src::objects::tagged::{Tagged_Object, Tagged_SharedFunctionInfo};
use crate::src::profiler::profile_generator::{CodeEntryAndPosition, ProfileNode};
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::wasm_code_manager::{UnpublishedWasmCode, WasmCode};
use crate::src::wasm::wasm_debug::{DebugSideTable_Entry, DebugSideTable_Entry_Value};
use crate::src::wasm::wasm_serialization::DeserializationUnit;
use crate::src::wasm::well_known_imports::WellKnownImport;

#[inline(always)]
pub unsafe fn __exchange_i8_ptr_mutrtcvoid(__obj: *mut *mut i8, __new_value: *mut *mut rt::c_void) -> *mut i8 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<i8>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_ProfileNode_ptr_ptr_mutrtcvoid(
    __obj: *mut *mut *const ProfileNode,
    __new_value: *mut *mut rt::c_void,
) -> *mut *const ProfileNode {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<*const ProfileNode>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_const_Block_ptr_mutrtcvoid(
    __obj: *mut *const Block,
    __new_value: *mut *mut rt::c_void,
) -> *const Block {
    let old_value = *__obj;
    *__obj = std::ptr::null::<Block>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_CustomSpaceIndex_ptr_mutrtcvoid(
    __obj: *mut *mut CustomSpaceIndex,
    __new_value: *mut *mut rt::c_void,
) -> *mut CustomSpaceIndex {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<CustomSpaceIndex>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_ObjectStatsEntry_ptr_mutrtcvoid(
    __obj: *mut *mut HeapStatistics_ObjectStatsEntry,
    __new_value: *mut *mut rt::c_void,
) -> *mut HeapStatistics_ObjectStatsEntry {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<HeapStatistics_ObjectStatsEntry>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_PageStatistics_ptr_mutrtcvoid(
    __obj: *mut *mut HeapStatistics_PageStatistics,
    __new_value: *mut *mut rt::c_void,
) -> *mut HeapStatistics_PageStatistics {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<HeapStatistics_PageStatistics>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_BasePage_ptr_ptr_mutrtcvoid(
    __obj: *mut *mut *mut BasePage,
    __new_value: *mut *mut rt::c_void,
) -> *mut *mut BasePage {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<*mut BasePage>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Block_ptr_mutrtcvoid(
    __obj: *mut *mut FreeList_Block,
    __new_value: *mut *mut rt::c_void,
) -> *mut FreeList_Block {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<FreeList_Block>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_cdad(
    __obj: *mut *mut *mut PageMemoryRegion,
    __new_value: *mut *mut rt::c_void,
) -> *mut *mut PageMemoryRegion {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<*mut PageMemoryRegion>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_f64_ptr_mutrtcvoid(__obj: *mut *mut f64, __new_value: *mut *mut rt::c_void) -> *mut f64 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<f64>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_f32_ptr_mutrtcvoid(__obj: *mut *mut f32, __new_value: *mut *mut rt::c_void) -> *mut f32 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<f32>();
    old_value
}

#[inline(always)]
pub unsafe fn __Cr___exchange_Segment_ptr_mutrtcvoid_Segment_ptr_ref_mutrtcvoid_ref_32_c7e75(
    __obj: *mut *mut Worklist_EphemeronPairItem_64_Segment,
    __new_value: *mut *mut rt::c_void,
) -> *mut Worklist_EphemeronPairItem_64_Segment {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<Worklist_EphemeronPairItem_64_Segment>();
    old_value
}

#[inline(always)]
pub unsafe fn __Cr___exchange_Segment_ptr_mutrtcvoid_Segment_ptr_ref_mutrtcvoid_ref_32_c60db(
    __obj: *mut *mut Worklist_Ephemeron_64_Segment,
    __new_value: *mut *mut rt::c_void,
) -> *mut Worklist_Ephemeron_64_Segment {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<Worklist_Ephemeron_64_Segment>();
    old_value
}

#[inline(always)]
pub unsafe fn __Cr___exchange_Segment_ptr_mutrtcvoid_Segment_ptr_ref_mutrtcvoid_ref_32_e67ed(
    __obj: *mut *mut Worklist_Tagged_HeapObject_64_Segment,
    __new_value: *mut *mut rt::c_void,
) -> *mut Worklist_Tagged_HeapObject_64_Segment {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<Worklist_Tagged_HeapObject_64_Segment>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_i32_ptr_mutrtcvoid(__obj: *mut *mut i32, __new_value: *mut *mut rt::c_void) -> *mut i32 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<i32>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_i32_i32(__obj: *mut i32, __new_value: i32) -> i32 {
    let old_value = *__obj;
    *__obj = __new_value;
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_csub_match_ptr_mutrtcvoid(
    __obj: *mut *mut csub_match,
    __new_value: *mut *mut rt::c_void,
) -> *mut csub_match {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<csub_match>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_13b9(
    ret: *mut __Cr_optional_PendingSplice_15152,
    __obj: *mut __Cr_optional_PendingSplice_15152,
    __new_value: *mut __Cr_optional_PendingSplice_15152,
) {
    __Cr_optional_PendingSplice_15152::ctor(ret, __obj);
    let ___old_value = rt::guard(ret);
    __Cr_optional_PendingSplice_15152::op_assign(__obj, __new_value);
    ___old_value.forget();
}

#[inline(always)]
pub unsafe fn __exchange_e55a(
    __obj: *mut *mut pair_usize_const_i8_ptr,
    __new_value: *mut *mut rt::c_void,
) -> *mut pair_usize_const_i8_ptr {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<pair_usize_const_i8_ptr>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_0125(
    __obj: *mut *mut pair_Handle_String__Handle_Object,
    __new_value: *mut *mut rt::c_void,
) -> *mut pair_Handle_String__Handle_Object {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<pair_Handle_String__Handle_Object>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_8d7d(
    __obj: *mut *mut pair_ParallelWorkItem_MutablePage_ptr,
    __new_value: *mut *mut rt::c_void,
) -> *mut pair_ParallelWorkItem_MutablePage_ptr {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<pair_ParallelWorkItem_MutablePage_ptr>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_d7d5(
    __obj: *mut *mut __Cr_shared_ptr_BackingStore_908c5,
    __new_value: *mut *mut rt::c_void,
) -> *mut __Cr_shared_ptr_BackingStore_908c5 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<__Cr_shared_ptr_BackingStore_908c5>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_ac96(
    __obj: *mut *mut shared_ptr_StackFrame,
    __new_value: *mut *mut rt::c_void,
) -> *mut shared_ptr_StackFrame {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<shared_ptr_StackFrame>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_string_ptr_mutrtcvoid(
    __obj: *mut *mut string,
    __new_value: *mut *mut rt::c_void,
) -> *mut string {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<string>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_f1e0(
    __obj: *mut *mut unique_ptr_CustomSpaceBase,
    __new_value: *mut *mut rt::c_void,
) -> *mut unique_ptr_CustomSpaceBase {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<unique_ptr_CustomSpaceBase>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_bdc5(
    __obj: *mut *mut unique_ptr_UpdatingItem,
    __new_value: *mut *mut rt::c_void,
) -> *mut unique_ptr_UpdatingItem {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<unique_ptr_UpdatingItem>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_380b(
    __obj: *mut *mut __Cr_unique_ptr_SearchMatch_f5056,
    __new_value: *mut *mut rt::c_void,
) -> *mut __Cr_unique_ptr_SearchMatch_f5056 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<__Cr_unique_ptr_SearchMatch_f5056>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_unique_ptr_Domain_ptr_mutrtcvoid(
    __obj: *mut *mut __Cr_unique_ptr_Domain_886c1,
    __new_value: *mut *mut rt::c_void,
) -> *mut __Cr_unique_ptr_Domain_886c1 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<__Cr_unique_ptr_Domain_886c1>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_vector_u8_ptr_mutrtcvoid(
    __obj: *mut *mut vector_u8,
    __new_value: *mut *mut rt::c_void,
) -> *mut vector_u8 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<vector_u8>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_a25a(
    ret: *mut vector_Handle_HeapObject,
    __obj: *mut vector_Handle_HeapObject,
    __new_value: *mut vector_Handle_HeapObject,
) {
    *ret = vector_Handle_HeapObject::new_vector_Handle_HeapObject_ref(__obj);
    let ___old_value = rt::guard(ret);
    vector_Handle_HeapObject::op_assign(__obj, __new_value);
    ___old_value.forget();
}

#[inline(always)]
pub unsafe fn __exchange_e950(
    ret: *mut vector_DeferredCodeInfo_ptr,
    __obj: *mut vector_DeferredCodeInfo_ptr,
    __new_value: *mut vector_DeferredCodeInfo_ptr,
) {
    *ret = vector_DeferredCodeInfo_ptr::new_vector_DeferredCodeInfo_ptr_ref(__obj);
    let ___old_value = rt::guard(ret);
    vector_DeferredCodeInfo_ptr::op_assign(__obj, __new_value);
    ___old_value.forget();
}

#[inline(always)]
pub unsafe fn __exchange_u8_ptr_mutrtcvoid(__obj: *mut *mut u8, __new_value: *mut *mut rt::c_void) -> *mut u8 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<u8>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_u32_ptr_mutrtcvoid(__obj: *mut *mut u32, __new_value: *mut *mut rt::c_void) -> *mut u32 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<u32>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_u32_i32(__obj: *mut u32, __new_value: i32) -> u32 {
    let old_value = *__obj;
    *__obj = __new_value as u32;
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_usize_usize_ref(__obj: *mut usize, __new_value: usize) -> usize {
    let old_value = *__obj;
    *__obj = __new_value;
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_usize_usize(__obj: *mut usize, __new_value: usize) -> usize {
    let old_value = *__obj;
    *__obj = __new_value;
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Allocation_ptr_mutrtcvoid(
    __obj: *mut *mut AllocationProfile_Allocation,
    __new_value: *mut *mut rt::c_void,
) -> *mut AllocationProfile_Allocation {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<AllocationProfile_Allocation>();
    old_value
}

#[inline(always)]
pub unsafe fn __Cr___exchange_Node_ptr_ptr_mutrtcvoid_Node_ptr_ptr_ref_mutrtcvoid_ref_32_18a5b(
    __obj: *mut *mut *mut AllocationProfile_Node,
    __new_value: *mut *mut rt::c_void,
) -> *mut *mut AllocationProfile_Node {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<*mut AllocationProfile_Node>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_09f4(
    __obj: *mut *mut CpuProfileDeoptFrame,
    __new_value: *mut *mut rt::c_void,
) -> *mut CpuProfileDeoptFrame {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<CpuProfileDeoptFrame>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Part_ptr_mutrtcvoid(__obj: *mut *mut Part, __new_value: *mut *mut rt::c_void) -> *mut Part {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<Part>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_PatternMap_ptr_mutrtcvoid(
    __obj: *mut *mut PatternMap,
    __new_value: *mut *mut rt::c_void,
) -> *mut PatternMap {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<PatternMap>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_a6a0(
    __obj: *mut *mut CodeEntryAndPosition,
    __new_value: *mut *mut rt::c_void,
) -> *mut CodeEntryAndPosition {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<CodeEntryAndPosition>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_CoverageBlock_ptr_mutrtcvoid(
    __obj: *mut *mut CoverageBlock,
    __new_value: *mut *mut rt::c_void,
) -> *mut CoverageBlock {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<CoverageBlock>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_CoverageFunction_ptr_mutrtcvoid(
    __obj: *mut *mut CoverageFunction,
    __new_value: *mut *mut rt::c_void,
) -> *mut CoverageFunction {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<CoverageFunction>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_5f0f(
    __obj: *mut *mut DeoptimizationLiteral,
    __new_value: *mut *mut rt::c_void,
) -> *mut DeoptimizationLiteral {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<DeoptimizationLiteral>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_99b5(
    __obj: *mut DirectHandle_InternalizedString,
    __new_value: DirectHandle_InternalizedString,
) -> DirectHandle_InternalizedString {
    let old_value = *__obj;
    *__obj = __new_value;
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_8a1c(
    __obj: *mut *mut DirectHandleUnchecked_AccessorPair,
    __new_value: *mut *mut rt::c_void,
) -> *mut DirectHandleUnchecked_AccessorPair {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<DirectHandleUnchecked_AccessorPair>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Handle_HeapObject_ptr_mutrtcvoid(
    __obj: *mut *mut Handle_HeapObject,
    __new_value: *mut *mut rt::c_void,
) -> *mut Handle_HeapObject {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<Handle_HeapObject>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Isolate_ptr_ptr_mutrtcvoid(
    __obj: *mut *mut *mut Isolate,
    __new_value: *mut *mut rt::c_void,
) -> *mut *mut Isolate {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<*mut Isolate>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_da15(
    __obj: *mut *mut MemoryPool_PooledVirtualMemory,
    __new_value: *mut *mut rt::c_void,
) -> *mut MemoryPool_PooledVirtualMemory {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<MemoryPool_PooledVirtualMemory>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_MutablePage_ptr_mutrtcvoid(
    __obj: *mut *mut MutablePage,
    __new_value: *mut *mut rt::c_void,
) -> *mut MutablePage {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<MutablePage>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_e290(
    __obj: *mut *mut OptimizingCompileDispatcher,
    __new_value: *mut OptimizingCompileDispatcher,
) -> *mut OptimizingCompileDispatcher {
    let old_value = *__obj;
    *__obj = __new_value;
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_PooledPage_ptr_mutrtcvoid(
    __obj: *mut *mut PooledPage,
    __new_value: *mut *mut rt::c_void,
) -> *mut PooledPage {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<PooledPage>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_ce67(
    __obj: *mut RegListBase_Register,
    __new_value: RegListBase_Register,
) -> RegListBase_Register {
    let old_value = *__obj;
    *__obj = __new_value;
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_0b74(
    __obj: *mut RegListBase_XMMRegister,
    __new_value: RegListBase_XMMRegister,
) -> RegListBase_XMMRegister {
    let old_value = *__obj;
    *__obj = __new_value;
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Tagged_Object_ptr_mutrtcvoid(
    __obj: *mut *mut Tagged_Object,
    __new_value: *mut *mut rt::c_void,
) -> *mut Tagged_Object {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<Tagged_Object>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_e2d4(
    __obj: *mut *mut Tagged_SharedFunctionInfo,
    __new_value: *mut *mut rt::c_void,
) -> *mut Tagged_SharedFunctionInfo {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<Tagged_SharedFunctionInfo>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_LoopInfo_LoopInfo(ret: *mut LoopInfo, __obj: *mut LoopInfo, __new_value: *mut LoopInfo) {
    LoopInfo::ctor(ret, __obj);
    LoopInfo::op_assign(__obj, __new_value);
}

#[inline(always)]
pub unsafe fn __Cr___exchange_GapMoveTargets_GapMoveTargets_GapMoveTargets_ref_GapMoveTargets_ref_32_18f06(
    ret: *mut ParallelMoveResolver_Register_0_GapMoveTargets,
    __obj: *mut ParallelMoveResolver_Register_0_GapMoveTargets,
    __new_value: *mut ParallelMoveResolver_Register_0_GapMoveTargets,
) {
    ParallelMoveResolver_Register_0_GapMoveTargets::ctor_GapMoveTargets_ref(ret, __obj);
    let ___old_value = rt::guard(ret);
    ParallelMoveResolver_Register_0_GapMoveTargets::op_assign(__obj, __new_value);
    ___old_value.forget();
}

#[inline(always)]
pub unsafe fn __Cr___exchange_GapMoveTargets_GapMoveTargets_GapMoveTargets_ref_GapMoveTargets_ref_32_36e93(
    ret: *mut ParallelMoveResolver_Register_1_GapMoveTargets,
    __obj: *mut ParallelMoveResolver_Register_1_GapMoveTargets,
    __new_value: *mut ParallelMoveResolver_Register_1_GapMoveTargets,
) {
    ParallelMoveResolver_Register_1_GapMoveTargets::ctor_GapMoveTargets_ref(ret, __obj);
    let ___old_value = rt::guard(ret);
    ParallelMoveResolver_Register_1_GapMoveTargets::op_assign(__obj, __new_value);
    ___old_value.forget();
}

#[inline(always)]
pub unsafe fn __Cr___exchange_GapMoveTargets_GapMoveTargets_GapMoveTargets_ref_GapMoveTargets_ref_32_ac5ac(
    ret: *mut ParallelMoveResolver_XMMRegister_0_GapMoveTargets,
    __obj: *mut ParallelMoveResolver_XMMRegister_0_GapMoveTargets,
    __new_value: *mut ParallelMoveResolver_XMMRegister_0_GapMoveTargets,
) {
    ParallelMoveResolver_XMMRegister_0_GapMoveTargets::ctor_GapMoveTargets_ref(ret, __obj);
    let ___old_value = rt::guard(ret);
    ParallelMoveResolver_XMMRegister_0_GapMoveTargets::op_assign(__obj, __new_value);
    ___old_value.forget();
}

#[inline(always)]
pub unsafe fn __exchange_4a5b(
    __obj: *mut *mut *mut DeferredCodeInfo,
    __new_value: *mut *mut rt::c_void,
) -> *mut *mut DeferredCodeInfo {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<*mut DeferredCodeInfo>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_LoopUsedNodes_ptr_mutrtcvoid(
    __obj: *mut *mut LiveRangeAndNextUseProcessor_LoopUsedNodes,
    __new_value: *mut *mut rt::c_void,
) -> *mut LiveRangeAndNextUseProcessor_LoopUsedNodes {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<LiveRangeAndNextUseProcessor_LoopUsedNodes>();
    old_value
}

#[inline(always)]
pub unsafe fn __Cr___exchange_Node_ptr_ptr_mutrtcvoid_Node_ptr_ptr_ref_mutrtcvoid_ref_32_6fa7d(
    __obj: *mut *mut *mut Node,
    __new_value: *mut *mut rt::c_void,
) -> *mut *mut Node {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<*mut Node>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Entry_ptr_mutrtcvoid(
    __obj: *mut *mut DebugSideTable_Entry,
    __new_value: *mut *mut rt::c_void,
) -> *mut DebugSideTable_Entry {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<DebugSideTable_Entry>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Value_ptr_mutrtcvoid(
    __obj: *mut *mut DebugSideTable_Entry_Value,
    __new_value: *mut *mut rt::c_void,
) -> *mut DebugSideTable_Entry_Value {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<DebugSideTable_Entry_Value>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_3e67(
    __obj: *mut *mut DeserializationUnit,
    __new_value: *mut *mut rt::c_void,
) -> *mut DeserializationUnit {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<DeserializationUnit>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_LiftoffVarState_ptr_mutrtcvoid(
    __obj: *mut *mut LiftoffVarState,
    __new_value: *mut *mut rt::c_void,
) -> *mut LiftoffVarState {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<LiftoffVarState>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_8c9a(
    __obj: *mut *mut UnpublishedWasmCode,
    __new_value: *mut *mut rt::c_void,
) -> *mut UnpublishedWasmCode {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<UnpublishedWasmCode>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_WasmCode_ptr_ptr_mutrtcvoid(
    __obj: *mut *mut *mut WasmCode,
    __new_value: *mut *mut rt::c_void,
) -> *mut *mut WasmCode {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<*mut WasmCode>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_WellKnownImport_ptr_mutrtcvoid(
    __obj: *mut *mut WellKnownImport,
    __new_value: *mut *mut rt::c_void,
) -> *mut WellKnownImport {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<WellKnownImport>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Sampler_ptr_ptr_mutrtcvoid(
    __obj: *mut *mut *mut Sampler,
    __new_value: *mut *mut rt::c_void,
) -> *mut *mut Sampler {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<*mut Sampler>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_eec4(
    __obj: *mut *mut PrivatePropertyMirror,
    __new_value: *mut *mut rt::c_void,
) -> *mut PrivatePropertyMirror {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<PrivatePropertyMirror>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_String16_ptr_mutrtcvoid(
    __obj: *mut *mut String16,
    __new_value: *mut *mut rt::c_void,
) -> *mut String16 {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<String16>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_V8URLBreakpoint_ptr_mutrtcvoid(
    __obj: *mut *mut V8URLBreakpoint,
    __new_value: *mut *mut rt::c_void,
) -> *mut V8URLBreakpoint {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<V8URLBreakpoint>();
    old_value
}

#[inline]
pub unsafe fn exchange_const_Block_ptr_mutrtcvoid(
    __obj: *mut *const Block,
    __new_value: *mut *mut rt::c_void,
) -> *const Block {
    __exchange_const_Block_ptr_mutrtcvoid(__obj, __new_value)
}

#[inline]
pub unsafe fn __Cr_exchange_Segment_ptr_mutrtcvoid_Segment_ptr_ref_mutrtcvoid_ref_42_3c560(
    __obj: *mut *mut Worklist_EphemeronPairItem_64_Segment,
    __new_value: *mut *mut rt::c_void,
) -> *mut Worklist_EphemeronPairItem_64_Segment {
    __Cr___exchange_Segment_ptr_mutrtcvoid_Segment_ptr_ref_mutrtcvoid_ref_32_c7e75(__obj, __new_value)
}

#[inline]
pub unsafe fn __Cr_exchange_Segment_ptr_mutrtcvoid_Segment_ptr_ref_mutrtcvoid_ref_42_8ce74(
    __obj: *mut *mut Worklist_Ephemeron_64_Segment,
    __new_value: *mut *mut rt::c_void,
) -> *mut Worklist_Ephemeron_64_Segment {
    __Cr___exchange_Segment_ptr_mutrtcvoid_Segment_ptr_ref_mutrtcvoid_ref_32_c60db(__obj, __new_value)
}

#[inline]
pub unsafe fn __Cr_exchange_Segment_ptr_mutrtcvoid_Segment_ptr_ref_mutrtcvoid_ref_42_1351c(
    __obj: *mut *mut Worklist_Tagged_HeapObject_64_Segment,
    __new_value: *mut *mut rt::c_void,
) -> *mut Worklist_Tagged_HeapObject_64_Segment {
    __Cr___exchange_Segment_ptr_mutrtcvoid_Segment_ptr_ref_mutrtcvoid_ref_32_e67ed(__obj, __new_value)
}

#[inline]
pub unsafe fn exchange_i32_i32(__obj: *mut i32, __new_value: i32) -> i32 { __exchange_i32_i32(__obj, __new_value) }

#[inline]
pub unsafe fn exchange_4076(
    ret: *mut __Cr_optional_PendingSplice_15152,
    __obj: *mut __Cr_optional_PendingSplice_15152,
    __new_value: *mut __Cr_optional_PendingSplice_15152,
) {
    __exchange_13b9(ret, __obj, __new_value);
}

#[inline]
pub unsafe fn exchange_6b8a(
    ret: *mut vector_Handle_HeapObject,
    __obj: *mut vector_Handle_HeapObject,
    __new_value: *mut vector_Handle_HeapObject,
) {
    __exchange_a25a(ret, __obj, __new_value);
}

#[inline]
pub unsafe fn exchange_0f06(
    ret: *mut vector_DeferredCodeInfo_ptr,
    __obj: *mut vector_DeferredCodeInfo_ptr,
    __new_value: *mut vector_DeferredCodeInfo_ptr,
) {
    __exchange_e950(ret, __obj, __new_value);
}

#[inline]
pub unsafe fn exchange_u32_i32(__obj: *mut u32, __new_value: i32) -> u32 { __exchange_u32_i32(__obj, __new_value) }

#[inline]
pub unsafe fn exchange_usize_ptr_mutrtcvoid(__obj: *mut *mut usize, __new_value: *mut *mut rt::c_void) -> *mut usize {
    __exchange_usize_ptr_mutrtcvoid(__obj, __new_value)
}

#[inline]
pub unsafe fn exchange_usize_i32(__obj: *mut usize, __new_value: i32) -> usize {
    __exchange_usize_i32(__obj, __new_value)
}

#[inline]
pub unsafe fn exchange_usize_usize_ref(__obj: *mut usize, __new_value: usize) -> usize {
    __exchange_usize_usize_ref(__obj, __new_value)
}

#[inline]
pub unsafe fn exchange_78d3(
    __obj: *mut DirectHandle_InternalizedString,
    __new_value: DirectHandle_InternalizedString,
) -> DirectHandle_InternalizedString {
    __exchange_99b5(__obj, __new_value)
}

#[inline]
pub unsafe fn exchange_MutablePage_ptr_mutrtcvoid(
    __obj: *mut *mut MutablePage,
    __new_value: *mut *mut rt::c_void,
) -> *mut MutablePage {
    __exchange_MutablePage_ptr_mutrtcvoid(__obj, __new_value)
}

#[inline]
pub unsafe fn exchange_3904(
    __obj: *mut *mut OptimizingCompileDispatcher,
    __new_value: *mut OptimizingCompileDispatcher,
) -> *mut OptimizingCompileDispatcher {
    __exchange_e290(__obj, __new_value)
}

#[inline]
pub unsafe fn exchange_e872(
    __obj: *mut RegListBase_Register,
    __new_value: RegListBase_Register,
) -> RegListBase_Register {
    __exchange_ce67(__obj, __new_value)
}

#[inline]
pub unsafe fn exchange_259f(
    __obj: *mut RegListBase_XMMRegister,
    __new_value: RegListBase_XMMRegister,
) -> RegListBase_XMMRegister {
    __exchange_0b74(__obj, __new_value)
}

#[inline]
pub unsafe fn exchange_LoopInfo_LoopInfo(ret: *mut LoopInfo, __obj: *mut LoopInfo, __new_value: *mut LoopInfo) {
    __exchange_LoopInfo_LoopInfo(ret, __obj, __new_value);
}

#[inline]
pub unsafe fn __Cr_exchange_GapMoveTargets_GapMoveTargets_GapMoveTargets_ref_GapMoveTargets_ref_42_56e64(
    ret: *mut ParallelMoveResolver_Register_0_GapMoveTargets,
    __obj: *mut ParallelMoveResolver_Register_0_GapMoveTargets,
    __new_value: *mut ParallelMoveResolver_Register_0_GapMoveTargets,
) {
    __Cr___exchange_GapMoveTargets_GapMoveTargets_GapMoveTargets_ref_GapMoveTargets_ref_32_18f06(
        ret,
        __obj,
        __new_value,
    );
}

#[inline]
pub unsafe fn __Cr_exchange_GapMoveTargets_GapMoveTargets_GapMoveTargets_ref_GapMoveTargets_ref_42_75292(
    ret: *mut ParallelMoveResolver_Register_1_GapMoveTargets,
    __obj: *mut ParallelMoveResolver_Register_1_GapMoveTargets,
    __new_value: *mut ParallelMoveResolver_Register_1_GapMoveTargets,
) {
    __Cr___exchange_GapMoveTargets_GapMoveTargets_GapMoveTargets_ref_GapMoveTargets_ref_32_36e93(
        ret,
        __obj,
        __new_value,
    );
}

#[inline]
pub unsafe fn __Cr_exchange_GapMoveTargets_GapMoveTargets_GapMoveTargets_ref_GapMoveTargets_ref_42_1b3e3(
    ret: *mut ParallelMoveResolver_XMMRegister_0_GapMoveTargets,
    __obj: *mut ParallelMoveResolver_XMMRegister_0_GapMoveTargets,
    __new_value: *mut ParallelMoveResolver_XMMRegister_0_GapMoveTargets,
) {
    __Cr___exchange_GapMoveTargets_GapMoveTargets_GapMoveTargets_ref_GapMoveTargets_ref_32_ac5ac(
        ret,
        __obj,
        __new_value,
    );
}
