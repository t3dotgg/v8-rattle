// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::include::cppgc::heap::HeapMarkingType;
use crate::include::libplatform::libplatform::IdleTaskSupport;
use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_internal::ManagedTypeId;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_primitive::StringEncoding;
use crate::include::v8_promise::PromiseState;
use crate::include::v8_script::StreamedSourceEncoding;
use crate::lib::compare::{CmpUnspecifiedParam, ge};
use crate::lib::map::{__map_iterator, eq, ne};
use crate::lib::tree::{TreeIteratorJitAllocation, TreeIteratorU8Ptr, TreeNodeJitAllocation, TreeNodeU8Ptr};
use crate::src::ast::scopes::{DeclarationScope, Scope, ScopeLookupMode};
use crate::src::base::logging;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::flags::Flags;
use crate::src::base::logging::cmp_le_impl_i32_2;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::thread_id::ThreadId;
use crate::src::builtins::builtins;
use crate::src::builtins::builtins_console::Enum;
use crate::src::codegen::bailout_reason::BailoutReason;
use crate::src::codegen::compiler::CompilationJobStatus;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineSemantic, MachineType};
use crate::src::codegen::reloc_info::RelocInfoMode;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister, YMMRegister};
use crate::src::common::code_memory_access::{JitAllocation, JitAllocationType};
use crate::src::common::globals::{AllocationSpace, DeoptimizeKind, InlineCacheState, ResultSentinel, ScopeType};
use crate::src::compiler::node;
use crate::src::compiler::backend::code_generator::CodeGenResult;
use crate::src::compiler::backend::register_allocator::LifetimePosition;
use crate::src::compiler::backend::register_allocator_verifier::ConstraintType;
use crate::src::compiler::common_operator::BranchSemantics;
use crate::src::compiler::heap_refs::{ObjectDataKind, OddballType};
use crate::src::compiler::js_heap_broker::BrokerMode;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::processed_feedback::ProcessedFeedbackKind;
use crate::src::compiler::schedule::BasicBlockControl;
use crate::src::compiler::turboshaft::{representations, utils};
use crate::src::compiler::turboshaft::operations::{
    AtomicRMWOpBinOp, ConvertJSPrimitiveToUntaggedOpInputAssumptions, ConvertJSPrimitiveToUntaggedOpUntaggedKind,
    ConvertUntaggedToJSPrimitiveOpInputInterpretation, JSStackCheckOpKind,
};
use crate::src::compiler::turboshaft::random_rescheduling_phase::OpState;
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::utils::any_of;
use crate::src::compiler::use_info::{Truncation, TypeCheckKind};
use crate::src::debug::debug_interface::Builtin;
use crate::src::deoptimizer::translated_state::{
    HandleState, MaterializationState, StorageKind, TranslatedFrameIterator, TranslatedFrameKind, TranslatedValueKind,
};
use crate::src::deoptimizer::translation_opcode::TranslationOpcode;
use crate::src::execution::frames::StackFrameType;
use crate::src::flags::flags_impl::SetBy;
use crate::src::handles::handles::Handle;
use crate::src::heap::heap::HeapState;
use crate::src::heap::memory_chunk::MemoryChunkFlag;
use crate::src::ic::ic::FastCloneObjectMode;
use crate::src::init::v8::V8StartupState;
use crate::src::interpreter::bytecodes;
use crate::src::maglev::maglev_ir;
use crate::src::maglev::maglev_ir::ValueRepresentation;
use crate::src::maglev::maglev_known_node_aspects::EnsureTypeResult;
use crate::src::maglev::maglev_regalloc_node_info::InputLocation;
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::compressed_slots::CompressedMaybeObjectSlot;
use crate::src::objects::contexts::ContextField;
use crate::src::objects::deoptimization_data::DeoptimizationLiteralKind;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_vector::FeedbackIteratorState;
use crate::src::objects::field_type::FieldType;
use crate::src::objects::function_kind::FunctionKind;
use crate::src::objects::function_syntax_kind::FunctionSyntaxKind;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array_buffer::{ArrayBufferExtensionAge, GcState};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::lookup::LookupIteratorState;
use crate::src::objects::map::Map;
use crate::src::objects::map_updater::MapUpdaterState;
use crate::src::objects::objects::Object;
use crate::src::objects::property_details::{PropertyCellType, PropertyConstness, PropertyKind, PropertyLocation};
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::{SharedFunctionInfo, SharedFunctionInfoInlineability};
use crate::src::objects::slots::FullMaybeObjectSlot;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{
    Tagged, TaggedHeapObject, TaggedJSPrototype, TaggedMapReadOnly, TaggedMaybeObject, TaggedObject, TaggedSmi,
    TaggedTheHoleReadOnly, TaggedWeak, Weak,
};
use crate::src::regexp::regexp_nodes::{EndNodeAction, Node};
use crate::src::sandbox::code_entrypoint_tag::CodeEntrypointTag;
use crate::src::sandbox::testing::SandboxTestingMode;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::snapshot::read_only_serializer_deserializer::Bytecode;
use crate::src::snapshot::references::SnapshotSpace;
use crate::src::wasm::canonical_types::CanonicalTypeKind;
use crate::src::wasm::module_instantiate::ImportCallKind;
use crate::src::wasm::stacks::{StackMemory, StackState};
use crate::src::wasm::streaming_decoder::StreamState;
use crate::src::wasm::value_type::{CanonicalValueType, IndependentValueType, ModuleTypeIndex, ValueKind, ValueType};
use crate::src::wasm::wasm_code_manager::WasmCodeKind;
use crate::src::wasm::wasm_module::WasmModule;

#[inline(always)]
pub unsafe fn cmp_eq_impl_i8(lhs: i8, rhs: i8) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_ptr_ptr___value_type___tree_iterator___map_iterator(
    lhs: __map_iterator<TreeIteratorU8Ptr>,
    rhs: __map_iterator<TreeIteratorU8Ptr>,
) -> bool {
    eq::<*mut *const rt::c_void, *mut u8, TreeNodeU8Ptr>(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_address_region(lhs: AddressRegion, rhs: AddressRegion) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_memory_chunk_flag(
    lhs: Flags<MemoryChunkFlag, usize>,
    rhs: Flags<MemoryChunkFlag, usize>,
) -> bool {
    lhs.eq_memory_chunk_flag(rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_thread_id(lhs: ThreadId, rhs: ThreadId) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_full_maybe_object_slot(lhs: FullMaybeObjectSlot, rhs: FullMaybeObjectSlot) -> bool {
    lhs.base.eq(rhs.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_internal_index(lhs: InternalIndex, rhs: InternalIndex) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_machine_type(lhs: MachineType, rhs: MachineType) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_heap_object(lhs: TaggedHeapObject, rhs: Tagged<Script>) -> bool { lhs.base.eq(rhs.base.base) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_js_function(lhs: Tagged<JSFunction>, rhs: TaggedObject) -> bool { lhs.base.base.eq(rhs.base) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_js_object(lhs: Tagged<JSObject>, rhs: TaggedJSPrototype) -> bool {
    lhs.base.base.eq(rhs.base.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_map(lhs: Tagged<Map>, rhs: TaggedMapReadOnly) -> bool { lhs.base.base.eq(rhs.base.base.base) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_field_type_2(lhs: TaggedObject, rhs: Tagged<FieldType, TaggedObject>) -> bool {
    lhs.base.eq(rhs.base.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_object_2(lhs: TaggedObject, rhs: Tagged<Map>) -> bool { lhs.base.eq(rhs.base.base) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_object(lhs: TaggedObject, rhs: TaggedObject) -> bool { lhs.base.eq(rhs.base) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_shared_function_info_2(lhs: TaggedObject, rhs: Tagged<SharedFunctionInfo>) -> bool {
    lhs.base.eq(rhs.base.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_smi(lhs: TaggedObject, rhs: TaggedSmi) -> bool { lhs.base.eq(rhs.base) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_the_hole(lhs: TaggedTheHoleReadOnly, rhs: TaggedObject) -> bool {
    lhs.base.base.base.eq(rhs.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_maybe_object(lhs: TaggedMaybeObject, rhs: TaggedMaybeObject) -> bool { lhs.base.eq(rhs.base) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_shared_function_info(
    lhs: TaggedWeak<Weak<SharedFunctionInfo>>,
    rhs: TaggedMaybeObject,
) -> bool {
    lhs.base.base.eq(rhs.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_translated_frame_iterator(
    lhs: TranslatedFrameIterator,
    rhs: TranslatedFrameIterator,
) -> bool {
    lhs.eq(rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_xmm_register(lhs: XMMRegister, rhs: XMMRegister) -> bool { lhs.base.eq(rhs.base) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_ymm_register(lhs: YMMRegister, rhs: YMMRegister) -> bool { lhs.base.base.eq(rhs.base.base) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_truncation(lhs: Truncation, rhs: Truncation) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_register_representation(lhs: RegisterRepresentation, rhs: RegisterRepresentation) -> bool {
    representations::eq(lhs.base, rhs.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_canonical_value_type(lhs: CanonicalValueType, rhs: CanonicalValueType) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_module_type_index(lhs: ModuleTypeIndex, rhs: ModuleTypeIndex) -> bool { lhs.eq(rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_value_type(lhs: ValueType, rhs: IndependentValueType) -> bool { rhs.eq(lhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_wasm_module(lhs: *const WasmModule, rhs: *const WasmModule) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_void(lhs: *mut *const rt::c_void, rhs: *mut *const rt::c_void) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_void_2(lhs: *const rt::c_void, rhs: *mut rt::c_void) -> bool {
    lhs == rhs as *const rt::c_void
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_marking_type(lhs: HeapMarkingType, rhs: HeapMarkingType) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_f64(lhs: i32, rhs: f64) -> bool { lhs as f64 == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_isize_i32(lhs: i32, rhs: isize) -> bool { lhs as isize == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_i32_2(lhs: i32, rhs: ResultSentinel) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_i32(lhs: isize, rhs: i32) -> bool { lhs == rhs as isize }

#[inline(always)]
pub unsafe fn cmp_eq_impl_isize_isize(lhs: isize, rhs: isize) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_u8_2(lhs: u8, rhs: Bytecode) -> bool { lhs as i32 == rhs as i32 }

#[inline(always)]
pub unsafe fn cmp_eq_impl_u32(lhs: usize, rhs: u32) -> bool { lhs == rhs as usize }

#[inline(always)]
pub unsafe fn cmp_eq_impl_usize(lhs: u16, rhs: usize) -> bool { lhs as usize == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_module_import_phase(lhs: ModuleImportPhase, rhs: ModuleImportPhase) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_promise_state(lhs: PromiseState, rhs: PromiseState) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_string_encoding(lhs: StringEncoding, rhs: StringEncoding) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_builtin(lhs: Builtin, rhs: Builtin) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_fast_clone_object_mode(lhs: FastCloneObjectMode, rhs: FastCloneObjectMode) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_storage_kind(lhs: StorageKind, rhs: u8) -> bool { lhs as i32 == rhs as i32 }

#[inline(always)]
pub unsafe fn cmp_eq_impl_allocation_space(lhs: AllocationSpace, rhs: AllocationSpace) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_array_buffer_extension_age(
    lhs: ArrayBufferExtensionAge,
    rhs: ArrayBufferExtensionAge,
) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_gc_state(lhs: GcState, rhs: GcState) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_code_entrypoint_tag(lhs: CodeEntrypointTag, rhs: CodeEntrypointTag) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_code_kind(lhs: CodeKind, rhs: CodeKind) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_compilation_job_status(lhs: CompilationJobStatus, rhs: CompilationJobStatus) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_deoptimize_kind(lhs: DeoptimizeKind, rhs: DeoptimizeKind) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_elements_kind(lhs: ElementsKind, rhs: ElementsKind) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_feedback_iterator_state(lhs: FeedbackIteratorState, rhs: FeedbackIteratorState) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_function_kind(lhs: FunctionKind, rhs: FunctionKind) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_function_syntax_kind(lhs: FunctionSyntaxKind, rhs: FunctionSyntaxKind) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_heap_state(lhs: HeapState, rhs: HeapState) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_inline_cache_state(lhs: InlineCacheState, rhs: InlineCacheState) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_lookup_iterator_state(lhs: LookupIteratorState, rhs: LookupIteratorState) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_machine_representation(lhs: MachineRepresentation, rhs: MachineRepresentation) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_machine_semantic(lhs: MachineSemantic, rhs: MachineSemantic) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_managed_type_id(lhs: ManagedTypeId, rhs: ManagedTypeId) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_map_updater_state(lhs: MapUpdaterState, rhs: MapUpdaterState) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_property_cell_type(lhs: PropertyCellType, rhs: PropertyCellType) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_property_constness(lhs: PropertyConstness, rhs: PropertyConstness) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_property_kind(lhs: PropertyKind, rhs: PropertyKind) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_property_location(lhs: PropertyLocation, rhs: PropertyLocation) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_reloc_info_mode(lhs: RelocInfoMode, rhs: RelocInfoMode) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_sandbox_testing_mode(lhs: SandboxTestingMode, rhs: SandboxTestingMode) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_scope(lhs: *mut Scope, rhs: *mut DeclarationScope) -> bool { lhs == rhs as *mut Scope }

#[inline(always)]
pub unsafe fn cmp_eq_impl_scope_lookup_mode(lhs: ScopeLookupMode, rhs: ScopeLookupMode) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_scope_type(lhs: ScopeType, rhs: ScopeType) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_shared_function_info_inlineability(
    lhs: SharedFunctionInfoInlineability,
    rhs: any_of<SharedFunctionInfoInlineability>,
) -> bool {
    utils::eq::<SharedFunctionInfoInlineability>(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_snapshot_space(lhs: SnapshotSpace, rhs: SnapshotSpace) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_jit_allocation_type(lhs: JitAllocationType, rhs: JitAllocationType) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_handle_state(lhs: HandleState, rhs: HandleState) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_translated_frame_kind(lhs: TranslatedFrameKind, rhs: TranslatedFrameKind) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_translated_value_kind(lhs: TranslatedValueKind, rhs: TranslatedValueKind) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_materialization_state(lhs: MaterializationState, rhs: MaterializationState) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_translation_opcode(lhs: TranslationOpcode, rhs: TranslationOpcode) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_trusted_pointer_tag(lhs: TrustedPointerTag, rhs: TrustedPointerTag) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_basic_block_control(lhs: BasicBlockControl, rhs: BasicBlockControl) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_branch_semantics(lhs: BranchSemantics, rhs: BranchSemantics) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_code_gen_result(lhs: CodeGenResult, rhs: CodeGenResult) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_ir_opcode_value(lhs: IrOpcodeValue, rhs: IrOpcodeValue) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_broker_mode(lhs: BrokerMode, rhs: BrokerMode) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_object_data_kind(lhs: ObjectDataKind, rhs: ObjectDataKind) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_oddball_type(lhs: OddballType, rhs: OddballType) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_processed_feedback_kind(lhs: ProcessedFeedbackKind, rhs: ProcessedFeedbackKind) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_bin_op(lhs: AtomicRMWOpBinOp, rhs: AtomicRMWOpBinOp) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_input_assumptions(
    lhs: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    rhs: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_untagged_kind(
    lhs: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
    rhs: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_input_interpretation(
    lhs: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
    rhs: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_js_stack_check_op_kind(lhs: JSStackCheckOpKind, rhs: JSStackCheckOpKind) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_op_state(lhs: OpState, rhs: OpState) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_bytecode(lhs: bytecodes::Bytecode, rhs: bytecodes::Bytecode) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_input_location(lhs: *mut InputLocation, rhs: *const InputLocation) -> bool {
    lhs as *const InputLocation == rhs
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_value_representation(lhs: ValueRepresentation, rhs: ValueRepresentation) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_field_type(lhs: maglev_ir::FieldType, rhs: maglev_ir::FieldType) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_end_node_action(lhs: EndNodeAction, rhs: EndNodeAction) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_stack_state(lhs: StackState, rhs: StackState) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_stream_state(lhs: StreamState, rhs: StreamState) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_canonical_type_kind(lhs: CanonicalTypeKind, rhs: CanonicalTypeKind) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_value_kind(lhs: ValueKind, rhs: ValueKind) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_wasm_code_kind(lhs: WasmCodeKind, rhs: WasmCodeKind) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_idle_task_support(lhs: IdleTaskSupport, rhs: IdleTaskSupport) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_u8(lhs: *mut rt::c_void, rhs: *mut u8) -> bool { lhs == rhs as *mut rt::c_void }

#[inline(always)]
pub unsafe fn cmp_ne_impl_usize(
    lhs: __map_iterator<TreeIteratorJitAllocation>,
    rhs: __map_iterator<TreeIteratorJitAllocation>,
) -> bool {
    ne::<usize, JitAllocation, TreeNodeJitAllocation>(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_register(lhs: Register, rhs: Register) -> bool { lhs.base.ne(rhs.base) }

#[inline(always)]
pub unsafe fn cmp_ne_impl_string(lhs: Tagged<String>, rhs: Tagged<String>) -> bool { lhs.base.base.ne(rhs.base.base) }

#[inline(always)]
pub unsafe fn cmp_ne_impl_i32(lhs: i32, rhs: i32) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_isize(lhs: i32, rhs: isize) -> bool { lhs as isize != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_mutrtcvoid(lhs: *mut rt::c_void, rhs: *mut Node) -> bool { !rhs.is_null() }

#[inline(always)]
pub unsafe fn cmp_ne_impl_u32(lhs: u32, rhs: u32) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_fn(
    lhs: Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize>,
    rhs: Option<unsafe fn(*mut rt::c_void, usize, usize) -> usize>,
) -> bool {
    rt::fn_address(lhs) != rt::fn_address(rhs)
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_u16(lhs: u16, rhs: u16) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_module_import_phase(lhs: ModuleImportPhase, rhs: ModuleImportPhase) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_streamed_source_encoding(lhs: StreamedSourceEncoding, rhs: StreamedSourceEncoding) -> bool {
    lhs != rhs
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_side_effect_type(lhs: SideEffectType, rhs: SideEffectType) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_v8_startup_state(lhs: V8StartupState, rhs: V8StartupState) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_gc_state(lhs: GcState, rhs: GcState) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_builtin(lhs: builtins::Builtin, rhs: builtins::Builtin) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_code_kind(lhs: CodeKind, rhs: CodeKind) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_compilation_job_status(lhs: CompilationJobStatus, rhs: CompilationJobStatus) -> bool {
    lhs != rhs
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_deoptimization_literal_kind(
    lhs: DeoptimizationLiteralKind,
    rhs: DeoptimizationLiteralKind,
) -> bool {
    lhs != rhs
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_elements_kind(lhs: ElementsKind, rhs: ElementsKind) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_set_by(lhs: SetBy, rhs: SetBy) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_lookup_iterator_state(lhs: LookupIteratorState, rhs: LookupIteratorState) -> bool {
    lhs != rhs
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_property_cell_type(lhs: PropertyCellType, rhs: PropertyCellType) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_sandbox_testing_mode(lhs: SandboxTestingMode, rhs: SandboxTestingMode) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_scope_type(lhs: ScopeType, rhs: ScopeType) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_stack_frame_type(lhs: StackFrameType, rhs: StackFrameType) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_materialization_state(lhs: MaterializationState, rhs: MaterializationState) -> bool {
    lhs != rhs
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_basic_block_control(lhs: BasicBlockControl, rhs: BasicBlockControl) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_ir_opcode_value(lhs: IrOpcodeValue, rhs: IrOpcodeValue) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_node(lhs: *mut node::Node, rhs: *mut node::Node) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_constraint_type(lhs: ConstraintType, rhs: ConstraintType) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_type_check_kind(lhs: TypeCheckKind, rhs: TypeCheckKind) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_ensure_type_result(lhs: EnsureTypeResult, rhs: EnsureTypeResult) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_import_call_kind(lhs: ImportCallKind, rhs: ImportCallKind) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_stack_memory(lhs: *mut StackMemory, rhs: *mut rt::c_void) -> bool { !lhs.is_null() }

#[inline(always)]
pub unsafe fn cmp_ne_impl_stream_state(lhs: StreamState, rhs: StreamState) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_le_impl_compressed_maybe_object_slot(
    lhs: CompressedMaybeObjectSlot,
    rhs: CompressedMaybeObjectSlot,
) -> bool {
    lhs.base.le(rhs.base)
}

#[inline(always)]
pub unsafe fn cmp_le_impl_f64(lhs: f64, rhs: f64) -> bool { lhs <= rhs }

#[inline(always)]
pub unsafe fn cmp_le_impl_f32(lhs: f32, rhs: f32) -> bool { lhs <= rhs }

#[inline(always)]
pub unsafe fn cmp_le_impl_isize(lhs: isize, rhs: isize) -> bool { lhs <= rhs }

#[inline(always)]
pub unsafe fn cmp_le_impl_u32(lhs: u32, rhs: u32) -> bool { lhs <= rhs }

#[inline(always)]
pub unsafe fn cmp_le_impl_usize_2(lhs: u32, rhs: usize) -> bool { lhs as usize <= rhs }

#[inline(always)]
pub unsafe fn cmp_le_impl_usize(lhs: usize, rhs: u32) -> bool { lhs <= rhs as usize }

#[inline(always)]
pub unsafe fn cmp_lt_impl(lhs: LifetimePosition, rhs: LifetimePosition) -> bool { lhs.lt(rhs) }

#[inline(always)]
pub unsafe fn cmp_lt_impl_lhs_str(lhs: *const rt::c_void, rhs: *const u8) -> bool { lhs < rhs as *const rt::c_void }

#[inline(always)]
pub unsafe fn cmp_lt_impl_lhs_i16(lhs: i32, rhs: i16) -> bool { lhs < rhs as i32 }

#[inline(always)]
pub unsafe fn cmp_lt_impl_lhs_isize(lhs: isize, rhs: isize) -> bool { lhs < rhs }

#[inline(always)]
pub unsafe fn cmp_lt_impl_lhs_u32_2(lhs: u32, rhs: u32) -> bool { lhs < rhs }

#[inline(always)]
pub unsafe fn cmp_lt_impl_lhs_usize(lhs: u32, rhs: usize) -> bool { (lhs as usize) < rhs }

#[inline(always)]
pub unsafe fn cmp_lt_impl_lhs_u32(lhs: usize, rhs: u32) -> bool { lhs < rhs as usize }

#[inline(always)]
pub unsafe fn cmp_lt_impl_lhs_u16(lhs: usize, rhs: u16) -> bool { lhs < rhs as usize }

#[inline(always)]
pub unsafe fn cmp_lt_impl_lhs_bailout_reason(lhs: BailoutReason, rhs: BailoutReason) -> bool { (lhs as u8) < rhs as u8 }

#[inline(always)]
pub unsafe fn cmp_lt_impl_lhs_object(lhs: *mut Handle<Object>, rhs: *mut Handle<Object>) -> bool { lhs < rhs }

#[inline(always)]
pub unsafe fn cmp_ge_impl_time_delta(lhs: TimeDelta, rhs: TimeDelta) -> bool {
    ge(lhs.cmp(rhs), CmpUnspecifiedParam { _empty: 0 })
}

#[inline(always)]
pub unsafe fn cmp_ge_impl_void(lhs: *const rt::c_void, rhs: *const rt::c_void) -> bool { lhs >= rhs }

#[inline(always)]
pub unsafe fn cmp_ge_impl_i32(lhs: i32, rhs: i32) -> bool { lhs >= rhs }

#[inline(always)]
pub unsafe fn cmp_ge_impl_isize(lhs: isize, rhs: isize) -> bool { lhs >= rhs }

#[inline(always)]
pub unsafe fn cmp_ge_impl_u32(lhs: u32, rhs: usize) -> bool { lhs as usize >= rhs }

#[inline(always)]
pub unsafe fn cmp_ge_impl_usize(lhs: usize, rhs: u8) -> bool { lhs >= rhs as usize }

#[inline(always)]
pub unsafe fn cmp_ge_impl_instance_type(lhs: InstanceType, rhs: InstanceType) -> bool { lhs >= rhs }

#[inline(always)]
pub unsafe fn cmp_gt_impl(lhs: LifetimePosition, rhs: LifetimePosition) -> bool { lhs.gt(rhs) }

#[inline(always)]
pub unsafe fn cmp_gt_impl_i32(lhs: i32, rhs: isize) -> bool { lhs as isize > rhs }

#[inline(always)]
pub unsafe fn cmp_gt_impl_lhs_u32(lhs: u32, rhs: u32) -> bool { lhs > rhs }

#[inline(always)]
pub unsafe fn cmp_gt_impl_lhs_usize(lhs: usize, rhs: u32) -> bool { lhs > rhs as usize }

#[inline(always)]
pub unsafe fn cmp_eq_impl_i32_3(lhs: i32, rhs: Enum) -> bool { lhs >= 0 && lhs as u32 == rhs }

#[inline(always)]
pub unsafe fn cmp_lt_impl_i32_u32(lhs: i32, rhs: u32) -> bool { lhs < 0 || (lhs as u32) < rhs }

#[inline(always)]
pub unsafe fn cmp_lt_impl_i32_usize(lhs: i32, rhs: usize) -> bool { lhs < 0 || (lhs as u32 as usize) < rhs }

#[inline(always)]
pub unsafe fn cmp_lt_impl_i32_context_field(lhs: i32, rhs: ContextField) -> bool {
    lhs < 0 || (lhs as u32) < rhs as u32
}

#[inline(always)]
pub unsafe fn cmp_le_impl_i32_u8(lhs: i32, rhs: u8) -> bool { lhs <= 0 || lhs as u32 <= rhs as u32 }

#[inline(always)]
pub unsafe fn cmp_le_impl_i32_u32(lhs: i32, rhs: u32) -> bool { lhs <= 0 || lhs as u32 <= rhs }

#[inline(always)]
pub unsafe fn cmp_le_impl_i32_u16(lhs: i32, rhs: u16) -> bool { lhs <= 0 || lhs as u32 <= rhs as u32 }

#[inline(always)]
pub unsafe fn cmp_ne_impl_i32_2(lhs: i32, rhs: u32) -> bool { !logging::cmp_eq_impl_i32_2(lhs, rhs) }

#[inline(always)]
pub unsafe fn cmp_gt_impl_i32_usize(lhs: i32, rhs: usize) -> bool { !cmp_le_impl_i32_2(lhs, rhs) }

#[inline(always)]
pub unsafe fn cmp_ge_impl_i32_context_field(lhs: i32, rhs: ContextField) -> bool {
    !cmp_lt_impl_i32_context_field(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_enum(lhs: Enum, rhs: i32) -> bool { cmp_eq_impl_i32_3(rhs, lhs) }

#[inline(always)]
pub unsafe fn cmp_ne_impl_u32_2(lhs: u32, rhs: i32) -> bool { cmp_ne_impl_i32_2(rhs, lhs) }

#[inline(always)]
pub unsafe fn cmp_lt_impl_usize(lhs: usize, rhs: i32) -> bool { cmp_gt_impl_i32_usize(rhs, lhs) }

#[inline(always)]
pub unsafe fn cmp_le_impl_u32_2(lhs: u32, rhs: i32) -> bool { logging::cmp_ge_impl_i32::<u32>(rhs, lhs) }

#[inline(always)]
pub unsafe fn cmp_le_impl_usize_3(lhs: usize, rhs: i32) -> bool { logging::cmp_ge_impl_i32::<usize>(rhs, lhs) }

#[inline(always)]
pub unsafe fn cmp_ge_impl_u32_i32(lhs: u32, rhs: i32) -> bool { cmp_le_impl_i32_u32(rhs, lhs) }
