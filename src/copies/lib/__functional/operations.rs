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

use crate::include::v8_platform::TracingController_TraceStateObserver;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185};
use crate::lib::__functional::operations::{equal_to, equal_to_string, less, less_i32, less_string};
use crate::lib::__memory::shared_ptr::{
    op_eq_91f0, op_eq_EvaluateCallback_84db, shared_ptr_EvaluateCallback, shared_ptr_WasmWrapperHandle,
};
use crate::lib::__utility::pair::pair_i32_i32;
use crate::lib::__variant::monostate::monostate;
use crate::lib::string::{
    op_cmp_i8_char_traits_i8_allocator_i8_string_ref, op_eq_i8_char_traits_i8_allocator_i8_string_ref, string,
};
use crate::lib::string_view::{__Cr_op_cmp_i8_char_traits_i8_string_view_string_view_766_26d96, string_view};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::scopes::Scope;
use crate::src::base::strong_alias::{JSDispatchHandle, op_eq_JSDispatchHandle_ref};
use crate::src::base::thread_id::ThreadId;
use crate::src::builtins::builtins::{Builtin, op_lt};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::external_reference::{ExternalReference, op_eq};
use crate::src::codegen::label::Label;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::signature::FunctionSig;
use crate::src::common::globals::{
    BranchHint, ConvertReceiverMode, CreateArgumentsType, ExternalArrayType, SilenceNanMode, WasmCodePointer,
};
use crate::src::compiler::backend::instruction::{InstructionOperand, RpoNumber};
use crate::src::compiler::backend::move_optimizer::MoveKey;
use crate::src::compiler::backend::register_allocator::TopLevelLiveRange;
use crate::src::compiler::common_operator::{
    AssertParameters, BranchParameters, DeoptimizeParameters, ExitMachineGraphParameters, IfValueParameters,
    LoadTrustedPointerParameters, ObjectStateInfo, ParameterInfo, RegionObservability, RelocatablePtrConstantInfo,
    SLVerifierHintParameters, SelectParameters, SparseInputMask, TrapId, TypedObjectStateInfo, TypedStateValueInfo,
    op_eq_AssertParameters_ref, op_eq_BranchParameters_ref, op_eq_DeoptimizeParameters,
    op_eq_ExitMachineGraphParameters_ref, op_eq_IfValueParameters_ref, op_eq_RelocatablePtrConstantInfo_ref,
    op_eq_SLVerifierHintParameters_ref, op_eq_SelectParameters_ref, op_eq_SparseInputMask_ref,
    op_eq_TypedStateValueInfo_ref,
};
use crate::src::compiler::escape_analysis::Variable;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::FrameStateInfo;
use crate::src::compiler::globals::{CheckForMinusZeroMode, StackCheckKind};
use crate::src::compiler::heap_refs::{HeapObjectRef, MapRef, ScopeInfoRef, SharedFunctionInfoRef};
use crate::src::compiler::js_operator::{
    CallForwardVarargsParameters, CallParameters, CallRuntimeParameters, CloneObjectParameters,
    ConstructForwardVarargsParameters, ConstructParameters, ContextAccess, CreateArrayIteratorParameters,
    CreateArrayParameters, CreateBoundFunctionParameters, CreateCollectionIteratorParameters,
    CreateFunctionContextParameters, CreateGeneratorObjectParameters, CreateLiteralParameters,
    DefineNamedOwnPropertyParameters, EmbeddedHintParameter, FeedbackParameter, ForInParameters, ForOfNextParameters,
    GetIteratorParameters, GetTemplateObjectParameters, JSWasmCallParameters, LoadGlobalParameters, NamedAccess,
    PropertyAccess, SetPrototypePropertiesParameters, StoreGlobalParameters, ToObjectMode,
    op_eq_CallRuntimeParameters_ref, op_eq_CloneObjectParameters_ref, op_eq_ConstructParameters_ref,
    op_eq_ContextAccess_ref, op_eq_CreateArrayIteratorParameters_ref, op_eq_CreateArrayParameters_ref,
    op_eq_CreateBoundFunctionParameters_ref, op_eq_CreateCollectionIteratorParameters_ref,
    op_eq_CreateFunctionContextParameters_ref, op_eq_CreateGeneratorObjectParameters_ref,
    op_eq_CreateLiteralParameters_ref, op_eq_DefineNamedOwnPropertyParameters_ref, op_eq_EmbeddedHintParameter_ref,
    op_eq_FeedbackParameter_ref, op_eq_ForInParameters_ref, op_eq_ForOfNextParameters_ref,
    op_eq_GetIteratorParameters_ref, op_eq_GetTemplateObjectParameters_ref, op_eq_JSWasmCallParameters_ref,
    op_eq_LoadGlobalParameters_ref, op_eq_NamedAccess_ref, op_eq_PropertyAccess_ref,
    op_eq_SetPrototypePropertiesParameters_ref, op_eq_StoreGlobalParameters_ref,
};
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::machine_operator::{
    AtomicLoadParameters, AtomicOpParameters, AtomicStoreParameters, LoadLaneParameters, LoadTransformParameters,
    S128ImmediateParameter, ShiftKind, StackSlotRepresentation, StoreLaneParameters, StorePairRepresentation,
    StoreRepresentation, TruncateKind, op_eq_16, op_eq_AtomicLoadParameters, op_eq_AtomicStoreParameters,
    op_eq_LoadLaneParameters, op_eq_LoadTransformParameters, op_eq_StackSlotRepresentation, op_eq_StoreLaneParameters,
    op_eq_StoreRepresentation,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::simplified_operator::{
    AllocateParameters, AssertNotNullParameters, BigIntOperationHint, BigIntOperationParameters, CheckBoundsParameters,
    CheckFloat64HoleParameters, CheckHomomorphicParameters, CheckIfParameters, CheckMapsParameters,
    CheckMinusZeroParameters, CheckParameters, CheckTaggedInputParameters, ElementAccess, ElementsTransition,
    ElementsTransitionWithMultipleSources, FastApiCallParameters, FieldAccess, GrowFastElementsParameters,
    LoadDictionaryFieldParameters, NewArgumentsElementsParameters, NumberOperationHint, NumberOperationParameters,
    ObjectAccess, SpeculativeBigIntAsNParameters, TransitionAndStoreElementParameters,
    TransitionAndStoreNonNumberElementParameters, TransitionAndStoreNumberElementParameters, WasmElementInfo,
    WasmFieldInfo, op_eq_AllocateParameters_ref, op_eq_AssertNotNullParameters_ref,
    op_eq_BigIntOperationParameters_ref, op_eq_CheckBoundsParameters_ref, op_eq_CheckFloat64HoleParameters_ref,
    op_eq_CheckHomomorphicParameters_ref, op_eq_CheckIfParameters_ref, op_eq_CheckMapsParameters_ref,
    op_eq_CheckMinusZeroParameters_ref, op_eq_CheckParameters_ref, op_eq_CheckTaggedInputParameters_ref,
    op_eq_ElementAccess_ref, op_eq_ElementsTransitionWithMultipleSources_ref, op_eq_ElementsTransition_ref,
    op_eq_FastApiCallParameters_ref, op_eq_GrowFastElementsParameters_ref, op_eq_LoadDictionaryFieldParameters_ref,
    op_eq_NewArgumentsElementsParameters_ref, op_eq_NumberOperationParameters_ref, op_eq_ObjectAccess_ref,
    op_eq_SpeculativeBigIntAsNParameters_ref, op_eq_TransitionAndStoreElementParameters_ref,
    op_eq_TransitionAndStoreNonNumberElementParameters_ref, op_eq_TransitionAndStoreNumberElementParameters_ref,
    op_eq_WasmElementInfo_ref, op_eq_WasmFieldInfo_ref,
};
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex, V_None_, V_String_};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::MemoryAddress;
use crate::src::compiler::turboshaft::operations::{LoadOp, Operation, Simd128ReplaceLaneOp};
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmMemoryAddress;
use crate::src::compiler::use_info::UseInfo;
use crate::src::compiler::wasm_compiler_definitions::WasmTypeCheckConfig;
use crate::src::copies::lib::__utility::pair::{
    op_eq_4aa6, op_eq_OpIndex_i32_OpIndex_i32, op_eq_ade7, op_eq_i32_i32_i32_i32, op_eq_i32_i8_i32_i8,
    op_eq_isize_i8_isize_i8, op_eq_u32_cffd, op_eq_u32_i32_u32_i32, pair_OpIndex_i32, pair_bce9, pair_d290,
    pair_i32_i8, pair_isize_i8,
};
use crate::src::copies::lib::tuple::{op_cmp_ValueNode_ptr_3f89, op_eq_ValueNode_ptr_51f4, tuple_ValueNode_ptr_i32};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::allocation_observer::AllocationObserver;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl;
use crate::src::inspector::v8_runtime_agent_impl::V8RuntimeAgentImpl;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_ir::{DeoptFrame, InlinedAllocation, NodeBase, PropertyKey, ValueNode, VirtualObject};
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::tagged::{
    Tagged_AccessorPair, Tagged_EphemeronHashTable, Tagged_HeapObject, Tagged_Map, Tagged_Object, Tagged_Smi,
    Tagged_SourceTextModule,
};
use crate::src::objects::type_hints::{BinaryOperationHint, CompareOperationHint};
use crate::src::profiler::sampling_heap_profiler::SamplingHeapProfiler_Sample;
use crate::src::regexp::regexp_bytecodes::Bytecode;
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::segmented_table::{
    SegmentedTable_63dc_Segment, SegmentedTable_6649_Segment, SegmentedTable_JSDispatchEntry_536870912_Segment,
    SegmentedTable_f810_Segment,
};
use crate::src::utils::boxed_float::Float64;
use crate::src::wasm::canonical_types::{TypeCanonicalizer_CanonicalGroup, TypeCanonicalizer_CanonicalSingletonGroup};
use crate::src::wasm::module_compiler::{
    AsyncCompileJob, CompilationUnitQueues_BigUnit, CompilationUnitQueues_NonblockingPriorityUnit,
};
use crate::src::wasm::struct_types::ArrayType;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCode};
use crate::src::wasm::wasm_engine::NativeModuleCache_Key;
use crate::src::wasm::wasm_import_wrapper_cache::ImportWrapperCacheKey;
use crate::src::wasm::wasm_stack_wrapper_cache::StackEntryWrapperCacheKey;
use crate::src::zone::zone::{Zone, ZoneObject};
use crate::src::zone::zone_compact_set::ZoneCompactSet_MapRef;
use crate::third_party::inspector_protocol::crdtp::dispatch::DomainDispatcher_WeakPtr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bit_or_usize {
    pub _empty: u8,
}

impl bit_or_usize {
    #[inline]
    pub unsafe fn call(self, __x: usize, __y: usize) -> usize { __x | __y }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_const_i8_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_const_MemoryChunk_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_const_Zone_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_const_CallDescriptor_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_const_Block_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_const_LoadOp_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_const_Operation_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_const_Simd128ReplaceLaneOp_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_const_BasicBlock_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_const_DeoptFrame_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_const_NodeBase_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_const_VirtualObject_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_const_ArrayType_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_const_WasmCode_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_const_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_PageMemoryRegion_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_i32_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_i32 {
    pub _empty: u8,
}

impl equal_to_i32 {
    #[inline]
    pub unsafe fn __Cr_op_assign_equal_to_i32_ref_27af1(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_isize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_pair_i32_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_pair_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_pair_isize_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_18ea {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_pair_OpIndex_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_shared_ptr_WasmWrapperHandle {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_shared_ptr_EvaluateCallback {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_tuple_ValueNode_ptr_i32 {
    pub _empty: u8,
}

impl equal_to_tuple_ValueNode_ptr_i32 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_u32 {
    pub _empty: u8,
}

impl equal_to_u32 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_TraceStateObserver_ptr {
    pub _empty: u8,
}

impl equal_to_TraceStateObserver_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_JSDispatchHandle {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_ThreadId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_AllocationObserver_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_AtomicMemoryOrder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_BasePage_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_BranchHint {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_Builtin {
    pub _empty: u8,
}

impl equal_to_Builtin {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_ConvertReceiverMode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_CreateArgumentsType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_ElementsKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_ExternalArrayType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_ExternalReference {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_Float64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_InstanceType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_Isolate_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_MachineRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_MachineType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_MemoryChunk_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_MutablePage_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_Sample_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_Scope_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_FunctionSig {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_SilenceNanMode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_Tagged_EphemeronHashTable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_Tagged_HeapObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_Tagged_Map {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_Tagged_Object {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_Tagged_SourceTextModule {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_WasmCodePointer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_ZoneCompactSet_MapRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_MoveKey {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_22e6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_47d2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_426c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_AllocateParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_AssertNotNullParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_AssertParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_AtomicLoadParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_AtomicOpParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_AtomicStoreParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_BigIntOperationHint {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_BigIntOperationParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_BranchParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_CallForwardVarargsParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_CallParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_CallRuntimeParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_CheckBoundsParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_CheckFloat64HoleParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_CheckForMinusZeroMode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_CheckHomomorphicParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_CheckIfParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_CheckMapsParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_CheckMinusZeroParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_CheckParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_CheckTaggedInputParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_CloneObjectParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_75ca {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_ConstructParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_ContextAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_CreateArrayIteratorParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_CreateArrayParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_CreateBoundFunctionParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_bd0b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_CreateFunctionContextParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_CreateGeneratorObjectParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_CreateLiteralParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_DefineNamedOwnPropertyParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_DeoptimizeParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_ElementAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_ElementsTransition {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_3ffc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_EmbeddedHintParameter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_ExitMachineGraphParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_FastApiCallParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_FeedbackParameter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_FeedbackSource {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_FieldAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_ForInParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_ForOfNextParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_FrameStateInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_GetIteratorParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_GetTemplateObjectParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_GrowFastElementsParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_IfValueParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_JSWasmCallParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_LoadDictionaryFieldParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_LoadGlobalParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_LoadLaneParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_LoadTransformParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_LoadTrustedPointerParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_NamedAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_NewArgumentsElementsParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_Node_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_NumberOperationHint {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_NumberOperationParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_ObjectAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_ObjectStateInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_ParameterInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_PropertyAccess {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_RegionObservability {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_RelocatablePtrConstantInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_RpoNumber {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_SLVerifierHintParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_ScopeInfoRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_SelectParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_SetPrototypePropertiesParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_SharedFunctionInfoRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_ShiftKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_S128ImmediateParameter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_SparseInputMask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_SpeculativeBigIntAsNParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_StackCheckKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_StackSlotRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_StoreGlobalParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_StoreLaneParameters {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_StorePairRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_StoreRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_ToObjectMode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_TopLevelLiveRange_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_TrapId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_TruncateKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_Type {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_TypedObjectStateInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_TypedStateValueInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_UseInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_WasmElementInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_WasmFieldInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_WasmTypeCheckConfig {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_BlockIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_MemoryAddress {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_OpIndex {
    pub _empty: u8,
}

impl equal_to_OpIndex {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_V_String_ {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_V_None_ {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_WasmMemoryAddress {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_InlinedAllocation_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_ObjectField {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_ValueNode_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_Bytecode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_AsyncCompileJob_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_ImportWrapperCacheKey {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_NativeModule_ptr {
    pub _empty: u8,
}

impl equal_to_NativeModule_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_StackEntryWrapperCacheKey {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_CanonicalGroup {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_CanonicalSingletonGroup {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_ValueType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_WasmCode_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_WeakPtr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_String16 {
    pub _empty: u8,
}

impl equal_to_String16 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_V8DebuggerAgentImpl_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_V8RuntimeAgentImpl_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct equal_to_void_ptr {
    pub _empty: u8,
}

impl equal_to_bool {
    #[inline]
    pub unsafe fn call(self, __x: bool, __y: bool) -> bool { __x == __y }
}

impl equal_to_const_i8_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *const i8, __y: *const i8) -> bool { __x == __y }
}

impl equal_to_const_MemoryChunk_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *const MemoryChunk, __y: *const MemoryChunk) -> bool { __x == __y }
}

impl equal_to_const_Zone_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *const Zone, __y: *const Zone) -> bool { __x == __y }
}

impl equal_to_const_CallDescriptor_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *const CallDescriptor, __y: *const CallDescriptor) -> bool { __x == __y }
}

impl equal_to_const_Block_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *const Block, __y: *const Block) -> bool { __x == __y }
}

impl equal_to_const_LoadOp_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *const LoadOp, __y: *const LoadOp) -> bool { __x == __y }
}

impl equal_to_const_Operation_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *const Operation, __y: *const Operation) -> bool { __x == __y }
}

impl equal_to_const_Simd128ReplaceLaneOp_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *const Simd128ReplaceLaneOp, __y: *const Simd128ReplaceLaneOp) -> bool { __x == __y }
}

impl equal_to_const_BasicBlock_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *const BasicBlock, __y: *const BasicBlock) -> bool { __x == __y }
}

impl equal_to_const_DeoptFrame_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *const DeoptFrame, __y: *const DeoptFrame) -> bool { __x == __y }
}

impl equal_to_const_NodeBase_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *const NodeBase, __y: *const NodeBase) -> bool { __x == __y }
}

impl equal_to_const_VirtualObject_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *const VirtualObject, __y: *const VirtualObject) -> bool { __x == __y }
}

impl equal_to_const_ArrayType_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *const ArrayType, __y: *const ArrayType) -> bool { __x == __y }
}

impl equal_to_const_WasmCode_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *const WasmCode, __y: *const WasmCode) -> bool { __x == __y }
}

impl equal_to_const_void_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *const rt::c_void, __y: *const rt::c_void) -> bool { __x == __y }
}

impl equal_to_PageMemoryRegion_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut PageMemoryRegion, __y: *mut PageMemoryRegion) -> bool { __x == __y }
}

impl equal_to_i32_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut i32, __y: *mut i32) -> bool { __x == __y }
}

impl equal_to_i32 {
    #[inline]
    pub unsafe fn call(self, __x: i32, __y: i32) -> bool { __x == __y }
}

impl equal_to_isize {
    #[inline]
    pub unsafe fn call(self, __x: isize, __y: isize) -> bool { __x == __y }
}

impl equal_to_pair_i32_i8 {
    #[inline]
    pub unsafe fn call(self, __x: pair_i32_i8, __y: pair_i32_i8) -> bool { op_eq_i32_i8_i32_i8(__x, __y) }
}

impl equal_to_pair_i32_i32 {
    #[inline]
    pub unsafe fn call(self, __x: pair_i32_i32, __y: pair_i32_i32) -> bool { op_eq_i32_i32_i32_i32(__x, __y) }
}

impl equal_to_pair_isize_i8 {
    #[inline]
    pub unsafe fn call(self, __x: pair_isize_i8, __y: pair_isize_i8) -> bool { op_eq_isize_i8_isize_i8(__x, __y) }
}

impl equal_to_18ea {
    #[inline]
    pub unsafe fn call(self, __x: pair_d290, __y: pair_d290) -> bool { op_eq_4aa6(__x, __y) }
}

impl equal_to_pair_OpIndex_i32 {
    #[inline]
    pub unsafe fn call(self, __x: pair_OpIndex_i32, __y: pair_OpIndex_i32) -> bool {
        op_eq_OpIndex_i32_OpIndex_i32(__x, __y)
    }
}

impl equal_to_shared_ptr_WasmWrapperHandle {
    #[inline]
    pub unsafe fn call(self, __x: shared_ptr_WasmWrapperHandle, __y: shared_ptr_WasmWrapperHandle) -> bool {
        op_eq_91f0(__x, __y)
    }
}

impl equal_to_shared_ptr_EvaluateCallback {
    #[inline]
    pub unsafe fn call(self, __x: shared_ptr_EvaluateCallback, __y: shared_ptr_EvaluateCallback) -> bool {
        op_eq_EvaluateCallback_84db(__x, __y)
    }
}

impl equal_to_string {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_const_d583a(self, __x: *const string, __y: *const string) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8_string_ref(__x, __y)
    }
}

impl equal_to_tuple_ValueNode_ptr_i32 {
    #[inline]
    pub unsafe fn call(self, __x: *const tuple_ValueNode_ptr_i32, __y: *const tuple_ValueNode_ptr_i32) -> bool {
        op_eq_ValueNode_ptr_51f4(__x, __y)
    }
}

impl equal_to_u32 {
    #[inline]
    pub unsafe fn call(self, __x: u32, __y: u32) -> bool { __x == __y }
}

impl equal_to_TraceStateObserver_ptr {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *mut TracingController_TraceStateObserver,
        __y: *mut TracingController_TraceStateObserver,
    ) -> bool {
        __x == __y
    }
}

impl equal_to_JSDispatchHandle {
    #[inline]
    pub unsafe fn call(self, __x: JSDispatchHandle, __y: JSDispatchHandle) -> bool {
        op_eq_JSDispatchHandle_ref(__x, __y)
    }
}

impl equal_to_ThreadId {
    #[inline]
    pub unsafe fn call(self, __x: ThreadId, __y: ThreadId) -> bool { __x.op_eq(__y) }
}

impl equal_to_AllocationObserver_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut AllocationObserver, __y: *mut AllocationObserver) -> bool { __x == __y }
}

impl equal_to_AtomicMemoryOrder {
    #[inline]
    pub unsafe fn call(self, __x: AtomicMemoryOrder, __y: AtomicMemoryOrder) -> bool { __x == __y }
}

impl equal_to_BasePage_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut BasePage, __y: *mut BasePage) -> bool { __x == __y }
}

impl equal_to_BranchHint {
    #[inline]
    pub unsafe fn call(self, __x: BranchHint, __y: BranchHint) -> bool { __x == __y }
}

impl equal_to_Builtin {
    #[inline]
    pub unsafe fn call(self, __x: Builtin, __y: Builtin) -> bool { __x == __y }
}

impl equal_to_ConvertReceiverMode {
    #[inline]
    pub unsafe fn call(self, __x: ConvertReceiverMode, __y: ConvertReceiverMode) -> bool { __x == __y }
}

impl equal_to_CreateArgumentsType {
    #[inline]
    pub unsafe fn call(self, __x: CreateArgumentsType, __y: CreateArgumentsType) -> bool { __x == __y }
}

impl equal_to_ElementsKind {
    #[inline]
    pub unsafe fn call(self, __x: ElementsKind, __y: ElementsKind) -> bool { __x == __y }
}

impl equal_to_ExternalArrayType {
    #[inline]
    pub unsafe fn call(self, __x: ExternalArrayType, __y: ExternalArrayType) -> bool { __x as i32 == __y as i32 }
}

impl equal_to_ExternalReference {
    #[inline]
    pub unsafe fn call(self, __x: ExternalReference, __y: ExternalReference) -> bool { op_eq(__x, __y) }
}

impl equal_to_Float64 {
    #[inline]
    pub unsafe fn call(self, __x: Float64, __y: Float64) -> bool { __x.op_eq(__y) }
}

impl equal_to_InstanceType {
    #[inline]
    pub unsafe fn call(self, __x: InstanceType, __y: InstanceType) -> bool { __x == __y }
}

impl equal_to_Isolate_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut Isolate, __y: *mut Isolate) -> bool { __x == __y }
}

impl equal_to_MachineRepresentation {
    #[inline]
    pub unsafe fn call(self, __x: MachineRepresentation, __y: MachineRepresentation) -> bool { __x == __y }
}

impl equal_to_MachineType {
    #[inline]
    pub unsafe fn call(self, __x: MachineType, __y: MachineType) -> bool { __x.op_eq(__y) }
}

impl equal_to_MemoryChunk_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut MemoryChunk, __y: *mut MemoryChunk) -> bool { __x == __y }
}

impl equal_to_MutablePage_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut MutablePage, __y: *mut MutablePage) -> bool { __x == __y }
}

impl equal_to_Sample_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut SamplingHeapProfiler_Sample, __y: *mut SamplingHeapProfiler_Sample) -> bool {
        __x == __y
    }
}

impl equal_to_Scope_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut Scope, __y: *mut Scope) -> bool { __x == __y }
}

impl equal_to_FunctionSig {
    #[inline]
    pub unsafe fn call(self, __x: *const FunctionSig, __y: *const FunctionSig) -> bool { FunctionSig::op_eq(__x, __y) }
}

impl equal_to_SilenceNanMode {
    #[inline]
    pub unsafe fn call(self, __x: SilenceNanMode, __y: SilenceNanMode) -> bool { __x == __y }
}

impl equal_to_Tagged_EphemeronHashTable {
    #[inline]
    pub unsafe fn call(self, __x: Tagged_EphemeronHashTable, __y: Tagged_EphemeronHashTable) -> bool {
        __x.base.base.op_eq_1_usize(__y.base.base)
    }
}

impl equal_to_Tagged_HeapObject {
    #[inline]
    pub unsafe fn call(self, __x: Tagged_HeapObject, __y: Tagged_HeapObject) -> bool {
        __x.base.op_eq_1_usize(__y.base)
    }
}

impl equal_to_Tagged_Map {
    #[inline]
    pub unsafe fn call(self, __x: Tagged_Map, __y: Tagged_Map) -> bool { __x.base.base.op_eq_1_usize(__y.base.base) }
}

impl equal_to_Tagged_Object {
    #[inline]
    pub unsafe fn call(self, __x: Tagged_Object, __y: Tagged_Object) -> bool { __x.base.op_eq_1_usize(__y.base) }
}

impl equal_to_Tagged_SourceTextModule {
    #[inline]
    pub unsafe fn call(self, __x: Tagged_SourceTextModule, __y: Tagged_SourceTextModule) -> bool {
        __x.base.base.op_eq_1_usize(__y.base.base)
    }
}

impl equal_to_WasmCodePointer {
    #[inline]
    pub unsafe fn call(self, __x: WasmCodePointer, __y: WasmCodePointer) -> bool { __x.op_eq(__y) }
}

impl equal_to_ZoneCompactSet_MapRef {
    #[inline]
    pub unsafe fn call(self, __x: ZoneCompactSet_MapRef, __y: ZoneCompactSet_MapRef) -> bool {
        crate::src::zone::zone_compact_set::op_eq(__x, __y)
    }
}

impl equal_to_MoveKey {
    #[inline]
    pub unsafe fn call(self, __x: *const MoveKey, __y: *const MoveKey) -> bool { MoveKey::op_eq(__x, __y) }
}

impl equal_to_22e6 {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const TransitionAndStoreElementParameters,
        __y: *const TransitionAndStoreElementParameters,
    ) -> bool {
        op_eq_TransitionAndStoreElementParameters_ref(__x, __y)
    }
}

impl equal_to_47d2 {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const TransitionAndStoreNonNumberElementParameters,
        __y: *const TransitionAndStoreNonNumberElementParameters,
    ) -> bool {
        op_eq_TransitionAndStoreNonNumberElementParameters_ref(__x, __y)
    }
}

impl equal_to_426c {
    #[inline]
    pub unsafe fn call(
        self,
        __x: TransitionAndStoreNumberElementParameters,
        __y: TransitionAndStoreNumberElementParameters,
    ) -> bool {
        op_eq_TransitionAndStoreNumberElementParameters_ref(__x, __y)
    }
}

impl equal_to_AllocateParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const AllocateParameters, __y: *const AllocateParameters) -> bool {
        op_eq_AllocateParameters_ref(__x, __y)
    }
}

impl equal_to_AssertNotNullParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const AssertNotNullParameters, __y: *const AssertNotNullParameters) -> bool {
        op_eq_AssertNotNullParameters_ref(__x, __y)
    }
}

impl equal_to_AssertParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const AssertParameters, __y: *const AssertParameters) -> bool {
        op_eq_AssertParameters_ref(__x, __y)
    }
}

impl equal_to_AtomicLoadParameters {
    #[inline]
    pub unsafe fn call(self, __x: AtomicLoadParameters, __y: AtomicLoadParameters) -> bool {
        op_eq_AtomicLoadParameters(__x, __y)
    }
}

impl equal_to_AtomicOpParameters {
    #[inline]
    pub unsafe fn call(self, __x: AtomicOpParameters, __y: AtomicOpParameters) -> bool {
        crate::src::compiler::machine_operator::op_eq(__x, __y)
    }
}

impl equal_to_AtomicStoreParameters {
    #[inline]
    pub unsafe fn call(self, __x: AtomicStoreParameters, __y: AtomicStoreParameters) -> bool {
        op_eq_AtomicStoreParameters(__x, __y)
    }
}

impl equal_to_BigIntOperationHint {
    #[inline]
    pub unsafe fn call(self, __x: BigIntOperationHint, __y: BigIntOperationHint) -> bool { __x == __y }
}

impl equal_to_BigIntOperationParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const BigIntOperationParameters, __y: *const BigIntOperationParameters) -> bool {
        op_eq_BigIntOperationParameters_ref(__x, __y)
    }
}

impl equal_to_BranchParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const BranchParameters, __y: *const BranchParameters) -> bool {
        op_eq_BranchParameters_ref(__x, __y)
    }
}

impl equal_to_CallForwardVarargsParameters {
    #[inline]
    pub unsafe fn call(self, __x: CallForwardVarargsParameters, __y: CallForwardVarargsParameters) -> bool {
        __x.op_eq(__y)
    }
}

impl equal_to_CallParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const CallParameters, __y: *const CallParameters) -> bool {
        CallParameters::op_eq(__x, __y)
    }
}

impl equal_to_CallRuntimeParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const CallRuntimeParameters, __y: *const CallRuntimeParameters) -> bool {
        op_eq_CallRuntimeParameters_ref(__x, __y)
    }
}

impl equal_to_CheckBoundsParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const CheckBoundsParameters, __y: *const CheckBoundsParameters) -> bool {
        op_eq_CheckBoundsParameters_ref(__x, __y)
    }
}

impl equal_to_CheckFloat64HoleParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const CheckFloat64HoleParameters, __y: *const CheckFloat64HoleParameters) -> bool {
        op_eq_CheckFloat64HoleParameters_ref(__x, __y)
    }
}

impl equal_to_CheckForMinusZeroMode {
    #[inline]
    pub unsafe fn call(self, __x: CheckForMinusZeroMode, __y: CheckForMinusZeroMode) -> bool { __x == __y }
}

impl equal_to_CheckHomomorphicParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const CheckHomomorphicParameters, __y: *const CheckHomomorphicParameters) -> bool {
        op_eq_CheckHomomorphicParameters_ref(__x, __y)
    }
}

impl equal_to_CheckIfParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const CheckIfParameters, __y: *const CheckIfParameters) -> bool {
        op_eq_CheckIfParameters_ref(__x, __y)
    }
}

impl equal_to_CheckMapsParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const CheckMapsParameters, __y: *const CheckMapsParameters) -> bool {
        op_eq_CheckMapsParameters_ref(__x, __y)
    }
}

impl equal_to_CheckMinusZeroParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const CheckMinusZeroParameters, __y: *const CheckMinusZeroParameters) -> bool {
        op_eq_CheckMinusZeroParameters_ref(__x, __y)
    }
}

impl equal_to_CheckParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const CheckParameters, __y: *const CheckParameters) -> bool {
        op_eq_CheckParameters_ref(__x, __y)
    }
}

impl equal_to_CheckTaggedInputParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const CheckTaggedInputParameters, __y: *const CheckTaggedInputParameters) -> bool {
        op_eq_CheckTaggedInputParameters_ref(__x, __y)
    }
}

impl equal_to_CloneObjectParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const CloneObjectParameters, __y: *const CloneObjectParameters) -> bool {
        op_eq_CloneObjectParameters_ref(__x, __y)
    }
}

impl equal_to_75ca {
    #[inline]
    pub unsafe fn call(self, __x: ConstructForwardVarargsParameters, __y: ConstructForwardVarargsParameters) -> bool {
        __x.op_eq(__y)
    }
}

impl equal_to_ConstructParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const ConstructParameters, __y: *const ConstructParameters) -> bool {
        op_eq_ConstructParameters_ref(__x, __y)
    }
}

impl equal_to_ContextAccess {
    #[inline]
    pub unsafe fn call(self, __x: *const ContextAccess, __y: *const ContextAccess) -> bool {
        op_eq_ContextAccess_ref(__x, __y)
    }
}

impl equal_to_CreateArrayIteratorParameters {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const CreateArrayIteratorParameters,
        __y: *const CreateArrayIteratorParameters,
    ) -> bool {
        op_eq_CreateArrayIteratorParameters_ref(__x, __y)
    }
}

impl equal_to_CreateArrayParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const CreateArrayParameters, __y: *const CreateArrayParameters) -> bool {
        op_eq_CreateArrayParameters_ref(__x, __y)
    }
}

impl equal_to_CreateBoundFunctionParameters {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const CreateBoundFunctionParameters,
        __y: *const CreateBoundFunctionParameters,
    ) -> bool {
        op_eq_CreateBoundFunctionParameters_ref(__x, __y)
    }
}

impl equal_to_bd0b {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const CreateCollectionIteratorParameters,
        __y: *const CreateCollectionIteratorParameters,
    ) -> bool {
        op_eq_CreateCollectionIteratorParameters_ref(__x, __y)
    }
}

impl equal_to_CreateFunctionContextParameters {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const CreateFunctionContextParameters,
        __y: *const CreateFunctionContextParameters,
    ) -> bool {
        op_eq_CreateFunctionContextParameters_ref(__x, __y)
    }
}

impl equal_to_CreateGeneratorObjectParameters {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const CreateGeneratorObjectParameters,
        __y: *const CreateGeneratorObjectParameters,
    ) -> bool {
        op_eq_CreateGeneratorObjectParameters_ref(__x, __y)
    }
}

impl equal_to_CreateLiteralParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const CreateLiteralParameters, __y: *const CreateLiteralParameters) -> bool {
        op_eq_CreateLiteralParameters_ref(__x, __y)
    }
}

impl equal_to_DefineNamedOwnPropertyParameters {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const DefineNamedOwnPropertyParameters,
        __y: *const DefineNamedOwnPropertyParameters,
    ) -> bool {
        op_eq_DefineNamedOwnPropertyParameters_ref(__x, __y)
    }
}

impl equal_to_DeoptimizeParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const DeoptimizeParameters, __y: *const DeoptimizeParameters) -> bool {
        op_eq_DeoptimizeParameters(*__x, *__y)
    }
}

impl equal_to_ElementAccess {
    #[inline]
    pub unsafe fn call(self, __x: *const ElementAccess, __y: *const ElementAccess) -> bool {
        op_eq_ElementAccess_ref(__x, __y)
    }
}

impl equal_to_ElementsTransition {
    #[inline]
    pub unsafe fn call(self, __x: *const ElementsTransition, __y: *const ElementsTransition) -> bool {
        op_eq_ElementsTransition_ref(__x, __y)
    }
}

impl equal_to_3ffc {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const ElementsTransitionWithMultipleSources,
        __y: *const ElementsTransitionWithMultipleSources,
    ) -> bool {
        op_eq_ElementsTransitionWithMultipleSources_ref(__x, __y)
    }
}

impl equal_to_EmbeddedHintParameter {
    #[inline]
    pub unsafe fn call(self, __x: *const EmbeddedHintParameter, __y: *const EmbeddedHintParameter) -> bool {
        op_eq_EmbeddedHintParameter_ref(__x, __y)
    }
}

impl equal_to_ExitMachineGraphParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const ExitMachineGraphParameters, __y: *const ExitMachineGraphParameters) -> bool {
        op_eq_ExitMachineGraphParameters_ref(__x, __y)
    }
}

impl equal_to_FastApiCallParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const FastApiCallParameters, __y: *const FastApiCallParameters) -> bool {
        op_eq_FastApiCallParameters_ref(__x, __y)
    }
}

impl equal_to_FeedbackParameter {
    #[inline]
    pub unsafe fn call(self, __x: *const FeedbackParameter, __y: *const FeedbackParameter) -> bool {
        op_eq_FeedbackParameter_ref(__x, __y)
    }
}

impl equal_to_FeedbackSource {
    #[inline]
    pub unsafe fn call(self, __x: FeedbackSource, __y: FeedbackSource) -> bool {
        crate::src::compiler::feedback_source::op_eq(__x, __y)
    }
}

impl equal_to_FieldAccess {
    #[inline]
    pub unsafe fn call(self, __x: *const FieldAccess, __y: *const FieldAccess) -> bool {
        crate::src::compiler::simplified_operator::op_eq(__x, __y)
    }
}

impl equal_to_ForInParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const ForInParameters, __y: *const ForInParameters) -> bool {
        op_eq_ForInParameters_ref(__x, __y)
    }
}

impl equal_to_ForOfNextParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const ForOfNextParameters, __y: *const ForOfNextParameters) -> bool {
        op_eq_ForOfNextParameters_ref(__x, __y)
    }
}

impl equal_to_FrameStateInfo {
    #[inline]
    pub unsafe fn call(self, __x: *const FrameStateInfo, __y: *const FrameStateInfo) -> bool {
        crate::src::compiler::frame_states::op_eq(__x, __y)
    }
}

impl equal_to_GetIteratorParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const GetIteratorParameters, __y: *const GetIteratorParameters) -> bool {
        op_eq_GetIteratorParameters_ref(__x, __y)
    }
}

impl equal_to_GetTemplateObjectParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const GetTemplateObjectParameters, __y: *const GetTemplateObjectParameters) -> bool {
        op_eq_GetTemplateObjectParameters_ref(__x, __y)
    }
}

impl equal_to_GrowFastElementsParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const GrowFastElementsParameters, __y: *const GrowFastElementsParameters) -> bool {
        op_eq_GrowFastElementsParameters_ref(__x, __y)
    }
}

impl equal_to_IfValueParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const IfValueParameters, __y: *const IfValueParameters) -> bool {
        op_eq_IfValueParameters_ref(__x, __y)
    }
}

impl equal_to_JSWasmCallParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const JSWasmCallParameters, __y: *const JSWasmCallParameters) -> bool {
        op_eq_JSWasmCallParameters_ref(__x, __y)
    }
}

impl equal_to_LoadDictionaryFieldParameters {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const LoadDictionaryFieldParameters,
        __y: *const LoadDictionaryFieldParameters,
    ) -> bool {
        op_eq_LoadDictionaryFieldParameters_ref(__x, __y)
    }
}

impl equal_to_LoadGlobalParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const LoadGlobalParameters, __y: *const LoadGlobalParameters) -> bool {
        op_eq_LoadGlobalParameters_ref(__x, __y)
    }
}

impl equal_to_LoadLaneParameters {
    #[inline]
    pub unsafe fn call(self, __x: LoadLaneParameters, __y: LoadLaneParameters) -> bool {
        op_eq_LoadLaneParameters(__x, __y)
    }
}

impl equal_to_LoadTransformParameters {
    #[inline]
    pub unsafe fn call(self, __x: LoadTransformParameters, __y: LoadTransformParameters) -> bool {
        op_eq_LoadTransformParameters(__x, __y)
    }
}

impl equal_to_LoadTrustedPointerParameters {
    #[inline]
    pub unsafe fn call(self, __x: LoadTrustedPointerParameters, __y: LoadTrustedPointerParameters) -> bool {
        __x.op_eq(__y)
    }
}

impl equal_to_NamedAccess {
    #[inline]
    pub unsafe fn call(self, __x: *const NamedAccess, __y: *const NamedAccess) -> bool {
        op_eq_NamedAccess_ref(__x, __y)
    }
}

impl equal_to_NewArgumentsElementsParameters {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const NewArgumentsElementsParameters,
        __y: *const NewArgumentsElementsParameters,
    ) -> bool {
        op_eq_NewArgumentsElementsParameters_ref(__x, __y)
    }
}

impl equal_to_Node_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut Node, __y: *mut Node) -> bool { __x == __y }
}

impl equal_to_NumberOperationHint {
    #[inline]
    pub unsafe fn call(self, __x: NumberOperationHint, __y: NumberOperationHint) -> bool { __x == __y }
}

impl equal_to_NumberOperationParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const NumberOperationParameters, __y: *const NumberOperationParameters) -> bool {
        op_eq_NumberOperationParameters_ref(__x, __y)
    }
}

impl equal_to_ObjectAccess {
    #[inline]
    pub unsafe fn call(self, __x: *const ObjectAccess, __y: *const ObjectAccess) -> bool {
        op_eq_ObjectAccess_ref(__x, __y)
    }
}

impl equal_to_ObjectStateInfo {
    #[inline]
    pub unsafe fn call(self, __x: ObjectStateInfo, __y: ObjectStateInfo) -> bool {
        op_eq_u32_i32_u32_i32(__x.base, __y.base)
    }
}

impl equal_to_ParameterInfo {
    #[inline]
    pub unsafe fn call(self, __x: *const ParameterInfo, __y: *const ParameterInfo) -> bool {
        crate::src::compiler::common_operator::op_eq(__x, __y)
    }
}

impl equal_to_PropertyAccess {
    #[inline]
    pub unsafe fn call(self, __x: *const PropertyAccess, __y: *const PropertyAccess) -> bool {
        op_eq_PropertyAccess_ref(__x, __y)
    }
}

impl equal_to_RegionObservability {
    #[inline]
    pub unsafe fn call(self, __x: RegionObservability, __y: RegionObservability) -> bool { __x == __y }
}

impl equal_to_RelocatablePtrConstantInfo {
    #[inline]
    pub unsafe fn call(self, __x: *const RelocatablePtrConstantInfo, __y: *const RelocatablePtrConstantInfo) -> bool {
        op_eq_RelocatablePtrConstantInfo_ref(__x, __y)
    }
}

impl equal_to_RpoNumber {
    #[inline]
    pub unsafe fn call(self, __x: RpoNumber, __y: RpoNumber) -> bool { __x.op_eq(__y) }
}

impl equal_to_SLVerifierHintParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const SLVerifierHintParameters, __y: *const SLVerifierHintParameters) -> bool {
        op_eq_SLVerifierHintParameters_ref(__x, __y)
    }
}

impl equal_to_ScopeInfoRef {
    #[inline]
    pub unsafe fn call(self, __x: ScopeInfoRef, __y: ScopeInfoRef) -> bool {
        crate::src::compiler::js_operator::op_eq(__x, __y)
    }
}

impl equal_to_SelectParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const SelectParameters, __y: *const SelectParameters) -> bool {
        op_eq_SelectParameters_ref(__x, __y)
    }
}

impl equal_to_SetPrototypePropertiesParameters {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const SetPrototypePropertiesParameters,
        __y: *const SetPrototypePropertiesParameters,
    ) -> bool {
        op_eq_SetPrototypePropertiesParameters_ref(__x, __y)
    }
}

impl equal_to_SharedFunctionInfoRef {
    #[inline]
    pub unsafe fn call(self, __x: SharedFunctionInfoRef, __y: SharedFunctionInfoRef) -> bool {
        crate::src::compiler::heap_refs::op_eq(__x.base.base, __y.base.base)
    }
}

impl equal_to_ShiftKind {
    #[inline]
    pub unsafe fn call(self, __x: ShiftKind, __y: ShiftKind) -> bool { __x == __y }
}

impl equal_to_S128ImmediateParameter {
    #[inline]
    pub unsafe fn call(self, __x: *const S128ImmediateParameter, __y: *const S128ImmediateParameter) -> bool {
        op_eq_16(__x, __y)
    }
}

impl equal_to_SparseInputMask {
    #[inline]
    pub unsafe fn call(self, __x: *const SparseInputMask, __y: *const SparseInputMask) -> bool {
        op_eq_SparseInputMask_ref(__x, __y)
    }
}

impl equal_to_SpeculativeBigIntAsNParameters {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const SpeculativeBigIntAsNParameters,
        __y: *const SpeculativeBigIntAsNParameters,
    ) -> bool {
        op_eq_SpeculativeBigIntAsNParameters_ref(__x, __y)
    }
}

impl equal_to_StackCheckKind {
    #[inline]
    pub unsafe fn call(self, __x: StackCheckKind, __y: StackCheckKind) -> bool { __x == __y }
}

impl equal_to_StackSlotRepresentation {
    #[inline]
    pub unsafe fn call(self, __x: StackSlotRepresentation, __y: StackSlotRepresentation) -> bool {
        op_eq_StackSlotRepresentation(__x, __y)
    }
}

impl equal_to_StoreGlobalParameters {
    #[inline]
    pub unsafe fn call(self, __x: *const StoreGlobalParameters, __y: *const StoreGlobalParameters) -> bool {
        op_eq_StoreGlobalParameters_ref(__x, __y)
    }
}

impl equal_to_StoreLaneParameters {
    #[inline]
    pub unsafe fn call(self, __x: StoreLaneParameters, __y: StoreLaneParameters) -> bool {
        op_eq_StoreLaneParameters(__x, __y)
    }
}

impl equal_to_StorePairRepresentation {
    #[inline]
    pub unsafe fn call(self, __x: *const StorePairRepresentation, __y: *const StorePairRepresentation) -> bool {
        op_eq_ade7(__x as *const pair_bce9, __y as *const pair_bce9)
    }
}

impl equal_to_StoreRepresentation {
    #[inline]
    pub unsafe fn call(self, __x: StoreRepresentation, __y: StoreRepresentation) -> bool {
        op_eq_StoreRepresentation(__x, __y)
    }
}

impl equal_to_ToObjectMode {
    #[inline]
    pub unsafe fn call(self, __x: ToObjectMode, __y: ToObjectMode) -> bool { __x == __y }
}

impl equal_to_TopLevelLiveRange_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut TopLevelLiveRange, __y: *mut TopLevelLiveRange) -> bool { __x == __y }
}

impl equal_to_TrapId {
    #[inline]
    pub unsafe fn call(self, __x: TrapId, __y: TrapId) -> bool { __x == __y }
}

impl equal_to_TruncateKind {
    #[inline]
    pub unsafe fn call(self, __x: TruncateKind, __y: TruncateKind) -> bool { __x == __y }
}

impl equal_to_Type {
    #[inline]
    pub unsafe fn call(self, __x: Type, __y: Type) -> bool { __x.op_eq(__y) }
}

impl equal_to_TypedObjectStateInfo {
    #[inline]
    pub unsafe fn call(self, __x: TypedObjectStateInfo, __y: TypedObjectStateInfo) -> bool {
        op_eq_u32_cffd(__x.base, __y.base)
    }
}

impl equal_to_TypedStateValueInfo {
    #[inline]
    pub unsafe fn call(self, __x: *const TypedStateValueInfo, __y: *const TypedStateValueInfo) -> bool {
        op_eq_TypedStateValueInfo_ref(__x, __y)
    }
}

impl equal_to_UseInfo {
    #[inline]
    pub unsafe fn call(self, __x: *const UseInfo, __y: *const UseInfo) -> bool {
        crate::src::compiler::use_info::op_eq(__x, __y)
    }
}

impl equal_to_WasmElementInfo {
    #[inline]
    pub unsafe fn call(self, __x: *const WasmElementInfo, __y: *const WasmElementInfo) -> bool {
        op_eq_WasmElementInfo_ref(__x, __y)
    }
}

impl equal_to_WasmFieldInfo {
    #[inline]
    pub unsafe fn call(self, __x: *const WasmFieldInfo, __y: *const WasmFieldInfo) -> bool {
        op_eq_WasmFieldInfo_ref(__x, __y)
    }
}

impl equal_to_WasmTypeCheckConfig {
    #[inline]
    pub unsafe fn call(self, __x: WasmTypeCheckConfig, __y: WasmTypeCheckConfig) -> bool {
        crate::src::compiler::wasm_compiler_definitions::op_eq(__x, __y)
    }
}

impl equal_to_BlockIndex {
    #[inline]
    pub unsafe fn call(self, __x: BlockIndex, __y: BlockIndex) -> bool { __x.op_eq(__y) }
}

impl equal_to_MemoryAddress {
    #[inline]
    pub unsafe fn call(self, __x: MemoryAddress, __y: MemoryAddress) -> bool { __x.op_eq(__y) }
}

impl equal_to_OpIndex {
    #[inline]
    pub unsafe fn call(self, __x: OpIndex, __y: OpIndex) -> bool { __x.op_eq(__y) }
}

impl equal_to_V_String_ {
    #[inline]
    pub unsafe fn call(self, __x: V_String_, __y: V_String_) -> bool { __x.base.op_eq(__y.base) }
}

impl equal_to_V_None_ {
    #[inline]
    pub unsafe fn call(self, __x: V_None_, __y: V_None_) -> bool { __x.base.op_eq(__y.base) }
}

impl equal_to_WasmMemoryAddress {
    #[inline]
    pub unsafe fn call(self, __x: WasmMemoryAddress, __y: WasmMemoryAddress) -> bool { __x.op_eq(__y) }
}

impl equal_to_InlinedAllocation_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut InlinedAllocation, __y: *mut InlinedAllocation) -> bool { __x == __y }
}

impl equal_to_ObjectField {
    #[inline]
    pub unsafe fn call(self, __x: ObjectField, __y: ObjectField) -> bool { __x.op_eq(__y) }
}

impl equal_to_ValueNode_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut ValueNode, __y: *mut ValueNode) -> bool { __x == __y }
}

impl equal_to_Bytecode {
    #[inline]
    pub unsafe fn call(self, __x: Bytecode, __y: Bytecode) -> bool { __x == __y }
}

impl equal_to_AsyncCompileJob_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut AsyncCompileJob, __y: *mut AsyncCompileJob) -> bool { __x == __y }
}

impl equal_to_ImportWrapperCacheKey {
    #[inline]
    pub unsafe fn call(self, __x: *const ImportWrapperCacheKey, __y: *const ImportWrapperCacheKey) -> bool {
        ImportWrapperCacheKey::op_eq(__x, __y)
    }
}

impl equal_to_NativeModule_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut NativeModule, __y: *mut NativeModule) -> bool { __x == __y }
}

impl equal_to_StackEntryWrapperCacheKey {
    #[inline]
    pub unsafe fn call(self, __x: StackEntryWrapperCacheKey, __y: StackEntryWrapperCacheKey) -> bool { __x.op_eq(__y) }
}

impl equal_to_CanonicalGroup {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const TypeCanonicalizer_CanonicalGroup,
        __y: *const TypeCanonicalizer_CanonicalGroup,
    ) -> bool {
        TypeCanonicalizer_CanonicalGroup::op_eq(__x, __y)
    }
}

impl equal_to_CanonicalSingletonGroup {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const TypeCanonicalizer_CanonicalSingletonGroup,
        __y: *const TypeCanonicalizer_CanonicalSingletonGroup,
    ) -> bool {
        TypeCanonicalizer_CanonicalSingletonGroup::op_eq(__x, __y)
    }
}

impl equal_to_ValueType {
    #[inline]
    pub unsafe fn call(self, __x: ValueType, __y: ValueType) -> bool { __x.op_eq(__y) }
}

impl equal_to_WasmCode_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut WasmCode, __y: *mut WasmCode) -> bool { __x == __y }
}

impl equal_to_WeakPtr_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut DomainDispatcher_WeakPtr, __y: *mut DomainDispatcher_WeakPtr) -> bool {
        __x == __y
    }
}

impl equal_to_String16 {
    #[inline]
    pub unsafe fn call(self, __x: *const String16, __y: *const String16) -> bool { String16::op_eq(__x, __y) }
}

impl equal_to_V8DebuggerAgentImpl_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut V8DebuggerAgentImpl, __y: *mut V8DebuggerAgentImpl) -> bool { __x == __y }
}

impl equal_to_V8RuntimeAgentImpl_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut V8RuntimeAgentImpl, __y: *mut V8RuntimeAgentImpl) -> bool { __x == __y }
}

impl equal_to_void_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut rt::c_void, __y: *mut rt::c_void) -> bool { __x == __y }
}

impl equal_to {
    #[inline]
    pub unsafe fn call_monostate_ref_monostate_ref(self, __t: monostate, __u: monostate) -> bool {
        crate::lib::__variant::monostate::op_eq(__t, __u)
    }

    #[inline]
    pub unsafe fn call_fef6(self, __t: BinaryOperationHint, __u: BinaryOperationHint) -> bool { __t == __u }

    #[inline]
    pub unsafe fn call_86fb(self, __t: CompareOperationHint, __u: CompareOperationHint) -> bool { __t == __u }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_const_u8_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_const_AstRawString_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_const_MemoryChunk_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_void_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_HeapObjectHeader_ptr {
    pub _empty: u8,
}

impl less_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_f64 {
    pub _empty: u8,
}

impl less_i32 {
    #[inline]
    pub unsafe fn __Cr_op_assign_less_i32_ref_843cc(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_isize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_pair_i32_String16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_pair_isize_isize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_pair_usize_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_pair_Node_ptr_usize {
    pub _empty: u8,
}

impl less_pair_Node_ptr_usize {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_shared_ptr_NativeModule {
    pub _empty: u8,
}

impl less_string {
    #[inline]
    pub unsafe fn __Cr_op_assign_less_string_ref_42fd2(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_string_view {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_4dbe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_tuple_ValueNode_ptr_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_u8 {
    pub _empty: u8,
}

impl less_u8 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_u32 {
    pub _empty: u8,
}

impl less_u32 {
    #[inline]
    pub unsafe fn __Cr_op_assign_less_u32_ref_b3975(this: *mut Self, p1: Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn __Cr_op_assign_less_u32_ref_a6405(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_usize {
    pub _empty: u8,
}

impl less_usize {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_less_Isolate_ptr_e452a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_Builtin {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_ElementsKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_less_Isolate_ptr_394ff {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_Label_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_RootIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_less_Segment_1d5d8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_less_Segment_8b330 {
    pub _empty: u8,
}

impl __Cr_less_Segment_8b330 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_less_Segment_c03fa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_less_Segment_18351 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_Tagged_AccessorPair {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_Tagged_Smi {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_Variable_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_Zone_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_ZoneObject_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_MoveKey {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_less_BasicBlock_ptr_c71eb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_HeapObjectRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_InstructionOperand_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_MapRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_Node_ptr {
    pub _empty: u8,
}

impl less_Node_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_RpoNumber {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_TopLevelLiveRange_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_Variable {
    pub _empty: u8,
}

impl less_Variable {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: Self) -> *mut Self { this }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_OpIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_less_BasicBlock_ptr_adf9e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_InlinedAllocation_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_PropertyKey {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_ValueNode_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_BigUnit {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_NonblockingPriorityUnit {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_Key {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_String16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct less_void_ptr {
    pub _empty: u8,
}

impl less_u16 {
    #[inline]
    pub unsafe fn call(self, __x: u16, __y: u16) -> bool { __x < __y }
}

impl less_const_u8_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *const u8, __y: *const u8) -> bool { __x < __y }
}

impl less_const_MemoryChunk_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *const MemoryChunk, __y: *const MemoryChunk) -> bool { __x < __y }
}

impl less_void_ptr_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut *const rt::c_void, __y: *mut *const rt::c_void) -> bool { __x < __y }
}

impl less_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut HeapObjectHeader, __y: *mut HeapObjectHeader) -> bool { __x < __y }
}

impl less_f64 {
    #[inline]
    pub unsafe fn call(self, __x: f64, __y: f64) -> bool { __x < __y }
}

impl less_string {
    #[inline]
    pub unsafe fn __Cr_call_string_ref_string_ref_const_a9e2f(self, __x: *const string, __y: *const string) -> bool {
        __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            op_cmp_i8_char_traits_i8_allocator_i8_string_ref(__x, __y),
            _CmpUnspecifiedParam { _empty: 0 },
        )
    }
}

impl less_string_view {
    #[inline]
    pub unsafe fn call(self, __x: string_view, __y: string_view) -> bool {
        __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            __Cr_op_cmp_i8_char_traits_i8_string_view_string_view_766_26d96(__x, __y),
            _CmpUnspecifiedParam { _empty: 0 },
        )
    }
}

impl less_tuple_ValueNode_ptr_i32 {
    #[inline]
    pub unsafe fn call(self, __x: *const tuple_ValueNode_ptr_i32, __y: *const tuple_ValueNode_ptr_i32) -> bool {
        __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            op_cmp_ValueNode_ptr_3f89(__x, __y),
            _CmpUnspecifiedParam { _empty: 0 },
        )
    }
}

impl less_u32 {
    #[inline]
    pub unsafe fn call(self, __x: u32, __y: u32) -> bool { __x < __y }
}

impl less_usize {
    #[inline]
    pub unsafe fn call(self, __x: usize, __y: usize) -> bool { __x < __y }
}

impl less_Builtin {
    #[inline]
    pub unsafe fn call(self, __x: Builtin, __y: Builtin) -> bool { op_lt(__x, __y) }
}

impl less_ElementsKind {
    #[inline]
    pub unsafe fn call(self, __x: ElementsKind, __y: ElementsKind) -> bool { __x < __y }
}

impl __Cr_less_Isolate_ptr_394ff {
    #[inline]
    pub unsafe fn call(self, __x: *mut Isolate, __y: *mut Isolate) -> bool { __x < __y }
}

impl less_OpIndex {
    #[inline]
    pub unsafe fn call(self, __x: OpIndex, __y: OpIndex) -> bool { __x.op_lt(__y) }
}

impl __Cr_less_BasicBlock_ptr_adf9e {
    #[inline]
    pub unsafe fn call(self, __x: *mut BasicBlock, __y: *mut BasicBlock) -> bool { __x < __y }
}

impl less_InlinedAllocation_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut InlinedAllocation, __y: *mut InlinedAllocation) -> bool { __x < __y }
}

impl less_PropertyKey {
    #[inline]
    pub unsafe fn call(self, __x: PropertyKey, __y: PropertyKey) -> bool { __x.op_lt(__y) }
}

impl less_ValueNode_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut ValueNode, __y: *mut ValueNode) -> bool { __x < __y }
}

impl less_BigUnit {
    #[inline]
    pub unsafe fn call(self, __x: CompilationUnitQueues_BigUnit, __y: CompilationUnitQueues_BigUnit) -> bool {
        __x.op_lt(__y)
    }
}

impl less_NonblockingPriorityUnit {
    #[inline]
    pub unsafe fn call(
        self,
        __x: CompilationUnitQueues_NonblockingPriorityUnit,
        __y: CompilationUnitQueues_NonblockingPriorityUnit,
    ) -> bool {
        __x.op_lt(__y)
    }
}

impl less_Key {
    #[inline]
    pub unsafe fn call(self, __x: *const NativeModuleCache_Key, __y: *const NativeModuleCache_Key) -> bool {
        NativeModuleCache_Key::op_lt(__x, __y)
    }
}

impl less_String16 {
    #[inline]
    pub unsafe fn call(self, __x: *const String16, __y: *const String16) -> bool { String16::op_lt(__x, __y) }
}

impl less_void_ptr {
    #[inline]
    pub unsafe fn call(self, __x: *mut rt::c_void, __y: *mut rt::c_void) -> bool { __x < __y }
}

impl less {
    #[inline]
    pub unsafe fn call_u8_ptr_ref_u8_ptr_ref(self, __t: *const u8, __u: *const u8) -> bool { __t < __u }

    #[inline]
    pub unsafe fn call_bf3e(self, __t: *const AstRawString, __u: *const AstRawString) -> bool { __t < __u }

    #[inline]
    pub unsafe fn call_Builtin_ref_Builtin_ref(self, __t: Builtin, __u: Builtin) -> bool { op_lt(__t, __u) }

    #[inline]
    pub unsafe fn call_ElementsKind_ref_0da9(self, __t: ElementsKind, __u: ElementsKind) -> bool { __t < __u }

    #[inline]
    pub unsafe fn call_9e8d(self, __t: *const MemoryChunk, __u: *const MemoryChunk) -> bool { __t < __u }

    #[inline]
    pub unsafe fn call_RootIndex_ref_RootIndex_ref(self, __t: RootIndex, __u: RootIndex) -> bool {
        crate::src::roots::roots::op_lt(__t, __u)
    }

    #[inline]
    pub unsafe fn __Cr_call_Segment_ref_Segment_ref_Segment_ref_Segment_ref_const_374_c6435(
        self,
        __t: SegmentedTable_f810_Segment,
        __u: SegmentedTable_f810_Segment,
    ) -> bool {
        __t.base.op_lt(__u.base)
    }

    #[inline]
    pub unsafe fn __Cr_call_Segment_ref_Segment_ref_Segment_ref_Segment_ref_const_374_7dd15(
        self,
        __t: SegmentedTable_63dc_Segment,
        __u: SegmentedTable_63dc_Segment,
    ) -> bool {
        __t.base.op_lt(__u.base)
    }

    #[inline]
    pub unsafe fn __Cr_call_Segment_ref_Segment_ref_Segment_ref_Segment_ref_const_374_3704c(
        self,
        __t: SegmentedTable_JSDispatchEntry_536870912_Segment,
        __u: SegmentedTable_JSDispatchEntry_536870912_Segment,
    ) -> bool {
        __t.base.op_lt(__u.base)
    }

    #[inline]
    pub unsafe fn __Cr_call_Segment_ref_Segment_ref_Segment_ref_Segment_ref_const_374_33059(
        self,
        __t: SegmentedTable_6649_Segment,
        __u: SegmentedTable_6649_Segment,
    ) -> bool {
        __t.base.op_lt(__u.base)
    }

    #[inline]
    pub unsafe fn call_6e4e(self, __t: Tagged_AccessorPair, __u: Tagged_AccessorPair) -> bool {
        __t.base.base.op_lt(__u.base.base)
    }

    #[inline]
    pub unsafe fn call_Tagged_Smi_ref_Tagged_Smi_ref(self, __t: Tagged_Smi, __u: Tagged_Smi) -> bool {
        __t.base.op_lt(__u.base)
    }

    #[inline]
    pub unsafe fn call_MoveKey_ref_MoveKey_ref(self, __t: *const MoveKey, __u: *const MoveKey) -> bool {
        MoveKey::op_lt(__t, __u)
    }

    #[inline]
    pub unsafe fn call_d934(self, __t: HeapObjectRef, __u: HeapObjectRef) -> bool {
        crate::src::compiler::heap_refs::op_lt(__t.base, __u.base)
    }

    #[inline]
    pub unsafe fn call_MapRef_ref_MapRef_ref(self, __t: MapRef, __u: MapRef) -> bool {
        crate::src::compiler::heap_refs::op_lt(__t.base.base, __u.base.base)
    }

    #[inline]
    pub unsafe fn call_RpoNumber_ref_RpoNumber_ref(self, __t: RpoNumber, __u: RpoNumber) -> bool { __t.op_lt(__u) }

    #[inline]
    pub unsafe fn call_Variable_ref_Variable_ref(self, __t: Variable, __u: Variable) -> bool { __t.op_lt(__u) }

    #[inline]
    pub unsafe fn call_OpIndex_ref_OpIndex_ref(self, __t: OpIndex, __u: OpIndex) -> bool { __t.op_lt(__u) }

    #[inline]
    pub unsafe fn call_PropertyKey_ref_PropertyKey_ref(self, __t: PropertyKey, __u: PropertyKey) -> bool {
        __t.op_lt(__u)
    }

    #[inline]
    pub unsafe fn __Cr_call_Key_ref_Key_ref_Key_ref_Key_ref_const_374_f9a5d(
        self,
        __t: *const NativeModuleCache_Key,
        __u: *const NativeModuleCache_Key,
    ) -> bool {
        NativeModuleCache_Key::op_lt(__t, __u)
    }

    #[inline]
    pub unsafe fn call_String16_ref_String16_ref(self, __t: *const String16, __u: *const String16) -> bool {
        String16::op_lt(__t, __u)
    }

    #[inline]
    pub unsafe fn call_void_ptr_ptr_ref_94d8(self, __t: *mut *const rt::c_void, __u: *mut *const rt::c_void) -> bool {
        __t < __u
    }

    #[inline]
    pub unsafe fn call_e8e4(self, __t: *mut HeapObjectHeader, __u: *mut HeapObjectHeader) -> bool { __t < __u }

    #[inline]
    pub unsafe fn call_u32_u32_ref(self, __t: u32, __u: u32) -> bool { __t < __u }

    #[inline]
    pub unsafe fn __Cr_call_Isolate_ptr_ref_Isolate_ptr_ref_Isolate_ptr_ref_Isolate_ptr_ref_const_374_b859f(
        self,
        __t: *mut crate::include::v8_isolate::Isolate,
        __u: *mut crate::include::v8_isolate::Isolate,
    ) -> bool {
        __t < __u
    }

    #[inline]
    pub unsafe fn __Cr_call_Isolate_ptr_ref_Isolate_ptr_ref_Isolate_ptr_ref_Isolate_ptr_ref_const_374_1eeb8(
        self,
        __t: *mut Isolate,
        __u: *mut Isolate,
    ) -> bool {
        __t < __u
    }

    #[inline]
    pub unsafe fn call_Label_ptr_ref_Label_ptr_ref(self, __t: *mut Label, __u: *mut Label) -> bool { __t < __u }

    #[inline]
    pub unsafe fn call_Variable_ptr_ref_1049(
        self,
        __t: *mut crate::src::ast::variables::Variable,
        __u: *mut crate::src::ast::variables::Variable,
    ) -> bool {
        __t < __u
    }

    #[inline]
    pub unsafe fn call_Zone_ptr_ref_Zone_ptr_ref(self, __t: *mut Zone, __u: *mut Zone) -> bool { __t < __u }

    #[inline]
    pub unsafe fn call_ef70(self, __t: *mut ZoneObject, __u: *mut ZoneObject) -> bool { __t < __u }

    #[inline]
    pub unsafe fn call_47f6(
        self,
        __t: *mut crate::src::compiler::schedule::BasicBlock,
        __u: *mut crate::src::compiler::schedule::BasicBlock,
    ) -> bool {
        __t < __u
    }

    #[inline]
    pub unsafe fn call_565a(self, __t: *mut InstructionOperand, __u: *mut InstructionOperand) -> bool { __t < __u }

    #[inline]
    pub unsafe fn __Cr_call_Node_ptr_ref_Node_ptr_ref_Node_ptr_ref_Node_ptr_ref_const_374_d77fb(
        self,
        __t: *mut Node,
        __u: *mut Node,
    ) -> bool {
        __t < __u
    }

    #[inline]
    pub unsafe fn call_7792(self, __t: *mut TopLevelLiveRange, __u: *mut TopLevelLiveRange) -> bool { __t < __u }

    #[inline]
    pub unsafe fn call_e25a(self, __t: *mut BasicBlock, __u: *mut BasicBlock) -> bool { __t < __u }

    #[inline]
    pub unsafe fn call_35f8(self, __t: *mut InlinedAllocation, __u: *mut InlinedAllocation) -> bool { __t < __u }

    #[inline]
    pub unsafe fn call_a4c4(self, __t: *mut ValueNode, __u: *mut ValueNode) -> bool { __t < __u }

    #[inline]
    pub unsafe fn __Cr_call_void_ptr_ref_void_ptr_ref_void_ptr_ref_void_ptr_ref_const_374_2f3dc(
        self,
        __t: *mut rt::c_void,
        __u: *mut rt::c_void,
    ) -> bool {
        __t < __u
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct greater_i32 {
    pub _empty: u8,
}

impl greater_i32 {
    #[inline]
    pub unsafe fn call(self, __x: i32, __y: i32) -> bool { __x > __y }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct logical_not_usize {
    pub _empty: u8,
}

impl logical_not_usize {
    #[inline]
    pub unsafe fn call(self, __x: usize) -> bool { __x == 0 }
}
