// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/identity.h

use crate::include::cppgc::persistent::BasicPersistent_MicrotaskQueue_1c92;
use crate::include::v8_internal::ExternalPointerTag;
use crate::include::v8_local_handle::MaybeLocal_Value;
use crate::include::v8_unwinder::MemoryRange;
use crate::lib::__functional::identity::{__identity, identity};
use crate::lib::__memory::shared_ptr::__Cr_shared_ptr_BackingStore_908c5;
use crate::lib::__utility::pair::pair_i32_i32;
use crate::lib::string::string;
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::compiler::TurbofanCompilationJob;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::backend::instruction::{Instruction, InstructionOperand, RpoNumber};
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
use crate::src::compiler::backend::register_allocator::{
    LiveRange, SpillRange, TopLevelLiveRange, UseInterval, UsePosition,
};
use crate::src::compiler::heap_refs::{MapRef, ObjectData};
use crate::src::compiler::node::Node;
use crate::src::compiler::turbofan_graph::GraphDecorator;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{EffectHandler, SwitchOp_Case};
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher_Job;
use crate::src::copies::lib::__memory::unique_ptr::{
    unique_ptr_CompilationEventCallback, unique_ptr_CpuProfile, unique_ptr_HeapSnapshot,
    unique_ptr_array_PersistentNode_256,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_const_Node_ptr_FieldInfo_6db4b, __Cr_pair_fn_void_ptr_77475, __Cr_pair_fn_void_ptr_b2c61,
    __Cr_pair_span_const_u8_member_022b3, __Cr_pair_span_const_u8_member_1a949, __Cr_pair_span_const_u8_member_1bc98,
    __Cr_pair_span_const_u8_member_220ec, __Cr_pair_span_const_u8_member_5423f, __Cr_pair_span_const_u8_member_f376f,
    pair_InstanceType_MapRef, pair_String16_5977, pair_const_Node_ptr_89b7, pair_const_usize_u32,
    pair_const_void_ptr_const_void_ptr, pair_i32_Node_ptr, pair_i32_V8StackTraceId, pair_span_const_u8_f2cd,
    pair_span_const_u8_span_const_u8, pair_u32_u32,
};
use crate::src::copies::lib::tuple::tuple_ValueNode_ptr_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags_impl::Flag;
use crate::src::heap::allocation_observer::AllocationCounter_AllocationObserverCounter;
use crate::src::heap::base::worklist::Worklist_Tagged_HeapObject_64_Local;
use crate::src::heap::cppgc_internal::free_list::FreeList_Entry;
use crate::src::heap::cppgc_internal::heap_base::{HeapBase, MoveListener};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizer;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector_AllocationObserver;
use crate::src::heap::cppgc_internal::sweeper::{Sweeper_SweepingOnMutatorThreadObserver, SweepingState};
use crate::src::heap::gc_callbacks::{GCCallbacksInSafepoint_CallbackData, GCCallbacks_CallbackData, GCRootsProvider};
use crate::src::heap::heap::HeapObjectAllocationTracker;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::marking_worklist::ContextWorklistPair;
use crate::src::heap::memory_pool::{MemoryPool_PooledVirtualMemory, PooledPage};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl_CachedScript;
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl_HeapSnapshotTask;
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::code_events::LogEventListener;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_graph::MaglevLoopPeelInfo;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::maglev_loop_peeler::MaglevLoopPeeler_ExitEdge;
use crate::src::maglev::maglev_regalloc::StraightForwardRegisterAllocator_SpillSlotInfo;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::profiler::profile_generator::{CpuProfile_SampleInfo, SourcePositionTable_SourcePositionTuple};
use crate::src::regexp::regexp_ast::Tree;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData_BuiltinLookupEntry;
use crate::src::snapshot::sort_builtins::Cluster;
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
use crate::src::wasm::canonical_types::TypeCanonicalizer_CanonicalType;
use crate::src::wasm::function_body_decoder_impl::CatchCase;
use crate::src::wasm::value_type::{CanonicalValueType, ValueType};
use crate::src::wasm::wasm_debug::{DebugSideTable_Entry, DebugSideTable_Entry_Value};
use crate::src::wasm::wasm_engine::WeakScriptHandle;
use crate::src::wasm::wasm_module::{WasmExport, WasmMemory};
use crate::src::wasm::wasm_module_builder::WasmModuleBuilder_WasmDataSegment;
use crate::src::zone::zone::Zone;
use crate::third_party::inspector_protocol::crdtp::protocol_core::DeserializerDescriptor_Field;

impl __identity {
    #[inline]
    pub unsafe fn __Cr_call_i8_ref_i8_ref_const_29_48461(self, __t: *mut i8) -> *mut i8 { __t }

    #[inline]
    pub unsafe fn call_bool_ref(self, __t: *const bool) -> *const bool { __t }

    #[inline]
    pub unsafe fn __Cr_call_i8_ptr_ref_i8_ptr_ref_const_29_878b3(self, __t: *const *const i8) -> *const *const i8 {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_u16_ref_u16_ref_const_29_c2305(self, __t: *const u16) -> *const u16 { __t }

    #[inline]
    pub unsafe fn __Cr_call_HeapObjectHeader_ptr_ref_HeapObjectHeader_ptr_ref_const_29_300cb(
        self,
        __t: *const *const HeapObjectHeader,
    ) -> *const *const HeapObjectHeader {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_i32_ref_i32_ref_const_29_d1993(self, __t: *const i32) -> *const i32 { __t }

    #[inline]
    pub unsafe fn call_pair_const_usize_u32_ref(self, __t: *const pair_const_usize_u32) -> *const pair_const_usize_u32 {
        __t
    }

    #[inline]
    pub unsafe fn call_0701(
        self,
        __t: *const pair_const_void_ptr_const_void_ptr,
    ) -> *const pair_const_void_ptr_const_void_ptr {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_pair_i32_i32_ref_pair_i32_i32_ref_const_29_fdb26(
        self,
        __t: *const pair_i32_i32,
    ) -> *const pair_i32_i32 {
        __t
    }

    #[inline]
    pub unsafe fn call_pair_i32_V8StackTraceId_ref(
        self,
        __t: *const pair_i32_V8StackTraceId,
    ) -> *const pair_i32_V8StackTraceId {
        __t
    }

    #[inline]
    pub unsafe fn call_3524(
        self,
        __t: *const pair_span_const_u8_span_const_u8,
    ) -> *const pair_span_const_u8_span_const_u8 {
        __t
    }

    #[inline]
    pub unsafe fn call_1e00(self, __t: *const pair_span_const_u8_f2cd) -> *const pair_span_const_u8_f2cd { __t }

    #[inline]
    pub unsafe fn __Cr_call_pair_span_const_u8_member_ref_pair_span_const_u8_member_ref_const_29_563fb(
        self,
        __t: *const __Cr_pair_span_const_u8_member_5423f,
    ) -> *const __Cr_pair_span_const_u8_member_5423f {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_pair_span_const_u8_member_ref_pair_span_const_u8_member_ref_const_29_bc360(
        self,
        __t: *const __Cr_pair_span_const_u8_member_1a949,
    ) -> *const __Cr_pair_span_const_u8_member_1a949 {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_pair_span_const_u8_member_ref_pair_span_const_u8_member_ref_const_29_5ad16(
        self,
        __t: *const __Cr_pair_span_const_u8_member_f376f,
    ) -> *const __Cr_pair_span_const_u8_member_f376f {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_pair_span_const_u8_member_ref_pair_span_const_u8_member_ref_const_29_bf2e5(
        self,
        __t: *const __Cr_pair_span_const_u8_member_220ec,
    ) -> *const __Cr_pair_span_const_u8_member_220ec {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_pair_span_const_u8_member_ref_pair_span_const_u8_member_ref_const_29_f644b(
        self,
        __t: *const __Cr_pair_span_const_u8_member_1bc98,
    ) -> *const __Cr_pair_span_const_u8_member_1bc98 {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_pair_span_const_u8_member_ref_pair_span_const_u8_member_ref_const_29_5ec1b(
        self,
        __t: *const __Cr_pair_span_const_u8_member_022b3,
    ) -> *const __Cr_pair_span_const_u8_member_022b3 {
        __t
    }

    #[inline]
    pub unsafe fn call_pair_u32_u32_ref(self, __t: *const pair_u32_u32) -> *const pair_u32_u32 { __t }

    #[inline]
    pub unsafe fn call_eeee(self, __t: *const pair_const_Node_ptr_89b7) -> *const pair_const_Node_ptr_89b7 { __t }

    #[inline]
    pub unsafe fn call_b08b(
        self,
        __t: *const __Cr_pair_const_Node_ptr_FieldInfo_6db4b,
    ) -> *const __Cr_pair_const_Node_ptr_FieldInfo_6db4b {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_const_29_21579(self, __t: *const string) -> *const string { __t }

    #[inline]
    pub unsafe fn call_tuple_ValueNode_ptr_i32_ref(
        self,
        __t: *const tuple_ValueNode_ptr_i32,
    ) -> *const tuple_ValueNode_ptr_i32 {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_u8_ref_u8_ref_const_29_e24c5(self, __t: *const u8) -> *const u8 { __t }

    #[inline]
    pub unsafe fn __Cr_call_u32_ref_u32_ref_const_29_9bb7a(self, __t: *const u32) -> *const u32 { __t }

    #[inline]
    pub unsafe fn __Cr_call_usize_ref_usize_ref_const_29_fd476(self, __t: *const usize) -> *const usize { __t }

    #[inline]
    pub unsafe fn __Cr_call_u16_ref_u16_ref_const_29_ce735(self, __t: *const u16) -> *const u16 { __t }

    #[inline]
    pub unsafe fn __Cr_call_MemoryRange_ref_MemoryRange_ref_const_29_d83fa(
        self,
        __t: *const MemoryRange,
    ) -> *const MemoryRange {
        __t
    }

    #[inline]
    pub unsafe fn call_Builtin_ref(self, __t: *const Builtin) -> *const Builtin { __t }

    #[inline]
    pub unsafe fn __Cr_call_ContextWorklistPair_ref_ContextWorklistPair_ref_const_29_4a61c(
        self,
        __t: *const ContextWorklistPair,
    ) -> *const ContextWorklistPair {
        __t
    }

    #[inline]
    pub unsafe fn call_ElementsKind_ref(self, __t: *const ElementsKind) -> *const ElementsKind { __t }

    #[inline]
    pub unsafe fn call_BuiltinLookupEntry_ref(
        self,
        __t: *const EmbeddedData_BuiltinLookupEntry,
    ) -> *const EmbeddedData_BuiltinLookupEntry {
        __t
    }

    #[inline]
    pub unsafe fn call_ExternalPointerTag_ref(self, __t: *const ExternalPointerTag) -> *const ExternalPointerTag { __t }

    #[inline]
    pub unsafe fn call_SourcePositionTuple_ref(
        self,
        __t: *const SourcePositionTable_SourcePositionTuple,
    ) -> *const SourcePositionTable_SourcePositionTuple {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_MapRef_ref_MapRef_ref_const_29_9d7b8(self, __t: *const MapRef) -> *const MapRef { __t }

    #[inline]
    pub unsafe fn __Cr_call_UseInterval_ref_UseInterval_ref_const_29_dec2a(
        self,
        __t: *const UseInterval,
    ) -> *const UseInterval {
        __t
    }

    #[inline]
    pub unsafe fn call_OpIndex_ref(self, __t: *const OpIndex) -> *const OpIndex { __t }

    #[inline]
    pub unsafe fn __Cr_call_BasicBlock_ptr_ref_BasicBlock_ptr_ref_const_29_9c202(
        self,
        __t: *const *const BasicBlock,
    ) -> *const *const BasicBlock {
        __t
    }

    #[inline]
    pub unsafe fn call_TrappingInstructionData_ref(
        self,
        __t: *const TrappingInstructionData,
    ) -> *const TrappingInstructionData {
        __t
    }

    #[inline]
    pub unsafe fn call_CanonicalValueType_ref(self, __t: *const CanonicalValueType) -> *const CanonicalValueType { __t }

    #[inline]
    pub unsafe fn call_Entry_ref(self, __t: *const DebugSideTable_Entry) -> *const DebugSideTable_Entry { __t }

    #[inline]
    pub unsafe fn call_Value_ref(self, __t: *const DebugSideTable_Entry_Value) -> *const DebugSideTable_Entry_Value {
        __t
    }

    #[inline]
    pub unsafe fn call_CanonicalType_ref(
        self,
        __t: *const TypeCanonicalizer_CanonicalType,
    ) -> *const TypeCanonicalizer_CanonicalType {
        __t
    }

    #[inline]
    pub unsafe fn call_ValueType_ref(self, __t: *const ValueType) -> *const ValueType { __t }

    #[inline]
    pub unsafe fn call_WasmMemory_ref(self, __t: *const WasmMemory) -> *const WasmMemory { __t }

    #[inline]
    pub unsafe fn call_WasmDataSegment_ref(
        self,
        __t: *const WasmModuleBuilder_WasmDataSegment,
    ) -> *const WasmModuleBuilder_WasmDataSegment {
        __t
    }

    #[inline]
    pub unsafe fn call_Field_ref(
        self,
        __t: *const DeserializerDescriptor_Field,
    ) -> *const DeserializerDescriptor_Field {
        __t
    }

    #[inline]
    pub unsafe fn call_SweepingState_ref(self, __t: *mut SweepingState) -> *mut SweepingState { __t }

    #[inline]
    pub unsafe fn __Cr_call_BasePage_ptr_ref_BasePage_ptr_ref_const_29_c3380(
        self,
        __t: *mut *mut BasePage,
    ) -> *mut *mut BasePage {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_BasePage_ptr_ref_BasePage_ptr_ref_const_29_f828d(
        self,
        __t: *const *mut BasePage,
    ) -> *const *mut BasePage {
        __t
    }

    #[inline]
    pub unsafe fn call_0507(
        self,
        __t: *mut BasicPersistent_MicrotaskQueue_1c92,
    ) -> *mut BasicPersistent_MicrotaskQueue_1c92 {
        __t
    }

    #[inline]
    pub unsafe fn call_Entry_ptr_ref(self, __t: *const *mut FreeList_Entry) -> *const *mut FreeList_Entry { __t }

    #[inline]
    pub unsafe fn __Cr_call_HeapBase_ptr_ref_HeapBase_ptr_ref_const_29_936fd(
        self,
        __t: *mut *mut HeapBase,
    ) -> *mut *mut HeapBase {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_HeapObjectHeader_ptr_ref_HeapObjectHeader_ptr_ref_const_29_fa50f(
        self,
        __t: *const *mut HeapObjectHeader,
    ) -> *const *mut HeapObjectHeader {
        __t
    }

    #[inline]
    pub unsafe fn call_MoveListener_ptr_ref(self, __t: *mut *mut MoveListener) -> *mut *mut MoveListener { __t }

    #[inline]
    pub unsafe fn call_PreFinalizer_ref(self, __t: *mut PreFinalizer) -> *mut PreFinalizer { __t }

    #[inline]
    pub unsafe fn call_AllocationObserver_ptr_ref(
        self,
        __t: *mut *mut StatsCollector_AllocationObserver,
    ) -> *mut *mut StatsCollector_AllocationObserver {
        __t
    }

    #[inline]
    pub unsafe fn call_8589(
        self,
        __t: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    ) -> *mut *mut Sweeper_SweepingOnMutatorThreadObserver {
        __t
    }

    #[inline]
    pub unsafe fn call_f64_ref(self, __t: *mut f64) -> *mut f64 { __t }

    #[inline]
    pub unsafe fn call_f32_ref(self, __t: *mut f32) -> *mut f32 { __t }

    #[inline]
    pub unsafe fn call_Local_ref(
        self,
        __t: *mut Worklist_Tagged_HeapObject_64_Local,
    ) -> *mut Worklist_Tagged_HeapObject_64_Local {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_i32_ref_i32_ref_const_29_ec92c(self, __t: *mut i32) -> *mut i32 { __t }

    #[inline]
    pub unsafe fn call_i32(self, __t: *mut i32) -> *mut i32 { __t }

    #[inline]
    pub unsafe fn call_pair_i32_Node_ptr_ref(self, __t: *mut pair_i32_Node_ptr) -> *mut pair_i32_Node_ptr { __t }

    #[inline]
    pub unsafe fn call_2995(self, __t: *mut pair_span_const_u8_span_const_u8) -> *mut pair_span_const_u8_span_const_u8 {
        __t
    }

    #[inline]
    pub unsafe fn call_268e(self, __t: *mut pair_span_const_u8_f2cd) -> *mut pair_span_const_u8_f2cd { __t }

    #[inline]
    pub unsafe fn call_pair_InstanceType_MapRef_ref(
        self,
        __t: *mut pair_InstanceType_MapRef,
    ) -> *mut pair_InstanceType_MapRef {
        __t
    }

    #[inline]
    pub unsafe fn call_fe7a(self, __t: *mut pair_String16_5977) -> *mut pair_String16_5977 { __t }

    #[inline]
    pub unsafe fn __Cr_call_pair_fn_void_ptr_ref_pair_fn_void_ptr_ref_const_29_0b71b(
        self,
        __t: *mut __Cr_pair_fn_void_ptr_b2c61,
    ) -> *mut __Cr_pair_fn_void_ptr_b2c61 {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_pair_fn_void_ptr_ref_pair_fn_void_ptr_ref_const_29_be7ab(
        self,
        __t: *mut __Cr_pair_fn_void_ptr_77475,
    ) -> *mut __Cr_pair_fn_void_ptr_77475 {
        __t
    }

    #[inline]
    pub unsafe fn call_shared_ptr_BackingStore_ref(
        self,
        __t: *mut __Cr_shared_ptr_BackingStore_908c5,
    ) -> *mut __Cr_shared_ptr_BackingStore_908c5 {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_const_29_8b566(self, __t: *mut string) -> *mut string { __t }

    #[inline]
    pub unsafe fn call_72c4(
        self,
        __t: *mut unique_ptr_array_PersistentNode_256,
    ) -> *mut unique_ptr_array_PersistentNode_256 {
        __t
    }

    #[inline]
    pub unsafe fn call_unique_ptr_CpuProfile_ref(self, __t: *mut unique_ptr_CpuProfile) -> *mut unique_ptr_CpuProfile {
        __t
    }

    #[inline]
    pub unsafe fn call_unique_ptr_HeapSnapshot_ref(
        self,
        __t: *mut unique_ptr_HeapSnapshot,
    ) -> *mut unique_ptr_HeapSnapshot {
        __t
    }

    #[inline]
    pub unsafe fn call_bb3a(
        self,
        __t: *mut unique_ptr_CompilationEventCallback,
    ) -> *mut unique_ptr_CompilationEventCallback {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_u8_ref_u8_ref_const_29_19c9f(self, __t: *mut u8) -> *mut u8 { __t }

    #[inline]
    pub unsafe fn __Cr_call_u32_ref_u32_ref_const_29_e998e(self, __t: *mut u32) -> *mut u32 { __t }

    #[inline]
    pub unsafe fn __Cr_call_usize_ref_usize_ref_const_29_bcda7(self, __t: *mut usize) -> *mut usize { __t }

    #[inline]
    pub unsafe fn call_MaybeLocal_Value_ref(self, __t: *mut MaybeLocal_Value) -> *mut MaybeLocal_Value { __t }

    #[inline]
    pub unsafe fn call_AllocationObserverCounter_ref(
        self,
        __t: *mut AllocationCounter_AllocationObserverCounter,
    ) -> *mut AllocationCounter_AllocationObserverCounter {
        __t
    }

    #[inline]
    pub unsafe fn call_Cluster_ptr_ref(self, __t: *mut *mut Cluster) -> *mut *mut Cluster { __t }

    #[inline]
    pub unsafe fn __Cr_call_ContextWorklistPair_ref_ContextWorklistPair_ref_const_29_45644(
        self,
        __t: *mut ContextWorklistPair,
    ) -> *mut ContextWorklistPair {
        __t
    }

    #[inline]
    pub unsafe fn call_SampleInfo_ref(self, __t: *mut CpuProfile_SampleInfo) -> *mut CpuProfile_SampleInfo { __t }

    #[inline]
    pub unsafe fn call_Flag_ref(self, __t: *mut Flag) -> *mut Flag { __t }

    #[inline]
    pub unsafe fn __Cr_call_CallbackData_ref_CallbackData_ref_const_29_a009e(
        self,
        __t: *mut GCCallbacks_CallbackData,
    ) -> *mut GCCallbacks_CallbackData {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_CallbackData_ref_CallbackData_ref_const_29_f56f5(
        self,
        __t: *mut GCCallbacksInSafepoint_CallbackData,
    ) -> *mut GCCallbacksInSafepoint_CallbackData {
        __t
    }

    #[inline]
    pub unsafe fn call_GCRootsProvider_ptr_ref(self, __t: *mut *mut GCRootsProvider) -> *mut *mut GCRootsProvider {
        __t
    }

    #[inline]
    pub unsafe fn call_3593(self, __t: *mut *mut HeapObjectAllocationTracker) -> *mut *mut HeapObjectAllocationTracker {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_Isolate_ptr_ref_Isolate_ptr_ref_const_29_f3500(
        self,
        __t: *mut *mut Isolate,
    ) -> *mut *mut Isolate {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_Isolate_ptr_ref_Isolate_ptr_ref_const_29_cc07e(
        self,
        __t: *const *mut Isolate,
    ) -> *const *mut Isolate {
        __t
    }

    #[inline]
    pub unsafe fn call_LargePage_ptr_ref(self, __t: *mut *mut LargePage) -> *mut *mut LargePage { __t }

    #[inline]
    pub unsafe fn call_Job_ptr_ref(
        self,
        __t: *mut *mut LazyCompileDispatcher_Job,
    ) -> *mut *mut LazyCompileDispatcher_Job {
        __t
    }

    #[inline]
    pub unsafe fn call_LogEventListener_ptr_ref(self, __t: *mut *mut LogEventListener) -> *mut *mut LogEventListener {
        __t
    }

    #[inline]
    pub unsafe fn call_MachineType_ref(self, __t: *mut MachineType) -> *mut MachineType { __t }

    #[inline]
    pub unsafe fn call_PooledVirtualMemory_ref(
        self,
        __t: *mut MemoryPool_PooledVirtualMemory,
    ) -> *mut MemoryPool_PooledVirtualMemory {
        __t
    }

    #[inline]
    pub unsafe fn call_MutablePage_ptr_ref(self, __t: *mut *mut MutablePage) -> *mut *mut MutablePage { __t }

    #[inline]
    pub unsafe fn call_NormalPage_ptr_ref(self, __t: *mut *mut NormalPage) -> *mut *mut NormalPage { __t }

    #[inline]
    pub unsafe fn call_NormalPage_ptr(self, __t: *mut *mut NormalPage) -> *mut *mut NormalPage { __t }

    #[inline]
    pub unsafe fn call_PooledPage_ref(self, __t: *mut PooledPage) -> *mut PooledPage { __t }

    #[inline]
    pub unsafe fn call_TurbofanCompilationJob_ptr_ref(
        self,
        __t: *mut *mut TurbofanCompilationJob,
    ) -> *mut *mut TurbofanCompilationJob {
        __t
    }

    #[inline]
    pub unsafe fn call_Zone_ptr_ref(self, __t: *mut *mut Zone) -> *mut *mut Zone { __t }

    #[inline]
    pub unsafe fn call_CaseInfo_ref(self, __t: *mut CaseInfo) -> *mut CaseInfo { __t }

    #[inline]
    pub unsafe fn call_GraphDecorator_ptr_ref(self, __t: *mut *mut GraphDecorator) -> *mut *mut GraphDecorator { __t }

    #[inline]
    pub unsafe fn call_Instruction_ptr_ref(self, __t: *mut *mut Instruction) -> *mut *mut Instruction { __t }

    #[inline]
    pub unsafe fn __Cr_call_InstructionOperand_ref_InstructionOperand_ref_const_29_47599(
        self,
        __t: *mut InstructionOperand,
    ) -> *mut InstructionOperand {
        __t
    }

    #[inline]
    pub unsafe fn call_ScheduleGraphNode_ptr_ref(
        self,
        __t: *mut *mut InstructionScheduler_ScheduleGraphNode,
    ) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
        __t
    }

    #[inline]
    pub unsafe fn call_LiveRange_ptr_ref(self, __t: *mut *mut LiveRange) -> *mut *mut LiveRange { __t }

    #[inline]
    pub unsafe fn __Cr_call_MapRef_ref_MapRef_ref_const_29_9bbfc(self, __t: *mut MapRef) -> *mut MapRef { __t }

    #[inline]
    pub unsafe fn call_MapRef(self, __t: *mut MapRef) -> *mut MapRef { __t }

    #[inline]
    pub unsafe fn call_Node_ptr(self, __t: *mut *mut Node) -> *mut *mut Node { __t }

    #[inline]
    pub unsafe fn call_ObjectData_ptr_ref(self, __t: *mut *mut ObjectData) -> *mut *mut ObjectData { __t }

    #[inline]
    pub unsafe fn call_RpoNumber_ref(self, __t: *mut RpoNumber) -> *mut RpoNumber { __t }

    #[inline]
    pub unsafe fn call_SpillRange_ptr_ref(self, __t: *mut *mut SpillRange) -> *mut *mut SpillRange { __t }

    #[inline]
    pub unsafe fn call_TopLevelLiveRange_ptr_ref(
        self,
        __t: *mut *mut TopLevelLiveRange,
    ) -> *mut *mut TopLevelLiveRange {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_UseInterval_ref_UseInterval_ref_const_29_5164e(
        self,
        __t: *mut UseInterval,
    ) -> *mut UseInterval {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_UsePosition_ptr_ref_UsePosition_ptr_ref_const_29_e3b10(
        self,
        __t: *mut *mut UsePosition,
    ) -> *mut *mut UsePosition {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_UsePosition_ptr_ref_UsePosition_ptr_ref_const_29_63a3f(
        self,
        __t: *const *mut UsePosition,
    ) -> *const *mut UsePosition {
        __t
    }

    #[inline]
    pub unsafe fn __Cr_call_Block_ptr_ref_Block_ptr_ref_const_29_45d2f(
        self,
        __t: *const *mut Block,
    ) -> *const *mut Block {
        __t
    }

    #[inline]
    pub unsafe fn call_EffectHandler_ref(self, __t: *mut EffectHandler) -> *mut EffectHandler { __t }

    #[inline]
    pub unsafe fn call_Case_ref(self, __t: *mut SwitchOp_Case) -> *mut SwitchOp_Case { __t }

    #[inline]
    pub unsafe fn __Cr_call_BasicBlock_ptr_ref_BasicBlock_ptr_ref_const_29_8ffa4(
        self,
        __t: *mut *mut BasicBlock,
    ) -> *mut *mut BasicBlock {
        __t
    }

    #[inline]
    pub unsafe fn call_MaglevLoopPeelInfo_ref(self, __t: *mut MaglevLoopPeelInfo) -> *mut MaglevLoopPeelInfo { __t }

    #[inline]
    pub unsafe fn __Cr_call_Node_ptr_ref_Node_ptr_ref_const_29_f7881(
        self,
        __t: *mut *mut crate::src::maglev::maglev_ir::Node,
    ) -> *mut *mut crate::src::maglev::maglev_ir::Node {
        __t
    }

    #[inline]
    pub unsafe fn call_SpillSlotInfo_ref(
        self,
        __t: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
    ) -> *mut StraightForwardRegisterAllocator_SpillSlotInfo {
        __t
    }

    #[inline]
    pub unsafe fn call_Tree_ptr_ref(self, __t: *mut *mut Tree) -> *mut *mut Tree { __t }

    #[inline]
    pub unsafe fn call_WeakScriptHandle_ref(self, __t: *mut WeakScriptHandle) -> *mut WeakScriptHandle { __t }

    #[inline]
    pub unsafe fn call_CatchCase_ref(self, __t: *mut CatchCase) -> *mut CatchCase { __t }

    #[inline]
    pub unsafe fn call_WasmExport_ref(self, __t: *mut WasmExport) -> *mut WasmExport { __t }

    #[inline]
    pub unsafe fn call_Sampler_ptr_ref(self, __t: *mut *mut Sampler) -> *mut *mut Sampler { __t }

    #[inline]
    pub unsafe fn call_String16_ref(self, __t: *mut String16) -> *mut String16 { __t }

    #[inline]
    pub unsafe fn call_CachedScript_ref(
        self,
        __t: *mut V8DebuggerAgentImpl_CachedScript,
    ) -> *mut V8DebuggerAgentImpl_CachedScript {
        __t
    }

    #[inline]
    pub unsafe fn call_HeapSnapshotTask_ptr_ref(
        self,
        __t: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    ) -> *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask {
        __t
    }

    #[inline]
    pub unsafe fn call_fn_ref(
        self,
        __t: *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    ) -> *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)> {
        __t
    }
}

impl identity {
    #[inline]
    pub unsafe fn call_ExitEdge_ref(self, __t: *const MaglevLoopPeeler_ExitEdge) -> *const MaglevLoopPeeler_ExitEdge {
        __t
    }

    #[inline]
    pub unsafe fn call_isize_ref(self, __t: *mut isize) -> *mut isize { __t }

    #[inline]
    pub unsafe fn call_ValueNode_ptr_ref(self, __t: *mut *mut ValueNode) -> *mut *mut ValueNode { __t }
}
