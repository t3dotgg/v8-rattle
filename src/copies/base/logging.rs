// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::include::cppgc::heap::Heap_MarkingType;
use crate::include::libplatform::libplatform::IdleTaskSupport;
use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_internal::ManagedTypeId;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_primitive::{String__Encoding, String__ExternalStringResourceBase};
use crate::include::v8_promise::Promise_PromiseState;
use crate::include::v8_script::ScriptCompiler_StreamedSource_Encoding;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, op_ge_strong_ordering};
use crate::src::ast::scopes::{DeclarationScope, Scope, Scope_ScopeLookupMode};
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::{CmpEQImpl_i32_usize, CmpLEImpl_i32_usize};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::{JSDispatchHandle, SharedFlag, op_eq_JSDispatchHandle_ref, op_eq_SharedFlag_ref};
use crate::src::base::thread_id::ThreadId;
use crate::src::base::unique_array::{UniqueArray_u32, op_eq_u32};
use crate::src::builtins::builtins_console::Enum;
use crate::src::codegen::bailout_reason::BailoutReason;
use crate::src::codegen::compiler::CompilationJob_Status;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineSemantic, MachineType};
use crate::src::codegen::reloc_info::RelocInfo_Mode;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister, YMMRegister};
use crate::src::common::code_memory_access::ThreadIsolation_JitAllocationType;
use crate::src::common::globals::{
    AllocationSpace, DeoptimizeKind, ExternalArrayType, InlineCacheState, ResultSentinel, ScopeType,
};
use crate::src::compiler::backend::code_generator::CodeGenerator_CodeGenResult;
use crate::src::compiler::backend::instruction::Instruction;
use crate::src::compiler::backend::register_allocator::{LifetimePosition, UsePosition};
use crate::src::compiler::backend::register_allocator_verifier::RegisterAllocatorVerifier_ConstraintType;
use crate::src::compiler::common_operator::BranchSemantics;
use crate::src::compiler::heap_refs::{ObjectDataKind, OddballType};
use crate::src::compiler::js_heap_broker::JSHeapBroker_BrokerMode;
use crate::src::compiler::opcodes::IrOpcode_Value;
use crate::src::compiler::processed_feedback::ProcessedFeedback_Kind;
use crate::src::compiler::schedule::{BasicBlock, BasicBlock_Control};
use crate::src::compiler::turboshaft::operations::{
    AtomicRMWOp_BinOp, ConvertJSPrimitiveToUntaggedOp_InputAssumptions, ConvertJSPrimitiveToUntaggedOp_UntaggedKind,
    ConvertUntaggedToJSPrimitiveOp_InputInterpretation, JSStackCheckOp_Kind,
};
use crate::src::compiler::turboshaft::random_rescheduling_phase::ReschedulingReducer_60b4_OpState;
use crate::src::compiler::turboshaft::representations::{RegisterRepresentation, op_eq_MaybeRegisterRepresentation};
use crate::src::compiler::turboshaft::utils::{any_of_Inlineability_Inlineability, op_eq_Inlineability_3d39};
use crate::src::compiler::use_info::{Truncation, TypeCheckKind};
use crate::src::copies::base::flags::Flags_Flag_usize;
use crate::src::copies::lib::__hash_table::{__hash_const_iterator_cac3, op_ne___hash_const_iterator_cac3_ref};
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_const_usize_ptr, op_eq___wrap_iter_const_usize_ptr_ref};
use crate::src::copies::lib::map::{
    __map_iterator_9963, __map_iterator_ea85, __map_iterator_f981, op_eq___map_iterator_f981_ref,
    op_ne___map_iterator_9963_ref, op_ne___map_iterator_ea85_ref,
};
use crate::src::copies::lib::unordered_map::{
    __hash_map_const_iterator_0c72, __hash_map_const_iterator_59bc, __hash_map_iterator_c569,
    op_eq___hash_map_const_iterator_0c72_ref, op_eq___hash_map_const_iterator_59bc_ref,
    op_eq___hash_map_iterator_c569_ref,
};
use crate::src::debug::debug_interface::Builtin;
use crate::src::deoptimizer::translated_state::{
    StorageKind, TranslatedFrame_HandleState, TranslatedFrame_Kind, TranslatedFrame_iterator, TranslatedValue,
    TranslatedValue_Kind, TranslatedValue_MaterializationState,
};
use crate::src::deoptimizer::translation_opcode::TranslationOpcode;
use crate::src::execution::frames::StackFrame_Type;
use crate::src::flags::flags_impl::Flag_SetBy;
use crate::src::handles::handles::Handle_Object;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::heap::Heap_HeapState;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::ic::ic::FastCloneObjectMode;
use crate::src::init::v8::V8StartupState;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::maglev::maglev_ir::{FieldType, ValueNode, ValueRepresentation};
use crate::src::maglev::maglev_known_node_aspects::EnsureTypeResult;
use crate::src::maglev::maglev_regalloc_node_info::InputLocation;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::compressed_slots::CompressedMaybeObjectSlot;
use crate::src::objects::contexts::Context_Field;
use crate::src::objects::deoptimization_data::DeoptimizationLiteralKind;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_vector::FeedbackIterator_State;
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::function_syntax_kind::FunctionSyntaxKind;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array_buffer::{ArrayBufferExtension_Age, ArrayBufferExtension_GcState};
use crate::src::objects::lookup::LookupIterator_State;
use crate::src::objects::map_updater::MapUpdater_State;
use crate::src::objects::property_details::{PropertyCellType, PropertyConstness, PropertyKind, PropertyLocation};
use crate::src::objects::shared_function_info::SharedFunctionInfo_Inlineability;
use crate::src::objects::slots::FullMaybeObjectSlot;
use crate::src::objects::tagged::{
    Tagged_BytecodeArray, Tagged_FieldType, Tagged_HeapObject, Tagged_JSFunction, Tagged_JSGlobalProxy,
    Tagged_JSObject, Tagged_JSPrototype, Tagged_JSReceiver, Tagged_Map, Tagged_MaybeObject, Tagged_NameDictionary,
    Tagged_NumberDictionary, Tagged_Object, Tagged_ReadOnly_Map, Tagged_ReadOnly_Null, Tagged_ReadOnly_TheHole,
    Tagged_ScopeInfo, Tagged_Script, Tagged_SharedFunctionInfo, Tagged_Smi, Tagged_String_, Tagged_SwissNameDictionary,
    Tagged_WasmDispatchTable, Tagged_Weak_SharedFunctionInfo,
};
use crate::src::regexp::regexp_nodes::{EndNode_Action, Node};
use crate::src::sandbox::code_entrypoint_tag::CodeEntrypointTag;
use crate::src::sandbox::testing::SandboxTesting_Mode;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::snapshot::references::SnapshotSpace;
use crate::src::wasm::canonical_types::TypeCanonicalizer_CanonicalType_Kind;
use crate::src::wasm::module_instantiate::ImportCallKind;
use crate::src::wasm::stacks::{JumpBuffer_StackState, StackMemory};
use crate::src::wasm::streaming_decoder::StreamingDecoder_StreamState;
use crate::src::wasm::value_type::{CanonicalValueType, IndependentValueType, ModuleTypeIndex, ValueKind, ValueType};
use crate::src::wasm::wasm_code_manager::WasmCode_Kind;
use crate::src::wasm::wasm_module::WasmModule;

#[inline(always)]
pub unsafe fn CmpEQImpl_i8_i8(lhs: i8, rhs: i8) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_5a6c(lhs: __map_iterator_f981, rhs: __map_iterator_f981) -> bool {
    op_eq___map_iterator_f981_ref(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_3d85(lhs: __wrap_iter_const_usize_ptr, rhs: __wrap_iter_const_usize_ptr) -> bool {
    op_eq___wrap_iter_const_usize_ptr_ref(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_const_u8_ptr_const_u8_ptr(lhs: *const u8, rhs: *const u8) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_b7f5(
    lhs: *const String__ExternalStringResourceBase,
    rhs: *const String__ExternalStringResourceBase,
) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_d0a9(lhs: AddressRegion, rhs: AddressRegion) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_395b(lhs: Flags_Flag_usize, rhs: Flags_Flag_usize) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_1908(lhs: JSDispatchHandle, rhs: JSDispatchHandle) -> bool {
    op_eq_JSDispatchHandle_ref(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_SharedFlag_ref_SharedFlag_ref(lhs: SharedFlag, rhs: SharedFlag) -> bool {
    op_eq_SharedFlag_ref(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_ThreadId_ref_ThreadId_ref(lhs: ThreadId, rhs: ThreadId) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_1f9a(lhs: *const UniqueArray_u32, rhs: *const UniqueArray_u32) -> bool { op_eq_u32(lhs, rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_5604(lhs: FullMaybeObjectSlot, rhs: FullMaybeObjectSlot) -> bool { lhs.base.op_eq(rhs.base) }

#[inline(always)]
pub unsafe fn CmpEQImpl_0611(lhs: InternalIndex, rhs: InternalIndex) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_MachineType_ref_MachineType_ref(lhs: MachineType, rhs: MachineType) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_fae9(lhs: Tagged_BytecodeArray, rhs: Tagged_BytecodeArray) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_deaa(lhs: Tagged_HeapObject, rhs: Tagged_Script) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_8300(lhs: Tagged_JSFunction, rhs: Tagged_Object) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_da7e(lhs: Tagged_JSGlobalProxy, rhs: Tagged_JSGlobalProxy) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_5bb1(lhs: Tagged_JSGlobalProxy, rhs: Tagged_JSReceiver) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_e869(lhs: Tagged_JSObject, rhs: Tagged_JSPrototype) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Tagged_Map_ref_Tagged_Map_ref(lhs: Tagged_Map, rhs: Tagged_Map) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Tagged_Map_ref_d225(lhs: Tagged_Map, rhs: Tagged_ReadOnly_Map) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_0648(lhs: Tagged_NameDictionary, rhs: Tagged_NameDictionary) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_617b(lhs: Tagged_NumberDictionary, rhs: Tagged_NumberDictionary) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_478f(lhs: Tagged_Object, rhs: Tagged_FieldType) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Tagged_Object_ref_Tagged_Map_ref(lhs: Tagged_Object, rhs: Tagged_Map) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_5af9(lhs: Tagged_Object, rhs: Tagged_Object) -> bool { lhs.base.op_eq_1_usize(rhs.base) }

#[inline(always)]
pub unsafe fn CmpEQImpl_917f(lhs: Tagged_Object, rhs: Tagged_ReadOnly_Null) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_ee2b(lhs: Tagged_Object, rhs: Tagged_SharedFunctionInfo) -> bool {
    lhs.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Tagged_Object_ref_Tagged_Smi_ref(lhs: Tagged_Object, rhs: Tagged_Smi) -> bool {
    lhs.base.op_eq_1_usize(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_6c20(lhs: Tagged_ReadOnly_TheHole, rhs: Tagged_Object) -> bool {
    lhs.base.base.base.op_eq_1_usize(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_50af(lhs: Tagged_ScopeInfo, rhs: Tagged_ScopeInfo) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_7a1b(lhs: Tagged_SharedFunctionInfo, rhs: Tagged_SharedFunctionInfo) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_8239(lhs: Tagged_SwissNameDictionary, rhs: Tagged_SwissNameDictionary) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_6299(lhs: Tagged_MaybeObject, rhs: Tagged_MaybeObject) -> bool {
    lhs.base.op_eq_0_usize(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_803f(lhs: Tagged_WasmDispatchTable, rhs: Tagged_WasmDispatchTable) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_62a1(lhs: Tagged_Weak_SharedFunctionInfo, rhs: Tagged_MaybeObject) -> bool {
    lhs.base.base.op_eq_0_usize(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_iterator_ref_iterator_ref(
    lhs: TranslatedFrame_iterator,
    rhs: TranslatedFrame_iterator,
) -> bool {
    lhs.op_eq(rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_XMMRegister_ref_XMMRegister_ref(lhs: XMMRegister, rhs: XMMRegister) -> bool {
    lhs.base.op_eq(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_YMMRegister_ref_YMMRegister_ref(lhs: YMMRegister, rhs: YMMRegister) -> bool {
    lhs.base.base.op_eq(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_5758(lhs: *const BasicBlock, rhs: *mut BasicBlock) -> bool { lhs == rhs as *const BasicBlock }

#[inline(always)]
pub unsafe fn CmpEQImpl_3d2c(lhs: *const Instruction, rhs: *mut Instruction) -> bool {
    lhs == rhs as *const Instruction
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Truncation_ref_Truncation_ref(lhs: Truncation, rhs: Truncation) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_7eb8(lhs: RegisterRepresentation, rhs: RegisterRepresentation) -> bool {
    op_eq_MaybeRegisterRepresentation(lhs.base, rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_fd9b(lhs: *const InputLocation, rhs: *const InputLocation) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_db87(lhs: CanonicalValueType, rhs: CanonicalValueType) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_46fe(lhs: ModuleTypeIndex, rhs: ModuleTypeIndex) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_ValueType_ref_fe50(lhs: ValueType, rhs: IndependentValueType) -> bool { rhs.op_eq(lhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_bedd(lhs: *const WasmModule, rhs: *const WasmModule) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_void_ptr_ptr_void_ptr_ptr(lhs: *mut *const rt::c_void, rhs: *mut *const rt::c_void) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_const_void_ptr_void_ptr(lhs: *const rt::c_void, rhs: *mut rt::c_void) -> bool {
    lhs == rhs as *const rt::c_void
}

#[inline(always)]
pub unsafe fn CmpEQImpl_MarkingType_MarkingType(lhs: Heap_MarkingType, rhs: Heap_MarkingType) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_f64(lhs: i32, rhs: f64) -> bool { lhs as f64 == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_isize(lhs: i32, rhs: isize) -> bool { lhs as isize == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_ResultSentinel(lhs: i32, rhs: ResultSentinel) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_isize_i32(lhs: isize, rhs: i32) -> bool { lhs == rhs as isize }

#[inline(always)]
pub unsafe fn CmpEQImpl_isize_isize(lhs: isize, rhs: isize) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_u8_u8(lhs: u8, rhs: u8) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_u32_u32(lhs: u32, rhs: u32) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_u32_usize(lhs: u32, rhs: usize) -> bool { lhs as usize == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_usize_ptr_usize_ptr(lhs: *mut usize, rhs: *mut usize) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_usize_u32(lhs: usize, rhs: u32) -> bool { lhs == rhs as usize }

#[inline(always)]
pub unsafe fn CmpEQImpl_u16_usize(lhs: u16, rhs: usize) -> bool { lhs as usize == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_u16_u16(lhs: u16, rhs: u16) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_Isolate_ptr_Isolate_ptr_Isolate_ptr_Isolate_ptr_424_fae69(
    lhs: *mut Isolate,
    rhs: *mut Isolate,
) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_c72d(lhs: ModuleImportPhase, rhs: ModuleImportPhase) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_PromiseState_PromiseState(lhs: Promise_PromiseState, rhs: Promise_PromiseState) -> bool {
    lhs as i32 == rhs as i32
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Encoding_Encoding(lhs: String__Encoding, rhs: String__Encoding) -> bool {
    lhs as i32 == rhs as i32
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Builtin_Builtin(lhs: Builtin, rhs: Builtin) -> bool { lhs as i32 == rhs as i32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_bc2e(lhs: FastCloneObjectMode, rhs: FastCloneObjectMode) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_StorageKind_u8(lhs: StorageKind, rhs: u8) -> bool { lhs as i32 == rhs as i32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_AllocationSpace_AllocationSpace(lhs: AllocationSpace, rhs: AllocationSpace) -> bool {
    lhs as i32 == rhs as i32
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Age_Age(lhs: ArrayBufferExtension_Age, rhs: ArrayBufferExtension_Age) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_GcState_GcState(lhs: ArrayBufferExtension_GcState, rhs: ArrayBufferExtension_GcState) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_BasePage_ptr_BasePage_ptr(lhs: *mut BasePage, rhs: *mut BasePage) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_6a02(lhs: CodeEntrypointTag, rhs: CodeEntrypointTag) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_CodeKind_CodeKind(lhs: CodeKind, rhs: CodeKind) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_Status_Status(lhs: CompilationJob_Status, rhs: CompilationJob_Status) -> bool {
    lhs as i32 == rhs as i32
}

#[inline(always)]
pub unsafe fn CmpEQImpl_DeoptimizeKind_DeoptimizeKind(lhs: DeoptimizeKind, rhs: DeoptimizeKind) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_ElementsKind_ElementsKind(lhs: ElementsKind, rhs: ElementsKind) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_3948(lhs: ExternalArrayType, rhs: ExternalArrayType) -> bool { lhs as i32 == rhs as i32 }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_State_State_State_State_424_75f30(
    lhs: FeedbackIterator_State,
    rhs: FeedbackIterator_State,
) -> bool {
    lhs as i32 == rhs as i32
}

#[inline(always)]
pub unsafe fn CmpEQImpl_FunctionKind_FunctionKind(lhs: FunctionKind, rhs: FunctionKind) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_3f9d(lhs: FunctionSyntaxKind, rhs: FunctionSyntaxKind) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_HeapState_HeapState(lhs: Heap_HeapState, rhs: Heap_HeapState) -> bool {
    lhs as i32 == rhs as i32
}

#[inline(always)]
pub unsafe fn CmpEQImpl_InlineCacheState_609f(lhs: InlineCacheState, rhs: InlineCacheState) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_InstanceType_InstanceType(lhs: InstanceType, rhs: InstanceType) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_Isolate_ptr_const_Isolate_ptr(
    lhs: *mut crate::src::execution::isolate::Isolate,
    rhs: *const crate::src::execution::isolate::Isolate,
) -> bool {
    lhs as *const crate::src::execution::isolate::Isolate == rhs
}

#[inline(always)]
pub unsafe fn base_CmpEQImpl_Isolate_ptr_Isolate_ptr_Isolate_ptr_Isolate_ptr_424_2eaa5(
    lhs: *mut crate::src::execution::isolate::Isolate,
    rhs: *mut crate::src::execution::isolate::Isolate,
) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn base_CmpEQImpl_State_State_State_State_424_ec6b3(
    lhs: LookupIterator_State,
    rhs: LookupIterator_State,
) -> bool {
    lhs as i32 == rhs as i32
}

#[inline(always)]
pub unsafe fn CmpEQImpl_44dc(lhs: MachineRepresentation, rhs: MachineRepresentation) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_MachineSemantic_MachineSemantic(lhs: MachineSemantic, rhs: MachineSemantic) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_ManagedTypeId_ManagedTypeId(lhs: ManagedTypeId, rhs: ManagedTypeId) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_State_State_State_State_424_aa97b(lhs: MapUpdater_State, rhs: MapUpdater_State) -> bool {
    lhs as i32 == rhs as i32
}

#[inline(always)]
pub unsafe fn CmpEQImpl_MemoryChunk_ptr_MemoryChunk_ptr(lhs: *mut MemoryChunk, rhs: *mut MemoryChunk) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_PropertyCellType_3795(lhs: PropertyCellType, rhs: PropertyCellType) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_0fd6(lhs: PropertyConstness, rhs: PropertyConstness) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_PropertyKind_PropertyKind(lhs: PropertyKind, rhs: PropertyKind) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_PropertyLocation_6aea(lhs: PropertyLocation, rhs: PropertyLocation) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_Mode_Mode_Mode_Mode_424_bd4d8(lhs: RelocInfo_Mode, rhs: RelocInfo_Mode) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn base_CmpEQImpl_Mode_Mode_Mode_Mode_424_ed4cc(lhs: SandboxTesting_Mode, rhs: SandboxTesting_Mode) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Scope_ptr_DeclarationScope_ptr(lhs: *mut Scope, rhs: *mut DeclarationScope) -> bool {
    lhs == rhs as *mut Scope
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Scope_ptr_Scope_ptr(lhs: *mut Scope, rhs: *mut Scope) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_ScopeLookupMode_ScopeLookupMode(
    lhs: Scope_ScopeLookupMode,
    rhs: Scope_ScopeLookupMode,
) -> bool {
    lhs as i32 == rhs as i32
}

#[inline(always)]
pub unsafe fn CmpEQImpl_ScopeType_ScopeType(lhs: ScopeType, rhs: ScopeType) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_Inlineability_d30f(
    lhs: SharedFunctionInfo_Inlineability,
    rhs: any_of_Inlineability_Inlineability,
) -> bool {
    op_eq_Inlineability_3d39(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_SnapshotSpace_SnapshotSpace(lhs: SnapshotSpace, rhs: SnapshotSpace) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_Type_Type(lhs: StackFrame_Type, rhs: StackFrame_Type) -> bool { lhs as i32 == rhs as i32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_1867(lhs: ThreadIsolation_JitAllocationType, rhs: ThreadIsolation_JitAllocationType) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_HandleState_HandleState(
    lhs: TranslatedFrame_HandleState,
    rhs: TranslatedFrame_HandleState,
) -> bool {
    lhs as i32 == rhs as i32
}

#[inline(always)]
pub unsafe fn base_CmpEQImpl_Kind_Kind_Kind_Kind_424_e9a96(
    lhs: TranslatedFrame_Kind,
    rhs: TranslatedFrame_Kind,
) -> bool {
    lhs as i32 == rhs as i32
}

#[inline(always)]
pub unsafe fn CmpEQImpl_e1a2(lhs: *mut TranslatedValue, rhs: *mut TranslatedValue) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_Kind_Kind_Kind_Kind_424_4e293(
    lhs: TranslatedValue_Kind,
    rhs: TranslatedValue_Kind,
) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_1360(
    lhs: TranslatedValue_MaterializationState,
    rhs: TranslatedValue_MaterializationState,
) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_bcfc(lhs: TranslationOpcode, rhs: TranslationOpcode) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_5d94(lhs: TrustedPointerTag, rhs: TrustedPointerTag) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_BasicBlock_ptr_BasicBlock_ptr(lhs: *mut BasicBlock, rhs: *mut BasicBlock) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_Control_Control(lhs: BasicBlock_Control, rhs: BasicBlock_Control) -> bool {
    lhs as i32 == rhs as i32
}

#[inline(always)]
pub unsafe fn CmpEQImpl_BranchSemantics_BranchSemantics(lhs: BranchSemantics, rhs: BranchSemantics) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_CodeGenResult_CodeGenResult(
    lhs: CodeGenerator_CodeGenResult,
    rhs: CodeGenerator_CodeGenResult,
) -> bool {
    lhs as i32 == rhs as i32
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Value_Value(lhs: IrOpcode_Value, rhs: IrOpcode_Value) -> bool { lhs as i32 == rhs as i32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_BrokerMode_BrokerMode(lhs: JSHeapBroker_BrokerMode, rhs: JSHeapBroker_BrokerMode) -> bool {
    lhs as i32 == rhs as i32
}

#[inline(always)]
pub unsafe fn CmpEQImpl_ObjectDataKind_ObjectDataKind(lhs: ObjectDataKind, rhs: ObjectDataKind) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_OddballType_OddballType(lhs: OddballType, rhs: OddballType) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_Kind_Kind_Kind_Kind_424_e19e8(
    lhs: ProcessedFeedback_Kind,
    rhs: ProcessedFeedback_Kind,
) -> bool {
    lhs as i32 == rhs as i32
}

#[inline(always)]
pub unsafe fn CmpEQImpl_e5c3(lhs: *mut *mut UsePosition, rhs: *mut *mut UsePosition) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_BinOp_BinOp(lhs: AtomicRMWOp_BinOp, rhs: AtomicRMWOp_BinOp) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_InputAssumptions_903b(
    lhs: ConvertJSPrimitiveToUntaggedOp_InputAssumptions,
    rhs: ConvertJSPrimitiveToUntaggedOp_InputAssumptions,
) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_UntaggedKind_UntaggedKind(
    lhs: ConvertJSPrimitiveToUntaggedOp_UntaggedKind,
    rhs: ConvertJSPrimitiveToUntaggedOp_UntaggedKind,
) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_a0ad(
    lhs: ConvertUntaggedToJSPrimitiveOp_InputInterpretation,
    rhs: ConvertUntaggedToJSPrimitiveOp_InputInterpretation,
) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn base_CmpEQImpl_Kind_Kind_Kind_Kind_424_7b285(lhs: JSStackCheckOp_Kind, rhs: JSStackCheckOp_Kind) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_OpState_OpState(
    lhs: ReschedulingReducer_60b4_OpState,
    rhs: ReschedulingReducer_60b4_OpState,
) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Bytecode_Bytecode(lhs: Bytecode, rhs: Bytecode) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_f9cc(lhs: *mut InputLocation, rhs: *const InputLocation) -> bool {
    lhs as *const InputLocation == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_2c4b(lhs: ValueRepresentation, rhs: ValueRepresentation) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_FieldType_FieldType(lhs: FieldType, rhs: FieldType) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_Action_Action(lhs: EndNode_Action, rhs: EndNode_Action) -> bool { lhs as i32 == rhs as i32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_StackState_StackState(lhs: JumpBuffer_StackState, rhs: JumpBuffer_StackState) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_StreamState_StreamState(
    lhs: StreamingDecoder_StreamState,
    rhs: StreamingDecoder_StreamState,
) -> bool {
    lhs as i32 == rhs as i32
}

#[inline(always)]
pub unsafe fn base_CmpEQImpl_Kind_Kind_Kind_Kind_424_30a40(
    lhs: TypeCanonicalizer_CanonicalType_Kind,
    rhs: TypeCanonicalizer_CanonicalType_Kind,
) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_ValueKind_ValueKind(lhs: ValueKind, rhs: ValueKind) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn base_CmpEQImpl_Kind_Kind_Kind_Kind_424_84097(lhs: WasmCode_Kind, rhs: WasmCode_Kind) -> bool {
    lhs as i32 == rhs as i32
}

#[inline(always)]
pub unsafe fn CmpEQImpl_IdleTaskSupport_IdleTaskSupport(lhs: IdleTaskSupport, rhs: IdleTaskSupport) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_void_ptr_u8_ptr(lhs: *mut rt::c_void, rhs: *mut u8) -> bool { lhs == rhs as *mut rt::c_void }

#[inline(always)]
pub unsafe fn CmpNEImpl_dd16(lhs: __hash_const_iterator_cac3, rhs: __hash_const_iterator_cac3) -> bool {
    op_ne___hash_const_iterator_cac3_ref(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_6c1d(lhs: __hash_map_const_iterator_0c72, rhs: __hash_map_const_iterator_0c72) -> bool {
    !op_eq___hash_map_const_iterator_0c72_ref(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_0d19(lhs: __hash_map_const_iterator_59bc, rhs: __hash_map_const_iterator_59bc) -> bool {
    !op_eq___hash_map_const_iterator_59bc_ref(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_164c(lhs: __hash_map_iterator_c569, rhs: __hash_map_iterator_c569) -> bool {
    !op_eq___hash_map_iterator_c569_ref(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_8afe(lhs: __map_iterator_9963, rhs: __map_iterator_9963) -> bool {
    op_ne___map_iterator_9963_ref(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_9327(lhs: __map_iterator_ea85, rhs: __map_iterator_ea85) -> bool {
    op_ne___map_iterator_ea85_ref(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_da35(lhs: __wrap_iter_const_usize_ptr, rhs: __wrap_iter_const_usize_ptr) -> bool {
    !op_eq___wrap_iter_const_usize_ptr_ref(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_Register_ref_Register_ref(lhs: Register, rhs: Register) -> bool { lhs.base.op_ne(rhs.base) }

#[inline(always)]
pub unsafe fn CmpNEImpl_3cd4(lhs: Tagged_String_, rhs: Tagged_String_) -> bool {
    lhs.base.base.op_ne_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_i32_i32(lhs: i32, rhs: i32) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_i32_isize(lhs: i32, rhs: isize) -> bool { lhs as isize != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_mutrtcvoid_Node_ptr(lhs: *mut rt::c_void, rhs: *mut Node) -> bool { !rhs.is_null() }

#[inline(always)]
pub unsafe fn CmpNEImpl_u32_u32(lhs: u32, rhs: u32) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_fn_fn(
    lhs: Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize>,
    rhs: Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize>,
) -> bool {
    rt::fn_address(lhs) != rt::fn_address(rhs)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_u16_u16(lhs: u16, rhs: u16) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_83cf(lhs: ModuleImportPhase, rhs: ModuleImportPhase) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_Encoding_Encoding(
    lhs: ScriptCompiler_StreamedSource_Encoding,
    rhs: ScriptCompiler_StreamedSource_Encoding,
) -> bool {
    lhs as i32 != rhs as i32
}

#[inline(always)]
pub unsafe fn CmpNEImpl_SideEffectType_SideEffectType(lhs: SideEffectType, rhs: SideEffectType) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_V8StartupState_V8StartupState(lhs: V8StartupState, rhs: V8StartupState) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_GcState_GcState(lhs: ArrayBufferExtension_GcState, rhs: ArrayBufferExtension_GcState) -> bool {
    lhs != rhs
}

#[inline(always)]
pub unsafe fn CmpNEImpl_Builtin_Builtin(
    lhs: crate::src::builtins::builtins::Builtin,
    rhs: crate::src::builtins::builtins::Builtin,
) -> bool {
    lhs != rhs
}

#[inline(always)]
pub unsafe fn CmpNEImpl_CodeKind_CodeKind(lhs: CodeKind, rhs: CodeKind) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_Status_Status(lhs: CompilationJob_Status, rhs: CompilationJob_Status) -> bool {
    lhs as i32 != rhs as i32
}

#[inline(always)]
pub unsafe fn CmpNEImpl_37ee(lhs: DeoptimizationLiteralKind, rhs: DeoptimizationLiteralKind) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_ElementsKind_ElementsKind(lhs: ElementsKind, rhs: ElementsKind) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_SetBy_SetBy(lhs: Flag_SetBy, rhs: Flag_SetBy) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_State_State(lhs: LookupIterator_State, rhs: LookupIterator_State) -> bool {
    lhs as i32 != rhs as i32
}

#[inline(always)]
pub unsafe fn CmpNEImpl_PropertyCellType_46f0(lhs: PropertyCellType, rhs: PropertyCellType) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_Mode_Mode(lhs: SandboxTesting_Mode, rhs: SandboxTesting_Mode) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_ScopeType_ScopeType(lhs: ScopeType, rhs: ScopeType) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_Type_Type(lhs: StackFrame_Type, rhs: StackFrame_Type) -> bool { lhs as i32 != rhs as i32 }

#[inline(always)]
pub unsafe fn CmpNEImpl_c985(
    lhs: TranslatedValue_MaterializationState,
    rhs: TranslatedValue_MaterializationState,
) -> bool {
    lhs != rhs
}

#[inline(always)]
pub unsafe fn CmpNEImpl_Control_Control(lhs: BasicBlock_Control, rhs: BasicBlock_Control) -> bool {
    lhs as i32 != rhs as i32
}

#[inline(always)]
pub unsafe fn CmpNEImpl_Value_Value(lhs: IrOpcode_Value, rhs: IrOpcode_Value) -> bool { lhs as i32 != rhs as i32 }

#[inline(always)]
pub unsafe fn CmpNEImpl_Node_ptr_Node_ptr(
    lhs: *mut crate::src::compiler::node::Node,
    rhs: *mut crate::src::compiler::node::Node,
) -> bool {
    lhs != rhs
}

#[inline(always)]
pub unsafe fn CmpNEImpl_ConstraintType_ConstraintType(
    lhs: RegisterAllocatorVerifier_ConstraintType,
    rhs: RegisterAllocatorVerifier_ConstraintType,
) -> bool {
    lhs as i32 != rhs as i32
}

#[inline(always)]
pub unsafe fn CmpNEImpl_TypeCheckKind_TypeCheckKind(lhs: TypeCheckKind, rhs: TypeCheckKind) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_5c58(
    lhs: *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    rhs: *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock,
) -> bool {
    lhs != rhs
}

#[inline(always)]
pub unsafe fn CmpNEImpl_EnsureTypeResult_ef6b(lhs: EnsureTypeResult, rhs: EnsureTypeResult) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_ValueNode_ptr_ValueNode_ptr(lhs: *mut ValueNode, rhs: *mut ValueNode) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_ImportCallKind_ImportCallKind(lhs: ImportCallKind, rhs: ImportCallKind) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_StackMemory_ptr_mutrtcvoid(lhs: *mut StackMemory, rhs: *mut rt::c_void) -> bool {
    !lhs.is_null()
}

#[inline(always)]
pub unsafe fn CmpNEImpl_StreamState_StreamState(
    lhs: StreamingDecoder_StreamState,
    rhs: StreamingDecoder_StreamState,
) -> bool {
    lhs as i32 != rhs as i32
}

#[inline(always)]
pub unsafe fn CmpNEImpl_void_ptr_void_ptr(lhs: *mut rt::c_void, rhs: *mut rt::c_void) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpLEImpl_90f3(lhs: CompressedMaybeObjectSlot, rhs: CompressedMaybeObjectSlot) -> bool {
    lhs.base.op_le(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpLEImpl_f64_f64(lhs: f64, rhs: f64) -> bool { lhs <= rhs }

#[inline(always)]
pub unsafe fn CmpLEImpl_f32_f32(lhs: f32, rhs: f32) -> bool { lhs <= rhs }

#[inline(always)]
pub unsafe fn CmpLEImpl_isize_isize(lhs: isize, rhs: isize) -> bool { lhs <= rhs }

#[inline(always)]
pub unsafe fn CmpLEImpl_u32_u32(lhs: u32, rhs: u32) -> bool { lhs <= rhs }

#[inline(always)]
pub unsafe fn CmpLEImpl_u32_usize(lhs: u32, rhs: usize) -> bool { lhs as usize <= rhs }

#[inline(always)]
pub unsafe fn CmpLEImpl_usize_u32(lhs: usize, rhs: u32) -> bool { lhs <= rhs as usize }

#[inline(always)]
pub unsafe fn CmpLEImpl_u16_u16(lhs: u16, rhs: u16) -> bool { lhs <= rhs }

#[inline(always)]
pub unsafe fn CmpLEImpl_InstanceType_InstanceType(lhs: InstanceType, rhs: InstanceType) -> bool { lhs <= rhs }

#[inline(always)]
pub unsafe fn CmpLTImpl_8a3e(lhs: LifetimePosition, rhs: LifetimePosition) -> bool { lhs.op_lt(rhs) }

#[inline(always)]
pub unsafe fn CmpLTImpl_const_void_ptr_const_u8_ptr(lhs: *const rt::c_void, rhs: *const u8) -> bool {
    lhs < rhs as *const rt::c_void
}

#[inline(always)]
pub unsafe fn CmpLTImpl_i32_i16(lhs: i32, rhs: i16) -> bool { lhs < rhs as i32 }

#[inline(always)]
pub unsafe fn CmpLTImpl_isize_isize(lhs: isize, rhs: isize) -> bool { lhs < rhs }

#[inline(always)]
pub unsafe fn CmpLTImpl_u32_u32(lhs: u32, rhs: u32) -> bool { lhs < rhs }

#[inline(always)]
pub unsafe fn CmpLTImpl_u32_usize(lhs: u32, rhs: usize) -> bool { (lhs as usize) < rhs }

#[inline(always)]
pub unsafe fn CmpLTImpl_usize_u32(lhs: usize, rhs: u32) -> bool { lhs < rhs as usize }

#[inline(always)]
pub unsafe fn CmpLTImpl_usize_u16(lhs: usize, rhs: u16) -> bool { lhs < rhs as usize }

#[inline(always)]
pub unsafe fn CmpLTImpl_BailoutReason_BailoutReason(lhs: BailoutReason, rhs: BailoutReason) -> bool { lhs < rhs }

#[inline(always)]
pub unsafe fn CmpLTImpl_09e0(lhs: *mut Handle_Object, rhs: *mut Handle_Object) -> bool { lhs < rhs }

#[inline(always)]
pub unsafe fn CmpGEImpl_TimeDelta_ref_TimeDelta_ref(lhs: TimeDelta, rhs: TimeDelta) -> bool {
    op_ge_strong_ordering(lhs.op_cmp(rhs), _CmpUnspecifiedParam { _empty: 0 })
}

#[inline(always)]
pub unsafe fn CmpGEImpl_const_void_ptr_const_void_ptr(lhs: *const rt::c_void, rhs: *const rt::c_void) -> bool {
    lhs >= rhs
}

#[inline(always)]
pub unsafe fn CmpGEImpl_i32_i32(lhs: i32, rhs: i32) -> bool { lhs >= rhs }

#[inline(always)]
pub unsafe fn CmpGEImpl_isize_isize(lhs: isize, rhs: isize) -> bool { lhs >= rhs }

#[inline(always)]
pub unsafe fn CmpGEImpl_u32_usize(lhs: u32, rhs: usize) -> bool { lhs as usize >= rhs }

#[inline(always)]
pub unsafe fn CmpGEImpl_usize_u8(lhs: usize, rhs: u8) -> bool { lhs >= rhs as usize }

#[inline(always)]
pub unsafe fn CmpGEImpl_InstanceType_InstanceType(lhs: InstanceType, rhs: InstanceType) -> bool { lhs >= rhs }

#[inline(always)]
pub unsafe fn CmpGTImpl_4f2d(lhs: LifetimePosition, rhs: LifetimePosition) -> bool { lhs.op_gt(rhs) }

#[inline(always)]
pub unsafe fn CmpGTImpl_i32_isize(lhs: i32, rhs: isize) -> bool { lhs as isize > rhs }

#[inline(always)]
pub unsafe fn CmpGTImpl_u32_u32(lhs: u32, rhs: u32) -> bool { lhs > rhs }

#[inline(always)]
pub unsafe fn CmpGTImpl_usize_u32(lhs: usize, rhs: u32) -> bool { lhs > rhs as usize }

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_u32(lhs: i32, rhs: u32) -> bool { lhs >= 0 && lhs as u32 == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_u16(lhs: i32, rhs: u16) -> bool { lhs >= 0 && lhs as u32 == rhs as u32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_Enum(lhs: i32, rhs: Enum) -> bool { lhs >= 0 && lhs as u32 == rhs }

#[inline(always)]
pub unsafe fn CmpLTImpl_i32_u32(lhs: i32, rhs: u32) -> bool { lhs < 0 || (lhs as u32) < rhs }

#[inline(always)]
pub unsafe fn CmpLTImpl_i32_usize(lhs: i32, rhs: usize) -> bool { lhs < 0 || (lhs as u32 as usize) < rhs }

#[inline(always)]
pub unsafe fn CmpLTImpl_i32_Field(lhs: i32, rhs: Context_Field) -> bool { lhs < 0 || (lhs as u32) < rhs }

#[inline(always)]
pub unsafe fn CmpLEImpl_i32_u8(lhs: i32, rhs: u8) -> bool { lhs <= 0 || lhs as u32 <= rhs as u32 }

#[inline(always)]
pub unsafe fn CmpLEImpl_i32_u32(lhs: i32, rhs: u32) -> bool { lhs <= 0 || lhs as u32 <= rhs }

#[inline(always)]
pub unsafe fn CmpLEImpl_i32_u16(lhs: i32, rhs: u16) -> bool { lhs <= 0 || lhs as u32 <= rhs as u32 }

#[inline(always)]
pub unsafe fn CmpNEImpl_i32_u32(lhs: i32, rhs: u32) -> bool { !CmpEQImpl_i32_u32(lhs, rhs) }

#[inline(always)]
pub unsafe fn CmpGTImpl_i32_u8(lhs: i32, rhs: u8) -> bool { !CmpLEImpl_i32_u8(lhs, rhs) }

#[inline(always)]
pub unsafe fn CmpGTImpl_i32_u32(lhs: i32, rhs: u32) -> bool { !CmpLEImpl_i32_u32(lhs, rhs) }

#[inline(always)]
pub unsafe fn CmpGTImpl_i32_usize(lhs: i32, rhs: usize) -> bool { !CmpLEImpl_i32_usize(lhs, rhs) }

#[inline(always)]
pub unsafe fn CmpGTImpl_i32_u16(lhs: i32, rhs: u16) -> bool { !CmpLEImpl_i32_u16(lhs, rhs) }

#[inline(always)]
pub unsafe fn CmpGEImpl_i32_u32(lhs: i32, rhs: u32) -> bool { !CmpLTImpl_i32_u32(lhs, rhs) }

#[inline(always)]
pub unsafe fn CmpGEImpl_i32_usize(lhs: i32, rhs: usize) -> bool { !CmpLTImpl_i32_usize(lhs, rhs) }

#[inline(always)]
pub unsafe fn CmpGEImpl_i32_Field(lhs: i32, rhs: Context_Field) -> bool { !CmpLTImpl_i32_Field(lhs, rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_u32_i32(lhs: u32, rhs: i32) -> bool { CmpEQImpl_i32_u32(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_usize_i32(lhs: usize, rhs: i32) -> bool { CmpEQImpl_i32_usize(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_u16_i32(lhs: u16, rhs: i32) -> bool { CmpEQImpl_i32_u16(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_Enum_i32(lhs: Enum, rhs: i32) -> bool { CmpEQImpl_i32_Enum(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpNEImpl_u32_i32(lhs: u32, rhs: i32) -> bool { CmpNEImpl_i32_u32(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpLTImpl_u8_i32(lhs: u8, rhs: i32) -> bool { CmpGTImpl_i32_u8(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpLTImpl_u32_i32(lhs: u32, rhs: i32) -> bool { CmpGTImpl_i32_u32(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpLTImpl_usize_i32(lhs: usize, rhs: i32) -> bool { CmpGTImpl_i32_usize(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpLTImpl_u16_i32(lhs: u16, rhs: i32) -> bool { CmpGTImpl_i32_u16(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpLEImpl_u32_i32(lhs: u32, rhs: i32) -> bool { CmpGEImpl_i32_u32(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpLEImpl_usize_i32(lhs: usize, rhs: i32) -> bool { CmpGEImpl_i32_usize(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpGTImpl_u32_i32(lhs: u32, rhs: i32) -> bool { CmpLTImpl_i32_u32(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpGTImpl_usize_i32(lhs: usize, rhs: i32) -> bool { CmpLTImpl_i32_usize(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpGEImpl_u32_i32(lhs: u32, rhs: i32) -> bool { CmpLEImpl_i32_u32(rhs, lhs) }
