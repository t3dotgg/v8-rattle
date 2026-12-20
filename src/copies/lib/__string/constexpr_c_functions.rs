//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__string/constexpr_c_functions.h

use crate::include::v8_isolate::{Isolate, Isolate_UseCounterFeature};
use crate::include::v8_local_handle::{LocalUnchecked_Message, LocalUnchecked_Module};
use crate::include::v8_profiler::{
    AllocationProfile_Allocation, AllocationProfile_Node, AllocationProfile_Sample, CpuProfileDeoptFrame,
};
use crate::lib::__utility::element_count::__element_count;
use crate::lib::__utility::pair::pair_usize_usize;
use crate::lib::regex::__state_i8;
use crate::lib::variant::variant_HistogramUpdate_4b84;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::discriminated_union::DiscriminatedUnion_f0d8;
use crate::src::base::vector::Vector_const_u8;
use crate::src::builtins::builtins_console::Formatter_State;
use crate::src::codegen::compiler::TurbofanCompilationJob;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::safepoint_table::SafepointTableBuilder_CompressedEntry;
use crate::src::compiler::backend::code_generator_impl::DeoptimizationExit;
use crate::src::compiler::backend::instruction::{Instruction, MoveOperands, RpoNumber};
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::compiler::backend::instruction_selector_impl::CaseInfo;
use crate::src::compiler::backend::register_allocator::{UseInterval, UsePosition};
use crate::src::compiler::bytecode_analysis::BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry;
use crate::src::compiler::bytecode_graph_builder::{
    BytecodeGraphBuilder_ExceptionHandler, BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
};
use crate::src::compiler::control_equivalence::ControlEquivalence_DFSStackEntry;
use crate::src::compiler::escape_analysis::EffectGraphReducer_NodeState;
use crate::src::compiler::graph_reducer::GraphReducer_NodeState;
use crate::src::compiler::heap_refs::ObjectData;
use crate::src::compiler::node::Node;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::simplified_lowering::RepresentationSelector_NodeState;
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::deopt_data::FrameStateData_Instr;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::{Simd128BinopOp_Kind, Simd128UnaryOp_Kind, SwitchOp_Case};
use crate::src::compiler::turboshaft::snapshot_table::{
    FieldValuesTable_SnapshotData, SnapshotTableEntry_9c35, SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    SnapshotTableEntry_OpIndex_VariableData, SnapshotTableEntry_Type_NoKeyData,
    SnapshotTableEntry_ValueNode_ptr_NoKeyData, SnapshotTableEntry_ValueNode_ptr_ObjectField,
    SnapshotTableEntry_ValueType_NoKeyData, SnapshotTableEntry_bool_NoKeyData,
    SnapshotTableEntry_const_ValueNode_ptr_NoKeyData, SnapshotTable_8e6a_SnapshotData,
    SnapshotTable_MapMaskAndOr_SnapshotData, SnapshotTable_OpIndex_VariableData_SnapshotData,
    SnapshotTable_Type_SnapshotData, SnapshotTable_ValueNode_ptr_SnapshotData, SnapshotTable_ValueType_SnapshotData,
    SnapshotTable_bool_SnapshotData, SnapshotTable_const_ValueNode_ptr_SnapshotData,
    turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b, turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
};
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::WasmShuffleAnalyzer_ShuffleWindow;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher_Job;
use crate::src::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, unique_ptr_DelayedEventBase, unique_ptr_IdleTask, unique_ptr_TurbofanCompilationJob,
    unique_ptr_V8ConsoleMessage,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_fn_void_ptr_77475, pair_Nestability_unique_ptr_Task, pair_Tagged_String__i32,
    pair_const_PendingAssessment_ptr_i32, pair_i32_V8StackTraceId,
};
use crate::src::copies::lib::__vector::vector::vector_DeserializationUnit;
use crate::src::debug::debug_coverage::CoverageBlock;
use crate::src::flags::flags_impl::Flag;
use crate::src::handles::handles::{
    DirectHandleUnchecked_JSMessageObject, DirectHandleUnchecked_SourceTextModule, Handle_InState_SourceTextModule_5_6,
    Handle_TrustedObject,
};
use crate::src::heap::allocation_observer::AllocationCounter_AllocationObserverCounter;
use crate::src::heap::cppgc_internal::heap_base::{HeapBase, MoveListener};
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::prefinalizer_handler::PreFinalizer;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector_AllocationObserver;
use crate::src::heap::cppgc_internal::sweeper::Sweeper_SweepingOnMutatorThreadObserver;
use crate::src::heap::heap::HeapObjectAllocationTracker;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::read_only_spaces::ReadOnlyPage;
use crate::src::heap::scavenger::PinnedObjectEntry;
use crate::src::inspector::v8_debugger_agent_impl::V8DebuggerAgentImpl_CachedScript;
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl_HeapSnapshotTask;
use crate::src::interpreter::bytecode_register_optimizer::BytecodeRegisterOptimizer_RegisterInfo;
use crate::src::json::json_stringifier::ContinuationRecord;
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::code_events::LogEventListener;
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder_HandlerTableEntry;
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::maglev_reducer::SubgraphBase_3fd1_Variable;
use crate::src::maglev::maglev_regalloc::StraightForwardRegisterAllocator_SpillSlotInfo;
use crate::src::objects::deoptimization_data::DeoptimizationLiteral;
use crate::src::objects::tagged::{Tagged_Context, Tagged_HeapObject, Tagged_NativeContext};
use crate::src::profiler::heap_snapshot_generator::{HeapEntry, HeapGraphEdge, HeapObjectsMap_EntryInfo};
use crate::src::profiler::profile_generator::{CodeEntryAndPosition, CpuProfile_SampleInfo};
use crate::src::regexp::regexp_ast::{Interval, Tree};
use crate::src::snapshot::serializer_deserializer::SerializeEmbedderFieldsCallback;
use crate::src::snapshot::sort_builtins::Cluster;
use crate::src::wasm::baseline::liftoff_varstate::LiftoffVarState;
use crate::src::wasm::function_compiler::WasmCompilationUnit;
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueKind, ValueType};
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_debug::DebugSideTable_Entry_Value;
use crate::src::wasm::wasm_module::{CallTarget, WasmExport};
use crate::src::zone::zone::Zone;
use crate::third_party::inspector_protocol::crdtp::json::State;

// Because of __is_trivially_equality_comparable_v we know that comparing the object representations is equivalent
// to a std::memcmp(...) == 0. Since we have multiple objects contiguously in memory, we can call memcmp once instead
// of invoking it on every object individually.
#[inline]
pub unsafe fn __constexpr_memcmp_equal_bool_bool(__lhs: *const bool, __rhs: *const bool, __n: __element_count) -> bool {
    let count = __n;
    rt::memcmp(__lhs as *const rt::c_void, __rhs as *const rt::c_void, count.wrapping_mul(size_of::<bool>())) == 0
}

#[inline]
pub unsafe fn __constexpr_memcmp_equal_i8_i8(__lhs: *const i8, __rhs: *const i8, __n: __element_count) -> bool {
    let count = __n;
    rt::memcmp(__lhs as *const rt::c_void, __rhs as *const rt::c_void, count.wrapping_mul(size_of::<i8>())) == 0
}

#[inline]
pub unsafe fn __constexpr_memcmp_equal_i32_i32(__lhs: *const i32, __rhs: *const i32, __n: __element_count) -> bool {
    let count = __n;
    rt::memcmp(__lhs as *const rt::c_void, __rhs as *const rt::c_void, count.wrapping_mul(size_of::<i32>())) == 0
}

#[inline]
pub unsafe fn __constexpr_memcmp_equal_u8_u8(__lhs: *const u8, __rhs: *const u8, __n: __element_count) -> bool {
    let count = __n;
    rt::memcmp(__lhs as *const rt::c_void, __rhs as *const rt::c_void, count.wrapping_mul(size_of::<u8>())) == 0
}

#[inline]
pub unsafe fn __constexpr_memcmp_equal_u32_u32(__lhs: *const u32, __rhs: *const u32, __n: __element_count) -> bool {
    let count = __n;
    rt::memcmp(__lhs as *const rt::c_void, __rhs as *const rt::c_void, count.wrapping_mul(size_of::<u32>())) == 0
}

#[inline]
pub unsafe fn __constexpr_memcmp_equal_u16_u16(__lhs: *const u16, __rhs: *const u16, __n: __element_count) -> bool {
    let count = __n;
    rt::memcmp(__lhs as *const rt::c_void, __rhs as *const rt::c_void, count.wrapping_mul(size_of::<u16>())) == 0
}

#[inline]
pub unsafe fn __constexpr_memcmp_equal_ObjectData_ptr_ObjectData_ptr(
    __lhs: *const *mut ObjectData,
    __rhs: *const *mut ObjectData,
    __n: __element_count,
) -> bool {
    let count = __n;
    rt::memcmp(__lhs as *const rt::c_void, __rhs as *const rt::c_void, count.wrapping_mul(size_of::<*mut ObjectData>()))
        == 0
}

#[inline]
pub unsafe fn __constexpr_memcmp_equal_Instr_Instr(
    __lhs: *const FrameStateData_Instr,
    __rhs: *const FrameStateData_Instr,
    __n: __element_count,
) -> bool {
    let count = __n;
    rt::memcmp(
        __lhs as *const rt::c_void,
        __rhs as *const rt::c_void,
        count.wrapping_mul(size_of::<FrameStateData_Instr>()),
    ) == 0
}

#[inline]
pub unsafe fn __constexpr_memcmp_equal_ValueNode_ptr_ValueNode_ptr(
    __lhs: *const *mut ValueNode,
    __rhs: *const *mut ValueNode,
    __n: __element_count,
) -> bool {
    let count = __n;
    rt::memcmp(__lhs as *const rt::c_void, __rhs as *const rt::c_void, count.wrapping_mul(size_of::<*mut ValueNode>()))
        == 0
}

#[inline]
pub unsafe fn __constexpr_memchr_const_i8_i8(__str: *const i8, __value: i8, __count: usize) -> *const i8 {
    let value_buffer: i8 = (&raw const __value).read_unaligned();
    rt::memchr(__str as *const rt::c_void, value_buffer as i32, __count) as *const i8
}

#[inline]
pub unsafe fn __Cr___constexpr_memchr_const_Kind_Kind_Kind_ptr_Kind_usize_128_c384a(
    __str: *const Simd128BinopOp_Kind,
    mut __value: Simd128BinopOp_Kind,
    __count: usize,
) -> *const Simd128BinopOp_Kind {
    let value_buffer: i8 = (&raw mut __value as *const i8).read_unaligned();
    rt::memchr(__str as *const rt::c_void, value_buffer as i32, __count) as *const Simd128BinopOp_Kind
}

#[inline]
pub unsafe fn __Cr___constexpr_memchr_const_Kind_Kind_Kind_ptr_Kind_usize_128_baaec(
    __str: *const Simd128UnaryOp_Kind,
    mut __value: Simd128UnaryOp_Kind,
    __count: usize,
) -> *const Simd128UnaryOp_Kind {
    let value_buffer: i8 = (&raw mut __value as *const i8).read_unaligned();
    rt::memchr(__str as *const rt::c_void, value_buffer as i32, __count) as *const Simd128UnaryOp_Kind
}

#[inline]
pub unsafe fn __Cr___constexpr_memmove_State_ptr_State_ptr_State_ptr_ptr_State_ptr_ptr___element_count_207_0b7a2(
    __dest: *mut *mut Formatter_State,
    __src: *mut *mut Formatter_State,
    __n: __element_count,
) -> *mut *mut Formatter_State {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut Formatter_State>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_i8_const_i8(__dest: *mut i8, __src: *const i8, __n: __element_count) -> *mut i8 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<i8>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_u16_u16(__dest: *mut u16, __src: *mut u16, __n: __element_count) -> *mut u16 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<u16>()));
    __dest
}

#[inline]
pub unsafe fn __Cr___constexpr_memmove_u16_const_u16_u16_ptr_u16_ptr___element_count_207_86631(
    __dest: *mut u16,
    __src: *const u16,
    __n: __element_count,
) -> *mut u16 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<u16>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_const_i8_ptr_const_i8_ptr(
    __dest: *mut *const i8,
    __src: *const *const i8,
    __n: __element_count,
) -> *mut *const i8 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*const i8>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_const_Block_ptr_const_Block_ptr(
    __dest: *mut *const Block,
    __src: *mut *const Block,
    __n: __element_count,
) -> *mut *const Block {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*const Block>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_BasePage_ptr_BasePage_ptr(
    __dest: *mut *mut BasePage,
    __src: *mut *mut BasePage,
    __n: __element_count,
) -> *mut *mut BasePage {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut BasePage>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_HeapBase_ptr_HeapBase_ptr(
    __dest: *mut *mut HeapBase,
    __src: *mut *mut HeapBase,
    __n: __element_count,
) -> *mut *mut HeapBase {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut HeapBase>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_MoveListener_ptr_5aa0(
    __dest: *mut *mut MoveListener,
    __src: *mut *mut MoveListener,
    __n: __element_count,
) -> *mut *mut MoveListener {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut MoveListener>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_PreFinalizer_PreFinalizer(
    __dest: *mut PreFinalizer,
    __src: *mut PreFinalizer,
    __n: __element_count,
) -> *mut PreFinalizer {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<PreFinalizer>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_05c2(
    __dest: *mut *mut StatsCollector_AllocationObserver,
    __src: *mut *mut StatsCollector_AllocationObserver,
    __n: __element_count,
) -> *mut *mut StatsCollector_AllocationObserver {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut StatsCollector_AllocationObserver>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_22e4(
    __dest: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    __src: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
    __n: __element_count,
) -> *mut *mut Sweeper_SweepingOnMutatorThreadObserver {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut Sweeper_SweepingOnMutatorThreadObserver>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_f64_const_f64(__dest: *mut f64, __src: *const f64, __n: __element_count) -> *mut f64 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<f64>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_f64_f64(__dest: *mut f64, __src: *mut f64, __n: __element_count) -> *mut f64 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<f64>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_f32_const_f32(__dest: *mut f32, __src: *const f32, __n: __element_count) -> *mut f32 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<f32>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_f32_f32(__dest: *mut f32, __src: *mut f32, __n: __element_count) -> *mut f32 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<f32>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_i32_ptr_i32_ptr(
    __dest: *mut *mut i32,
    __src: *mut *mut i32,
    __n: __element_count,
) -> *mut *mut i32 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut i32>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_i32_const_i32(__dest: *mut i32, __src: *const i32, __n: __element_count) -> *mut i32 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<i32>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_i32_i32(__dest: *mut i32, __src: *mut i32, __n: __element_count) -> *mut i32 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<i32>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove___state_i8_ptr___state_i8_ptr(
    __dest: *mut *mut __state_i8,
    __src: *mut *mut __state_i8,
    __n: __element_count,
) -> *mut *mut __state_i8 {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut __state_i8>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_9c5a(
    __dest: *mut *mut pair_const_PendingAssessment_ptr_i32,
    __src: *mut *mut pair_const_PendingAssessment_ptr_i32,
    __n: __element_count,
) -> *mut *mut pair_const_PendingAssessment_ptr_i32 {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut pair_const_PendingAssessment_ptr_i32>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_a603(
    __dest: *mut *mut pair_i32_V8StackTraceId,
    __src: *mut *mut pair_i32_V8StackTraceId,
    __n: __element_count,
) -> *mut *mut pair_i32_V8StackTraceId {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut pair_i32_V8StackTraceId>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_4aec(
    __dest: *mut *mut pair_usize_usize,
    __src: *mut *mut pair_usize_usize,
    __n: __element_count,
) -> *mut *mut pair_usize_usize {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut pair_usize_usize>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_bb57(
    __dest: *mut *mut pair_Tagged_String__i32,
    __src: *mut *mut pair_Tagged_String__i32,
    __n: __element_count,
) -> *mut *mut pair_Tagged_String__i32 {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut pair_Tagged_String__i32>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_1bcc(
    __dest: *mut *mut pair_Nestability_unique_ptr_Task,
    __src: *mut *mut pair_Nestability_unique_ptr_Task,
    __n: __element_count,
) -> *mut *mut pair_Nestability_unique_ptr_Task {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut pair_Nestability_unique_ptr_Task>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_9b32(
    __dest: *mut *mut __Cr_pair_fn_void_ptr_77475,
    __src: *mut *mut __Cr_pair_fn_void_ptr_77475,
    __n: __element_count,
) -> *mut *mut __Cr_pair_fn_void_ptr_77475 {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut __Cr_pair_fn_void_ptr_77475>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_affd(
    __dest: *mut *mut unique_ptr_IdleTask,
    __src: *mut *mut unique_ptr_IdleTask,
    __n: __element_count,
) -> *mut *mut unique_ptr_IdleTask {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut unique_ptr_IdleTask>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_fcc3(
    __dest: *mut *mut __Cr_unique_ptr_Task_abff1,
    __src: *mut *mut __Cr_unique_ptr_Task_abff1,
    __n: __element_count,
) -> *mut *mut __Cr_unique_ptr_Task_abff1 {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut __Cr_unique_ptr_Task_abff1>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_f1ed(
    __dest: *mut *mut unique_ptr_TurbofanCompilationJob,
    __src: *mut *mut unique_ptr_TurbofanCompilationJob,
    __n: __element_count,
) -> *mut *mut unique_ptr_TurbofanCompilationJob {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut unique_ptr_TurbofanCompilationJob>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_893f(
    __dest: *mut *mut unique_ptr_DelayedEventBase,
    __src: *mut *mut unique_ptr_DelayedEventBase,
    __n: __element_count,
) -> *mut *mut unique_ptr_DelayedEventBase {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut unique_ptr_DelayedEventBase>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_cff4(
    __dest: *mut *mut unique_ptr_V8ConsoleMessage,
    __src: *mut *mut unique_ptr_V8ConsoleMessage,
    __n: __element_count,
) -> *mut *mut unique_ptr_V8ConsoleMessage {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut unique_ptr_V8ConsoleMessage>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_1aeb(
    __dest: *mut variant_HistogramUpdate_4b84,
    __src: *mut variant_HistogramUpdate_4b84,
    __n: __element_count,
) -> *mut variant_HistogramUpdate_4b84 {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<variant_HistogramUpdate_4b84>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_9038(
    __dest: *mut *mut vector_DeserializationUnit,
    __src: *mut *mut vector_DeserializationUnit,
    __n: __element_count,
) -> *mut *mut vector_DeserializationUnit {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut vector_DeserializationUnit>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_u8_const_u8(__dest: *mut u8, __src: *const u8, __n: __element_count) -> *mut u8 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<u8>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_u8_u8(__dest: *mut u8, __src: *mut u8, __n: __element_count) -> *mut u8 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<u8>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_u32_const_u32(__dest: *mut u32, __src: *const u32, __n: __element_count) -> *mut u32 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<u32>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_u32_u32(__dest: *mut u32, __src: *mut u32, __n: __element_count) -> *mut u32 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<u32>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_usize_ptr_usize_ptr(
    __dest: *mut *mut usize,
    __src: *mut *mut usize,
    __n: __element_count,
) -> *mut *mut usize {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut usize>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_usize_const_usize(
    __dest: *mut usize,
    __src: *const usize,
    __n: __element_count,
) -> *mut usize {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<usize>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_usize_usize(
    __dest: *mut usize,
    __src: *mut usize,
    __n: __element_count,
) -> *mut usize {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<usize>()));
    __dest
}

#[inline]
pub unsafe fn __Cr___constexpr_memmove_u16_const_u16_u16_ptr_u16_ptr___element_count_207_c1719(
    __dest: *mut u16,
    __src: *const u16,
    __n: __element_count,
) -> *mut u16 {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<u16>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Allocation_const_Allocation(
    __dest: *mut AllocationProfile_Allocation,
    __src: *const AllocationProfile_Allocation,
    __n: __element_count,
) -> *mut AllocationProfile_Allocation {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<AllocationProfile_Allocation>()),
    );
    __dest
}

#[inline]
pub unsafe fn __Cr___constexpr_memmove_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr___element_count_207_8170d(
    __dest: *mut *mut AllocationProfile_Node,
    __src: *mut *mut AllocationProfile_Node,
    __n: __element_count,
) -> *mut *mut AllocationProfile_Node {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut AllocationProfile_Node>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Sample_const_Sample(
    __dest: *mut AllocationProfile_Sample,
    __src: *const AllocationProfile_Sample,
    __n: __element_count,
) -> *mut AllocationProfile_Sample {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<AllocationProfile_Sample>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_6842(
    __dest: *mut CpuProfileDeoptFrame,
    __src: *const CpuProfileDeoptFrame,
    __n: __element_count,
) -> *mut CpuProfileDeoptFrame {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<CpuProfileDeoptFrame>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_a8f3(
    __dest: *mut CpuProfileDeoptFrame,
    __src: *mut CpuProfileDeoptFrame,
    __n: __element_count,
) -> *mut CpuProfileDeoptFrame {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<CpuProfileDeoptFrame>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_742b(
    __dest: *mut Isolate_UseCounterFeature,
    __src: *const Isolate_UseCounterFeature,
    __n: __element_count,
) -> *mut Isolate_UseCounterFeature {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<Isolate_UseCounterFeature>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_3ea4(
    __dest: *mut Isolate_UseCounterFeature,
    __src: *mut Isolate_UseCounterFeature,
    __n: __element_count,
) -> *mut Isolate_UseCounterFeature {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<Isolate_UseCounterFeature>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_AddressRegion_AddressRegion(
    __dest: *mut AddressRegion,
    __src: *mut AddressRegion,
    __n: __element_count,
) -> *mut AddressRegion {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<AddressRegion>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_103e(
    __dest: *mut DiscriminatedUnion_f0d8,
    __src: *const DiscriminatedUnion_f0d8,
    __n: __element_count,
) -> *mut DiscriminatedUnion_f0d8 {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<DiscriminatedUnion_f0d8>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Vector_const_u8_Vector_const_u8(
    __dest: *mut Vector_const_u8,
    __src: *mut Vector_const_u8,
    __n: __element_count,
) -> *mut Vector_const_u8 {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<Vector_const_u8>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_c46c(
    __dest: *mut AllocationCounter_AllocationObserverCounter,
    __src: *mut AllocationCounter_AllocationObserverCounter,
    __n: __element_count,
) -> *mut AllocationCounter_AllocationObserverCounter {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<AllocationCounter_AllocationObserverCounter>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Cluster_ptr_Cluster_ptr(
    __dest: *mut *mut Cluster,
    __src: *mut *mut Cluster,
    __n: __element_count,
) -> *mut *mut Cluster {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut Cluster>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_18c8(
    __dest: *mut CodeEntryAndPosition,
    __src: *const CodeEntryAndPosition,
    __n: __element_count,
) -> *mut CodeEntryAndPosition {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<CodeEntryAndPosition>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_5637(
    __dest: *mut ContinuationRecord,
    __src: *mut ContinuationRecord,
    __n: __element_count,
) -> *mut ContinuationRecord {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<ContinuationRecord>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_CoverageBlock_0dd5(
    __dest: *mut CoverageBlock,
    __src: *const CoverageBlock,
    __n: __element_count,
) -> *mut CoverageBlock {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<CoverageBlock>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_SampleInfo_ptr_SampleInfo_ptr(
    __dest: *mut *mut CpuProfile_SampleInfo,
    __src: *mut *mut CpuProfile_SampleInfo,
    __n: __element_count,
) -> *mut *mut CpuProfile_SampleInfo {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut CpuProfile_SampleInfo>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_5c95(
    __dest: *mut *mut DeoptimizationLiteral,
    __src: *mut *mut DeoptimizationLiteral,
    __n: __element_count,
) -> *mut *mut DeoptimizationLiteral {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut DeoptimizationLiteral>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_bc7f(
    __dest: *mut DirectHandleUnchecked_JSMessageObject,
    __src: *const DirectHandleUnchecked_JSMessageObject,
    __n: __element_count,
) -> *mut DirectHandleUnchecked_JSMessageObject {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<DirectHandleUnchecked_JSMessageObject>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_5c0c(
    __dest: *mut DirectHandleUnchecked_SourceTextModule,
    __src: *const DirectHandleUnchecked_SourceTextModule,
    __n: __element_count,
) -> *mut DirectHandleUnchecked_SourceTextModule {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<DirectHandleUnchecked_SourceTextModule>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Flag_Flag(__dest: *mut Flag, __src: *mut Flag, __n: __element_count) -> *mut Flag {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<Flag>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_5782(
    __dest: *mut *mut Handle_InState_SourceTextModule_5_6,
    __src: *mut *mut Handle_InState_SourceTextModule_5_6,
    __n: __element_count,
) -> *mut *mut Handle_InState_SourceTextModule_5_6 {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut Handle_InState_SourceTextModule_5_6>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_a952(
    __dest: *mut *mut Handle_TrustedObject,
    __src: *mut *mut Handle_TrustedObject,
    __n: __element_count,
) -> *mut *mut Handle_TrustedObject {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut Handle_TrustedObject>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_HeapEntry_ptr_HeapEntry_ptr(
    __dest: *mut *mut HeapEntry,
    __src: *mut *mut HeapEntry,
    __n: __element_count,
) -> *mut *mut HeapEntry {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut HeapEntry>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_b594(
    __dest: *mut *mut HeapGraphEdge,
    __src: *mut *mut HeapGraphEdge,
    __n: __element_count,
) -> *mut *mut HeapGraphEdge {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut HeapGraphEdge>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_6736(
    __dest: *mut *mut HeapObjectAllocationTracker,
    __src: *mut *mut HeapObjectAllocationTracker,
    __n: __element_count,
) -> *mut *mut HeapObjectAllocationTracker {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut HeapObjectAllocationTracker>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_EntryInfo_EntryInfo(
    __dest: *mut HeapObjectsMap_EntryInfo,
    __src: *mut HeapObjectsMap_EntryInfo,
    __n: __element_count,
) -> *mut HeapObjectsMap_EntryInfo {
    let count = __n;
    if count > 0 {
        rt::memmove(
            __dest as *mut rt::c_void,
            __src as *const rt::c_void,
            count.wrapping_sub(1).wrapping_mul(size_of::<HeapObjectsMap_EntryInfo>()).wrapping_add(21),
        );
    }
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_LargePage_ptr_LargePage_ptr(
    __dest: *mut *mut LargePage,
    __src: *mut *mut LargePage,
    __n: __element_count,
) -> *mut *mut LargePage {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut LargePage>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Job_ptr_Job_ptr(
    __dest: *mut *mut LazyCompileDispatcher_Job,
    __src: *mut *mut LazyCompileDispatcher_Job,
    __n: __element_count,
) -> *mut *mut LazyCompileDispatcher_Job {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut LazyCompileDispatcher_Job>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_8fcb(
    __dest: *mut LocalUnchecked_Message,
    __src: *const LocalUnchecked_Message,
    __n: __element_count,
) -> *mut LocalUnchecked_Message {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<LocalUnchecked_Message>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_2297(
    __dest: *mut LocalUnchecked_Module,
    __src: *const LocalUnchecked_Module,
    __n: __element_count,
) -> *mut LocalUnchecked_Module {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<LocalUnchecked_Module>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_f8b0(
    __dest: *mut *mut LogEventListener,
    __src: *mut *mut LogEventListener,
    __n: __element_count,
) -> *mut *mut LogEventListener {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut LogEventListener>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_6ad7(
    __dest: *mut MachineRepresentation,
    __src: *const MachineRepresentation,
    __n: __element_count,
) -> *mut MachineRepresentation {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<MachineRepresentation>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_75a7(
    __dest: *mut MachineRepresentation,
    __src: *mut MachineRepresentation,
    __n: __element_count,
) -> *mut MachineRepresentation {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<MachineRepresentation>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_MachineType_const_MachineType(
    __dest: *mut MachineType,
    __src: *const MachineType,
    __n: __element_count,
) -> *mut MachineType {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<MachineType>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_MutablePage_ptr_MutablePage_ptr(
    __dest: *mut *mut MutablePage,
    __src: *mut *mut MutablePage,
    __n: __element_count,
) -> *mut *mut MutablePage {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut MutablePage>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_MutablePage_ptr_a498(
    __dest: *mut *mut MutablePage,
    __src: *const *mut MutablePage,
    __n: __element_count,
) -> *mut *mut MutablePage {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut MutablePage>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_NormalPage_ptr_NormalPage_ptr(
    __dest: *mut *mut NormalPage,
    __src: *mut *mut NormalPage,
    __n: __element_count,
) -> *mut *mut NormalPage {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut NormalPage>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_9544(
    __dest: *mut PinnedObjectEntry,
    __src: *const PinnedObjectEntry,
    __n: __element_count,
) -> *mut PinnedObjectEntry {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<PinnedObjectEntry>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_ReadOnlyPage_ptr_0e45(
    __dest: *mut *mut ReadOnlyPage,
    __src: *const *mut ReadOnlyPage,
    __n: __element_count,
) -> *mut *mut ReadOnlyPage {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut ReadOnlyPage>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_c807(
    __dest: *mut *mut SafepointTableBuilder_CompressedEntry,
    __src: *mut *mut SafepointTableBuilder_CompressedEntry,
    __n: __element_count,
) -> *mut *mut SafepointTableBuilder_CompressedEntry {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut SafepointTableBuilder_CompressedEntry>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_3804(
    __dest: *mut SerializeEmbedderFieldsCallback,
    __src: *const SerializeEmbedderFieldsCallback,
    __n: __element_count,
) -> *mut SerializeEmbedderFieldsCallback {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<SerializeEmbedderFieldsCallback>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Tagged_Context_5f89(
    __dest: *mut Tagged_Context,
    __src: *const Tagged_Context,
    __n: __element_count,
) -> *mut Tagged_Context {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<Tagged_Context>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Tagged_Context_Tagged_Context(
    __dest: *mut Tagged_Context,
    __src: *mut Tagged_Context,
    __n: __element_count,
) -> *mut Tagged_Context {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<Tagged_Context>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_cca8(
    __dest: *mut Tagged_HeapObject,
    __src: *mut Tagged_HeapObject,
    __n: __element_count,
) -> *mut Tagged_HeapObject {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<Tagged_HeapObject>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_f856(
    __dest: *mut Tagged_NativeContext,
    __src: *mut Tagged_NativeContext,
    __n: __element_count,
) -> *mut Tagged_NativeContext {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<Tagged_NativeContext>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_0ea6(
    __dest: *mut *mut *mut TurbofanCompilationJob,
    __src: *mut *mut *mut TurbofanCompilationJob,
    __n: __element_count,
) -> *mut *mut *mut TurbofanCompilationJob {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut *mut TurbofanCompilationJob>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_6881(
    __dest: *mut *mut TurbofanCompilationJob,
    __src: *mut *mut TurbofanCompilationJob,
    __n: __element_count,
) -> *mut *mut TurbofanCompilationJob {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut TurbofanCompilationJob>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Zone_ptr_Zone_ptr(
    __dest: *mut *mut Zone,
    __src: *mut *mut Zone,
    __n: __element_count,
) -> *mut *mut Zone {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut Zone>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_7618(
    __dest: *mut *mut *mut BasicBlock,
    __src: *mut *mut *mut BasicBlock,
    __n: __element_count,
) -> *mut *mut *mut BasicBlock {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut *mut BasicBlock>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_0b7c(
    __dest: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    __src: *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry,
    __n: __element_count,
) -> *mut *mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut BytecodeAnalysis_BytecodeAnalysisImpl_LoopStackEntry>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_22f4(
    __dest: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
    __src: *mut *mut BytecodeGraphBuilder_ExceptionHandler,
    __n: __element_count,
) -> *mut *mut BytecodeGraphBuilder_ExceptionHandler {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut BytecodeGraphBuilder_ExceptionHandler>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_66b2(
    __dest: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    __src: *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates,
    __n: __element_count,
) -> *mut *mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut BytecodeGraphBuilder_OsrIteratorState_IteratorsStates>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_CaseInfo_const_CaseInfo(
    __dest: *mut CaseInfo,
    __src: *const CaseInfo,
    __n: __element_count,
) -> *mut CaseInfo {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<CaseInfo>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_CaseInfo_CaseInfo(
    __dest: *mut CaseInfo,
    __src: *mut CaseInfo,
    __n: __element_count,
) -> *mut CaseInfo {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<CaseInfo>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_edbb(
    __dest: *mut *mut ControlEquivalence_DFSStackEntry,
    __src: *mut *mut ControlEquivalence_DFSStackEntry,
    __n: __element_count,
) -> *mut *mut ControlEquivalence_DFSStackEntry {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut ControlEquivalence_DFSStackEntry>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_8d71(
    __dest: *mut *mut *mut DeoptimizationExit,
    __src: *mut *mut *mut DeoptimizationExit,
    __n: __element_count,
) -> *mut *mut *mut DeoptimizationExit {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut *mut DeoptimizationExit>()),
    );
    __dest
}

#[inline]
pub unsafe fn __Cr___constexpr_memmove_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr___element_c_d1ebc(
    __dest: *mut *mut EffectGraphReducer_NodeState,
    __src: *mut *mut EffectGraphReducer_NodeState,
    __n: __element_count,
) -> *mut *mut EffectGraphReducer_NodeState {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut EffectGraphReducer_NodeState>()),
    );
    __dest
}

#[inline]
pub unsafe fn __Cr___constexpr_memmove_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr___element_c_2ec75(
    __dest: *mut *mut GraphReducer_NodeState,
    __src: *mut *mut GraphReducer_NodeState,
    __n: __element_count,
) -> *mut *mut GraphReducer_NodeState {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut GraphReducer_NodeState>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Instruction_ptr_Instruction_ptr(
    __dest: *mut *mut Instruction,
    __src: *mut *mut Instruction,
    __n: __element_count,
) -> *mut *mut Instruction {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut Instruction>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_b536(
    __dest: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __src: *mut *mut InstructionScheduler_ScheduleGraphNode,
    __n: __element_count,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut InstructionScheduler_ScheduleGraphNode>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_MoveOperands_ptr_f84d(
    __dest: *mut *mut MoveOperands,
    __src: *mut *mut MoveOperands,
    __n: __element_count,
) -> *mut *mut MoveOperands {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut MoveOperands>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Node_ptr_ptr_Node_ptr_ptr(
    __dest: *mut *mut *mut Node,
    __src: *mut *mut *mut Node,
    __n: __element_count,
) -> *mut *mut *mut Node {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut *mut Node>()));
    __dest
}

#[inline]
pub unsafe fn __Cr___constexpr_memmove_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr___element_count_207_3f422(
    __dest: *mut *mut Node,
    __src: *mut *mut Node,
    __n: __element_count,
) -> *mut *mut Node {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut Node>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Node_ptr_const_Node_ptr(
    __dest: *mut *mut Node,
    __src: *const *mut Node,
    __n: __element_count,
) -> *mut *mut Node {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut Node>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_ObjectData_ptr_ObjectData_ptr(
    __dest: *mut *mut ObjectData,
    __src: *mut *mut ObjectData,
    __n: __element_count,
) -> *mut *mut ObjectData {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut ObjectData>()),
    );
    __dest
}

#[inline]
pub unsafe fn __Cr___constexpr_memmove_NodeState_ptr_NodeState_ptr_NodeState_ptr_ptr_NodeState_ptr_ptr___element_c_81ca7(
    __dest: *mut *mut RepresentationSelector_NodeState,
    __src: *mut *mut RepresentationSelector_NodeState,
    __n: __element_count,
) -> *mut *mut RepresentationSelector_NodeState {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut RepresentationSelector_NodeState>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_RpoNumber_ptr_RpoNumber_ptr(
    __dest: *mut *mut RpoNumber,
    __src: *mut *mut RpoNumber,
    __n: __element_count,
) -> *mut *mut RpoNumber {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut RpoNumber>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Type_const_Type(
    __dest: *mut Type,
    __src: *const Type,
    __n: __element_count,
) -> *mut Type {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<Type>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_UseInterval_UseInterval(
    __dest: *mut UseInterval,
    __src: *mut UseInterval,
    __n: __element_count,
) -> *mut UseInterval {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<UseInterval>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_UsePosition_ptr_UsePosition_ptr(
    __dest: *mut *mut UsePosition,
    __src: *mut *mut UsePosition,
    __n: __element_count,
) -> *mut *mut UsePosition {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut UsePosition>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Block_ptr_Block_ptr(
    __dest: *mut *mut Block,
    __src: *mut *mut Block,
    __n: __element_count,
) -> *mut *mut Block {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut Block>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_OpIndex_ptr_OpIndex_ptr(
    __dest: *mut *mut OpIndex,
    __src: *mut *mut OpIndex,
    __n: __element_count,
) -> *mut *mut OpIndex {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut OpIndex>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_OpIndex_OpIndex(
    __dest: *mut OpIndex,
    __src: *mut OpIndex,
    __n: __element_count,
) -> *mut OpIndex {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<OpIndex>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_SnapshotData_ptr_8c1b(
    __dest: *mut *mut SnapshotTable_bool_SnapshotData,
    __src: *mut *mut SnapshotTable_bool_SnapshotData,
    __n: __element_count,
) -> *mut *mut SnapshotTable_bool_SnapshotData {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut SnapshotTable_bool_SnapshotData>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_SnapshotData_ptr_3b04(
    __dest: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    __src: *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData,
    __n: __element_count,
) -> *mut *mut SnapshotTable_const_ValueNode_ptr_SnapshotData {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut SnapshotTable_const_ValueNode_ptr_SnapshotData>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_SnapshotData_ptr_442f(
    __dest: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    __src: *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData,
    __n: __element_count,
) -> *mut *mut SnapshotTable_MapMaskAndOr_SnapshotData {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut SnapshotTable_MapMaskAndOr_SnapshotData>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_SnapshotData_ptr_757b(
    __dest: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    __src: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496,
    __n: __element_count,
) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496 {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_81496>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_SnapshotData_ptr_8c09(
    __dest: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    __src: *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData,
    __n: __element_count,
) -> *mut *mut SnapshotTable_OpIndex_VariableData_SnapshotData {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut SnapshotTable_OpIndex_VariableData_SnapshotData>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_SnapshotData_ptr_4dea(
    __dest: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    __src: *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db,
    __n: __element_count,
) -> *mut *mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut turboshaft_SnapshotTable_OpIndex_KeyData_SnapshotData_295db>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_SnapshotData_ptr_3ee4(
    __dest: *mut *mut SnapshotTable_8e6a_SnapshotData,
    __src: *mut *mut SnapshotTable_8e6a_SnapshotData,
    __n: __element_count,
) -> *mut *mut SnapshotTable_8e6a_SnapshotData {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut SnapshotTable_8e6a_SnapshotData>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_SnapshotData_ptr_c683(
    __dest: *mut *mut SnapshotTable_Type_SnapshotData,
    __src: *mut *mut SnapshotTable_Type_SnapshotData,
    __n: __element_count,
) -> *mut *mut SnapshotTable_Type_SnapshotData {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut SnapshotTable_Type_SnapshotData>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_SnapshotData_ptr_b4ab(
    __dest: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    __src: *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData,
    __n: __element_count,
) -> *mut *mut SnapshotTable_ValueNode_ptr_SnapshotData {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut SnapshotTable_ValueNode_ptr_SnapshotData>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_SnapshotData_ptr_8157(
    __dest: *mut *mut FieldValuesTable_SnapshotData,
    __src: *mut *mut FieldValuesTable_SnapshotData,
    __n: __element_count,
) -> *mut *mut FieldValuesTable_SnapshotData {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut FieldValuesTable_SnapshotData>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_SnapshotData_ptr_6ef7(
    __dest: *mut *mut SnapshotTable_ValueType_SnapshotData,
    __src: *mut *mut SnapshotTable_ValueType_SnapshotData,
    __n: __element_count,
) -> *mut *mut SnapshotTable_ValueType_SnapshotData {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut SnapshotTable_ValueType_SnapshotData>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_ef19(
    __dest: *mut *mut SnapshotTableEntry_bool_NoKeyData,
    __src: *mut *mut SnapshotTableEntry_bool_NoKeyData,
    __n: __element_count,
) -> *mut *mut SnapshotTableEntry_bool_NoKeyData {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut SnapshotTableEntry_bool_NoKeyData>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_e169(
    __dest: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    __src: *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData,
    __n: __element_count,
) -> *mut *mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut SnapshotTableEntry_const_ValueNode_ptr_NoKeyData>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_f970(
    __dest: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    __src: *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData,
    __n: __element_count,
) -> *mut *mut SnapshotTableEntry_MapMaskAndOr_NoKeyData {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut SnapshotTableEntry_MapMaskAndOr_NoKeyData>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_2dd8(
    __dest: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    __src: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1,
    __n: __element_count,
) -> *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1 {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_7f5c1>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_e8f5(
    __dest: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
    __src: *mut *mut SnapshotTableEntry_OpIndex_VariableData,
    __n: __element_count,
) -> *mut *mut SnapshotTableEntry_OpIndex_VariableData {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut SnapshotTableEntry_OpIndex_VariableData>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_c74b(
    __dest: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    __src: *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b,
    __n: __element_count,
) -> *mut *mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut turboshaft_SnapshotTableEntry_OpIndex_KeyData_6728b>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_fc47(
    __dest: *mut *mut SnapshotTableEntry_9c35,
    __src: *mut *mut SnapshotTableEntry_9c35,
    __n: __element_count,
) -> *mut *mut SnapshotTableEntry_9c35 {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut SnapshotTableEntry_9c35>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_f24f(
    __dest: *mut *mut SnapshotTableEntry_Type_NoKeyData,
    __src: *mut *mut SnapshotTableEntry_Type_NoKeyData,
    __n: __element_count,
) -> *mut *mut SnapshotTableEntry_Type_NoKeyData {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut SnapshotTableEntry_Type_NoKeyData>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_cc6c(
    __dest: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    __src: *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData,
    __n: __element_count,
) -> *mut *mut SnapshotTableEntry_ValueNode_ptr_NoKeyData {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut SnapshotTableEntry_ValueNode_ptr_NoKeyData>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_33d4(
    __dest: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    __src: *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField,
    __n: __element_count,
) -> *mut *mut SnapshotTableEntry_ValueNode_ptr_ObjectField {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut SnapshotTableEntry_ValueNode_ptr_ObjectField>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_c5df(
    __dest: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
    __src: *mut *mut SnapshotTableEntry_ValueType_NoKeyData,
    __n: __element_count,
) -> *mut *mut SnapshotTableEntry_ValueType_NoKeyData {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut SnapshotTableEntry_ValueType_NoKeyData>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Case_Case(
    __dest: *mut SwitchOp_Case,
    __src: *mut SwitchOp_Case,
    __n: __element_count,
) -> *mut SwitchOp_Case {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<SwitchOp_Case>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_ShuffleWindow_ShuffleWindow(
    __dest: *mut WasmShuffleAnalyzer_ShuffleWindow,
    __src: *mut WasmShuffleAnalyzer_ShuffleWindow,
    __n: __element_count,
) -> *mut WasmShuffleAnalyzer_ShuffleWindow {
    let count = __n;
    if count > 0 {
        rt::memmove(
            __dest as *mut rt::c_void,
            __src as *const rt::c_void,
            count.wrapping_sub(1).wrapping_mul(size_of::<WasmShuffleAnalyzer_ShuffleWindow>()).wrapping_add(10),
        );
    }
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_c041(
    __dest: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    __src: *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo,
    __n: __element_count,
) -> *mut *mut *mut BytecodeRegisterOptimizer_RegisterInfo {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut *mut BytecodeRegisterOptimizer_RegisterInfo>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_BasicBlock_ptr_BasicBlock_ptr(
    __dest: *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    __src: *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    __n: __element_count,
) -> *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut crate::src::maglev::maglev_basic_block::BasicBlock>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_BasicBlock_ptr_d09f(
    __dest: *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    __src: *const *mut crate::src::maglev::maglev_basic_block::BasicBlock,
    __n: __element_count,
) -> *mut *mut crate::src::maglev::maglev_basic_block::BasicBlock {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut crate::src::maglev::maglev_basic_block::BasicBlock>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_db3c(
    __dest: *mut *mut *mut LoopEffects,
    __src: *mut *mut *mut LoopEffects,
    __n: __element_count,
) -> *mut *mut *mut LoopEffects {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut *mut LoopEffects>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_f2ce(
    __dest: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
    __src: *mut *mut MaglevGraphBuilder_HandlerTableEntry,
    __n: __element_count,
) -> *mut *mut MaglevGraphBuilder_HandlerTableEntry {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut MaglevGraphBuilder_HandlerTableEntry>()),
    );
    __dest
}

#[inline]
pub unsafe fn __Cr___constexpr_memmove_Node_ptr_Node_ptr_Node_ptr_ptr_Node_ptr_ptr___element_count_207_fbeea(
    __dest: *mut *mut crate::src::maglev::maglev_ir::Node,
    __src: *mut *mut crate::src::maglev::maglev_ir::Node,
    __n: __element_count,
) -> *mut *mut crate::src::maglev::maglev_ir::Node {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut crate::src::maglev::maglev_ir::Node>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_SpillSlotInfo_SpillSlotInfo(
    __dest: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
    __src: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
    __n: __element_count,
) -> *mut StraightForwardRegisterAllocator_SpillSlotInfo {
    let count = __n;
    if count > 0 {
        rt::memmove(
            __dest as *mut rt::c_void,
            __src as *const rt::c_void,
            count
                .wrapping_sub(1)
                .wrapping_mul(size_of::<StraightForwardRegisterAllocator_SpillSlotInfo>())
                .wrapping_add(9),
        );
    }
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Variable_ptr_const_Variable_ptr(
    __dest: *mut *mut SubgraphBase_3fd1_Variable,
    __src: *const *mut SubgraphBase_3fd1_Variable,
    __n: __element_count,
) -> *mut *mut SubgraphBase_3fd1_Variable {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut SubgraphBase_3fd1_Variable>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_ValueNode_ptr_ValueNode_ptr(
    __dest: *mut *mut ValueNode,
    __src: *mut *mut ValueNode,
    __n: __element_count,
) -> *mut *mut ValueNode {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut ValueNode>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Interval_const_Interval(
    __dest: *mut Interval,
    __src: *const Interval,
    __n: __element_count,
) -> *mut Interval {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<Interval>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Interval_Interval(
    __dest: *mut Interval,
    __src: *mut Interval,
    __n: __element_count,
) -> *mut Interval {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<Interval>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Tree_ptr_Tree_ptr(
    __dest: *mut *mut Tree,
    __src: *mut *mut Tree,
    __n: __element_count,
) -> *mut *mut Tree {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut Tree>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_CallTarget_CallTarget(
    __dest: *mut CallTarget,
    __src: *mut CallTarget,
    __n: __element_count,
) -> *mut CallTarget {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<CallTarget>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Value_Value(
    __dest: *mut DebugSideTable_Entry_Value,
    __src: *mut DebugSideTable_Entry_Value,
    __n: __element_count,
) -> *mut DebugSideTable_Entry_Value {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<DebugSideTable_Entry_Value>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_LiftoffVarState_LiftoffVarState(
    __dest: *mut LiftoffVarState,
    __src: *mut LiftoffVarState,
    __n: __element_count,
) -> *mut LiftoffVarState {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<LiftoffVarState>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_ModuleTypeIndex_db05(
    __dest: *mut ModuleTypeIndex,
    __src: *const ModuleTypeIndex,
    __n: __element_count,
) -> *mut ModuleTypeIndex {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<ModuleTypeIndex>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_ValueKind_const_ValueKind(
    __dest: *mut ValueKind,
    __src: *const ValueKind,
    __n: __element_count,
) -> *mut ValueKind {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<ValueKind>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_ValueType_const_ValueType(
    __dest: *mut ValueType,
    __src: *const ValueType,
    __n: __element_count,
) -> *mut ValueType {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<ValueType>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_ValueType_ValueType(
    __dest: *mut ValueType,
    __src: *mut ValueType,
    __n: __element_count,
) -> *mut ValueType {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<ValueType>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_WasmCode_ptr_WasmCode_ptr(
    __dest: *mut *mut WasmCode,
    __src: *mut *mut WasmCode,
    __n: __element_count,
) -> *mut *mut WasmCode {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut WasmCode>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_a620(
    __dest: *mut WasmCompilationUnit,
    __src: *mut WasmCompilationUnit,
    __n: __element_count,
) -> *mut WasmCompilationUnit {
    let count = __n;
    if count > 0 {
        rt::memmove(
            __dest as *mut rt::c_void,
            __src as *const rt::c_void,
            count.wrapping_sub(1).wrapping_mul(size_of::<WasmCompilationUnit>()).wrapping_add(7),
        );
    }
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_WasmExport_const_WasmExport(
    __dest: *mut WasmExport,
    __src: *const WasmExport,
    __n: __element_count,
) -> *mut WasmExport {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<WasmExport>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_WasmExport_WasmExport(
    __dest: *mut WasmExport,
    __src: *mut WasmExport,
    __n: __element_count,
) -> *mut WasmExport {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<WasmExport>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Sampler_ptr_Sampler_ptr(
    __dest: *mut *mut Sampler,
    __src: *mut *mut Sampler,
    __n: __element_count,
) -> *mut *mut Sampler {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut Sampler>()));
    __dest
}

#[inline]
pub unsafe fn __Cr___constexpr_memmove_State_ptr_State_ptr_State_ptr_ptr_State_ptr_ptr___element_count_207_d7d35(
    __dest: *mut *mut State,
    __src: *mut *mut State,
    __n: __element_count,
) -> *mut *mut State {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut State>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_CachedScript_ptr_f888(
    __dest: *mut *mut V8DebuggerAgentImpl_CachedScript,
    __src: *mut *mut V8DebuggerAgentImpl_CachedScript,
    __n: __element_count,
) -> *mut *mut V8DebuggerAgentImpl_CachedScript {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut V8DebuggerAgentImpl_CachedScript>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_a0d9(
    __dest: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    __src: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
    __n: __element_count,
) -> *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut V8HeapProfilerAgentImpl_HeapSnapshotTask>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_fn_fn(
    __dest: *mut Option<unsafe fn(*mut Isolate)>,
    __src: *mut Option<unsafe fn(*mut Isolate)>,
    __n: __element_count,
) -> *mut Option<unsafe fn(*mut Isolate)> {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<Option<unsafe fn(*mut Isolate)>>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_fn_const_fn(
    __dest: *mut Option<unsafe fn(*mut Isolate)>,
    __src: *const Option<unsafe fn(*mut Isolate)>,
    __n: __element_count,
) -> *mut Option<unsafe fn(*mut Isolate)> {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<Option<unsafe fn(*mut Isolate)>>()),
    );
    __dest
}
