// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/pipeline.cc, src/compiler/pipeline.h

use crate::builtin_definitions::builtin;
use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::imports::cout;
use crate::include::v8_internal::{IntToSmi, Is64, KB};
use crate::include::v8_platform::TracingController_vtable;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__functional::function::{
    __Cr_function_703b7, __Cr_function_8eaa9, __Cr_function_fn_101aa, __Cr_function_fn_a4d7b, __policy_storage,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::{__Cr_op_eq_T_mutrtcvoid_1005_5d793, shared_ptr};
use crate::lib::__memory::unique_ptr::{
    unique_ptr_AssemblerBuffer, unique_ptr_CodeAssemblerCompilationJob, unique_ptr_JumpOptimizationInfo,
    unique_ptr_TurbofanCompilationJob, unique_ptr_TurbofanPipelineStatistics, unique_ptr_TurboshaftCompilationJob,
    unique_ptr_i8_array,
};
use crate::lib::__optional::optional::{
    __Cr___optional_destruct_base_85709, __Cr_optional_15d95, __Cr_optional_695cf,
    __optional_move_base_NodeOriginTable_0, __optional_move_base_PipelineData_0, __optional_move_base_PipelineState_0,
    __optional_move_base_TFDataAndPipeline_0, __optional_move_base_Zone_0,
};
use crate::lib::__ostream::basic_ostream::{
    endl_i8_char_traits_i8, op_shl_StdoutStream_const_void_ptr_0, op_shl_StdoutStream_i32_0,
    op_shl_StdoutStream_i8_ptr_0, op_shl_StdoutStream_isize_0, op_shl_StdoutStream_usize_0, op_shl_i8_array_ref,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::in_place::in_place;
use crate::lib::__vector::vector::{vector_BigO, vector_InlinedFunctionHolder};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::fstream::ofstream;
use crate::lib::ios::{dec, hex, ios_base};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::stack::stack_Node_ptr_ZoneDeque_Node_ptr;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_map::unordered_map_u32_u32;
use crate::src::base::atomicops::{Acquire_Load_isize, Relaxed_Load_i8, Release_Store_isize};
use crate::src::base::contextual::ContextualVariable_Scope;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::Flags;
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::{CmpEQImpl_i32_usize, V8_Fatal, base_CmpEQImpl_T_T_424_870b5};
use crate::src::base::macros::Use;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::strings::SNPrintF;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{base_VectorOf_T_256_de741, base_Vector_d161b};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::builtins::profile_data_reader::ProfileDataFromFile;
use crate::src::codegen::assembler::{AssemblerBase, AssemblerOptions, JumpOptimizationInfo};
use crate::src::codegen::bailout_reason::bailout_reason;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::compiler::{
    CompilationHandleScope, CompilationJob, CompilationJob_Status, OptimizedCompilationJob, TurbofanCompilationJob,
    compilation_job_state,
};
use crate::src::codegen::cpu_features::{AVX, AVX2, CpuFeatures};
use crate::src::codegen::interface_descriptors::{
    CallDescriptors_Key, CallInterfaceDescriptor, InterpreterDispatchDescriptor, StaticCallInterfaceDescriptor,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::optimized_compilation_info::{
    OptimizedCompilationInfo, OptimizedCompilationInfo_InlinedFunctionHolder,
};
use crate::src::codegen::safepoint_table_base::SafepointTableBuilderBase;
use crate::src::codegen::signature::Signature;
use crate::src::codegen::source_position::{SourcePosition, WasmInliningPosition};
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{is_sloppy, kMaxInt, kNoSourcePosition, stub_call_mode};
use crate::src::common::high_allocation_throughput_scope::HighAllocationThroughputScope;
use crate::src::compiler::add_type_assertions_reducer::AddTypeAssertions;
use crate::src::compiler::backend::code_generator::CodeGenerator;
use crate::src::compiler::backend::instruction::{InstructionBlock, InstructionSequence, op_shl_RpoNumber_ref};
use crate::src::compiler::backend::instruction_selector::InstructionSelector;
use crate::src::compiler::branch_elimination::BranchElimination;
use crate::src::compiler::bytecode_graph_builder::{BuildGraphFromBytecode, bytecode_graph_builder_flag};
use crate::src::compiler::checkpoint_elimination::CheckpointElimination;
use crate::src::compiler::code_assembler::CodeAssemblerState;
use crate::src::compiler::code_assembler_compilation_job::{
    CodeAssemblerCompilationJob, CodeAssemblerCompilationJob_VTABLE,
};
use crate::src::compiler::common_operator::{StartNode, branch_semantics};
use crate::src::compiler::common_operator_reducer::CommonOperatorReducer;
use crate::src::compiler::compiler_source_position_table::{SourcePositionTable, SourcePositionTable_Scope};
use crate::src::compiler::constant_folding_reducer::ConstantFoldingReducer;
use crate::src::compiler::csa_load_elimination::CsaLoadElimination;
use crate::src::compiler::dead_code_elimination::DeadCodeElimination;
use crate::src::compiler::escape_analysis::{EffectGraphReducer, EscapeAnalysis};
use crate::src::compiler::escape_analysis_reducer::EscapeAnalysisReducer;
use crate::src::compiler::frame::Frame;
use crate::src::compiler::graph_reducer::{AdvancedReducer_Editor, GraphReducer, Reducer, Reducer_vtable, Reduction};
use crate::src::compiler::graph_trimmer::GraphTrimmer;
use crate::src::compiler::heap_refs::SharedFunctionInfoRef;
use crate::src::compiler::js_call_reducer::JSCallReducer;
use crate::src::compiler::js_context_specialization::JSContextSpecialization;
use crate::src::compiler::js_create_lowering::JSCreateLowering;
use crate::src::compiler::js_generic_lowering::JSGenericLowering;
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{
    CurrentHeapBrokerScope, JSHeapBroker, MakeRef_BytecodeArray, MakeRef_FeedbackCell_Tagged_FeedbackCell,
    MakeRef_SharedFunctionInfo, UnparkedScopeIfNeeded,
};
use crate::src::compiler::js_inlining_heuristic::JSInliningHeuristic;
use crate::src::compiler::js_intrinsic_lowering::JSIntrinsicLowering;
use crate::src::compiler::js_native_context_specialization::JSNativeContextSpecialization;
use crate::src::compiler::js_operator::CallFrequency;
use crate::src::compiler::js_typed_lowering::JSTypedLowering;
use crate::src::compiler::linkage::{CallDescriptor, GetI32WasmCallDescriptor, Linkage};
use crate::src::compiler::load_elimination::LoadElimination;
use crate::src::compiler::loop_analysis::LoopFinder;
use crate::src::compiler::loop_peeling::LoopPeeler;
use crate::src::compiler::loop_variable_optimizer::LoopVariableOptimizer;
use crate::src::compiler::machine_graph::MachineGraph;
use crate::src::compiler::machine_operator::MachineOperatorBuilder;
use crate::src::compiler::machine_operator_reducer::{
    MachineOperatorReducer, MachineOperatorReducer_SignallingNanPropagation,
};
use crate::src::compiler::node::{Node, Node_Inputs_const_iterator};
use crate::src::compiler::node_observer::{ObserveNodeInfo, ObserveNodeManager};
use crate::src::compiler::node_origin_table::{NodeOriginTable, NodeOriginTable_PhaseScope, NodeOriginTable_Scope};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::osr::OsrHelper;
use crate::src::compiler::phase::BlockStartsAsJSON;
use crate::src::compiler::pipeline_data::TFPipelineData;
use crate::src::compiler::pipeline_statistics::{PhaseScope, TurbofanPipelineStatistics};
use crate::src::compiler::raw_machine_assembler::RawMachineAssembler;
use crate::src::compiler::redundancy_elimination::RedundancyElimination;
use crate::src::compiler::schedule::{Schedule, op_shl_Schedule_ref};
use crate::src::compiler::scheduler::Scheduler;
use crate::src::compiler::simplified_lowering::SimplifiedLowering;
use crate::src::compiler::simplified_operator_reducer::SimplifiedOperatorReducer;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_graph_visualizer::{
    AsC1VCompilation, AsJSON_TFGraph_ref, AsRPO, AsScheduledGraph, JsonPrintAllSourceWithPositionsWasm,
    JsonPrintFunctionSource, SourceIdAssigner, TurboCfgFile, TurboJsonFile, op_shl_AsC1VCompilation_ref,
    op_shl_AsRPO_ref, op_shl_AsScheduledGraph_ref, op_shl_GraphAsJSON_ref,
};
use crate::src::compiler::turbofan_typer::Typer;
use crate::src::compiler::turboshaft::fast_hash::fast_hash_combine_usize;
use crate::src::compiler::turboshaft::graph::{Graph, Graph_OperationIterator, graph_origin};
use crate::src::compiler::turboshaft::operations::{
    AbortCSADcheckOp, AllocateOp, AnyConvertExternOp, ArgumentsLengthOp, ArrayAtomicRMWOp, ArrayGetOp, ArrayLengthOp,
    ArraySetOp, AssertNotNullOp, AssumeMapOp, AtomicRMWOp, AtomicWord32PairOp, BigIntBinopOp, BigIntComparisonOp,
    BigIntUnaryOp, BitcastWord32PairToFloat64Op, BranchOp, CallOp, CatchBlockBeginOp, ChangeOp, ChangeOrDeoptOp,
    CheckEqualsInternalizedStringOp, CheckExceptionOp, CheckHomomorphicOp, CheckMaglevTypeOp, CheckMapsOp,
    CheckTurboshaftTypeOfOp, CheckedClosureOp, CommentOp, CompareMapsOp, ComparisonOp, ConstantOp,
    ConvertJSPrimitiveToObjectOp, ConvertJSPrimitiveToUntaggedOp, ConvertJSPrimitiveToUntaggedOrDeoptOp, ConvertOp,
    ConvertUntaggedToJSPrimitiveOp, ConvertWordToSmiOrDeoptOp, DeadOp, DebugBreakOp, DebugPrintOp, DeoptimizeIfOp,
    DeoptimizeOp, DidntThrowOp, DoubleArrayMinMaxOp, EnsureWritableFastElementsOp, ExternConvertAnyOp, FastApiCallOp,
    FindOrderedHashEntryOp, Float64SameValueOp, FloatBinopOp, FloatIsOp, FloatUnaryOp, FrameConstantOp, FrameStateOp,
    GenericBinopOp, GenericUnopOp, GetContinuationPreservedEmbedderDataOp, GlobalGetOp, GlobalSetOp, GotoOp, IsNullOp,
    IsRootConstantOp, JSStackCheckOp, LoadDataViewElementOp, LoadDictionaryFieldOp, LoadExternalPointerOp,
    LoadFieldByIndexOp, LoadMessageOp, LoadOp, LoadRootRegisterOp, LoadStackArgumentOp, LoadStackPointerOp,
    LoadTrustedPointerOp, LoadTypedElementOp, MajorGCForCompilerTestingOp, MakeTupleOp, MaybeGrowFastElementsOp,
    MemoryBarrierOp, MemoryCopyOp, MemoryFillOp, NewArgumentsElementsOp, NewArrayOp, NewConsStringOp, NullOp,
    ObjectIsNumericValueOp, ObjectIsOp, OperationT, OsrValueOp, OverflowCheckedBinopOp, OverflowCheckedUnaryOp,
    ParameterOp, PauseOp, PendingLoopPhiOp, PhiOp, PrepareForLoopOp, ProcessWasmArgumentOp, ProjectionOp, RetainOp,
    ReturnOp, RootConstantOp, RttCanonOp, RuntimeAbortOp, SameValueOp, SelectOp,
    SetContinuationPreservedEmbedderDataOp, SetStackPointerOp, ShiftOp, Simd128BinopOp, Simd128ConstantOp,
    Simd128ExtractLaneOp, Simd128LaneMemoryOp, Simd128LoadPairDeinterleaveOp, Simd128LoadTransformOp,
    Simd128MoveLaneOp, Simd128ReduceOp, Simd128ReplaceLaneOp, Simd128ShiftOp, Simd128ShuffleOp, Simd128SplatOp,
    Simd128TernaryOp, Simd128TestOp, Simd128UnaryOp, Simd256BinopOp, Simd256ConstantOp, Simd256Extract128LaneOp,
    Simd256LoadTransformOp, Simd256ShiftOp, Simd256ShufdOp, Simd256ShufpsOp, Simd256SplatOp, Simd256TernaryOp,
    Simd256UnaryOp, Simd256UnpackOp, SimdPack128To256Op, StackPointerGreaterThanOp, StackSlotOp, StaticAssertOp,
    StoreDataViewElementOp, StoreMessageOp, StoreOp, StoreTypedElementOp, StringAsWtf16Op, StringAtOp,
    StringComparisonOp, StringConcatOp, StringFromCodePointAtOp, StringIndexOfOp, StringLengthOp,
    StringLocaleCompareIntlOp, StringOrOddballStrictEqualOp, StringPrepareForGetCodeUnitOp, StringSliceOp,
    StringSubstringOp, StringToCaseIntlOp, StructAtomicRMWOp, StructGetOp, StructSetOp, SwitchOp, TaggedBitcastOp,
    TailCallOp, ToNumberOrNumericOp, TransitionAndStoreArrayElementOp, TransitionElementsKindOp,
    TransitionElementsKindOrCheckMapOp, TrapIfOp, TruncateJSPrimitiveToUntaggedOp,
    TruncateJSPrimitiveToWord32OrDeoptOp, TryChangeOp, TypedArrayLengthOp, UnreachableOp, VisitOperation_Lambda,
    WasmAllocateArrayOp, WasmAllocateStructOp, WasmFXArgBufferOp, WasmIncCoverageCounterOp, WasmRefFuncOp,
    WasmStackCheckOp, WasmTrapOp, WasmTypeAnnotationOp, WasmTypeCastOp, WasmTypeCheckOp, WeakCollectionGetOp,
    Word32PairBinopOp, Word64Add3Op, Word64AddSub128BinopOp, Word64MulWideOp, WordBinopDeoptOnOverflowOp, WordBinopOp,
    WordUnaryOp, hashing_strategy,
};
use crate::src::compiler::turboshaft::phase::{
    PipelineData, PrintTurboshaftGraph, PrintTurboshaftGraphForTurbolizer, TurboshaftPipelineKind,
    turboshaft_pipeline_kind,
};
use crate::src::compiler::turboshaft::pipelines::{
    BuiltinPipeline, Pipeline_ClearComponentsOnFailureScope, kNoLinkage, kTempZoneName,
};
use crate::src::compiler::turboshaft::tracing::Tracing;
use crate::src::compiler::turboshaft::wasm_turboshaft_compiler::TurboshaftCompilationJob;
use crate::src::compiler::turboshaft::wasm_wrappers::BuildWasmWrapper;
use crate::src::compiler::turboshaft::zone_with_name::ZoneWithName;
use crate::src::compiler::type_narrowing_reducer::TypeNarrowingReducer;
use crate::src::compiler::typed_optimization::TypedOptimization;
use crate::src::compiler::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::verifier::{ScheduleVerifier, Verifier, Verifier_CodeType};
use crate::src::compiler::wasm_compiler::{CWasmEntrySignature, WasmAssemblerOptions, WasmCompilationData};
use crate::src::compiler::wasm_compiler_definitions::{
    GetDebugName, GetWasmCallDescriptor_CanonicalValueType, GetWasmCallDescriptor_ValueType, WasmCallKind,
    kWasmCapiFunction, kWasmContinuation, kWasmFunction, kWasmImportWrapper,
};
use crate::src::compiler::wasm_escape_analysis::WasmEscapeAnalysis;
use crate::src::compiler::wasm_gc_lowering::WasmGCLowering;
use crate::src::compiler::wasm_gc_operator_reducer::WasmGCOperatorReducer;
use crate::src::compiler::wasm_load_elimination::WasmLoadElimination;
use crate::src::compiler::wasm_typer::WasmTyper;
use crate::src::compiler::zone_stats::{ZoneStats, ZoneStats_Scope};
use crate::src::copies::base::hashing::{hash_combine_usize_u32, hash_combine_usize_u32_Value_i32};
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_0a6f, make_unique_16fa, make_unique_1c52, make_unique_77d7, make_unique_9fc2,
    make_unique_PipelineCompilationJob_0, make_unique_ba0c, make_unique_f293,
};
use crate::src::diagnostics::basic_block_profiler::BuiltinsCallGraph;
use crate::src::diagnostics::code_tracer::{CodeTracer, CodeTracer_StreamScope};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::heap::heap::Heap;
use crate::src::init::v8::{V8, V8_kNoOOMDetails};
use crate::src::interpreter::interpreter::BytecodeHandlerData;
use crate::src::logging::code_events::{Logger, log_event_listener_code_tag};
use crate::src::logging::counters::{Counters, DelayedCounterUpdates, Histogram};
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::objects::abstract_code::AbstractCode;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::{CodeKind, code_kind};
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::fixed_primitive_array::PrimitiveArrayBase_TrustedByteArray_4388;
use crate::src::objects::function_kind::IsClassConstructor;
use crate::src::objects::heap_object::{HeapObject, IsString};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::IsUndefined_Tagged_HeapObject;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{String_, SubStringRange, SubStringRange_iterator};
use crate::src::objects::tagged::{Tagged_Object, Tagged_Smi};
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::tracing::trace_event::{
    TraceEventHelper, kEnabledForEventCallback_CategoryGroupEnabledFlags,
    kEnabledForRecording_CategoryGroupEnabledFlags,
};
use crate::src::utils::allocation::Malloced;
use crate::src::utils::ostreams::{
    AsEscapedUC16ForJSON, AsReversiblyEscapedUC16, StdoutStream, op_shl_AsEscapedUC16ForJSON_ref,
    op_shl_AsReversiblyEscapedUC16_ref,
};
use crate::src::utils::utils::{BytecodeOffset, PrintF};
use crate::src::wasm::basic_block_calculator::BasicBlockCalculator;
use crate::src::wasm::compilation_environment::{CompilationEnv, WireBytesStorage_vtable};
use crate::src::wasm::function_compiler::WasmCompilationResult;
use crate::src::wasm::module_instantiate::WrapperCompilationInfo;
use crate::src::wasm::turboshaft_graph_interface::BuildTSGraph;
use crate::src::wasm::value_type::{CanonicalSig, CanonicalValueType};
use crate::src::wasm::wasm_code_coverage::{WasmFunctionCoverageData, WasmModuleCoverageData};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_disassembler::DisassembleFunction_Vector_const_u8;
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_features::{WasmDetectedFeature, WasmDetectedFeatures};
use crate::src::wasm::wasm_module::{ModuleWireBytes, TypeFeedbackStorage, WasmModule};
use crate::src::wasm::wasm_tier::execution_tier;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneStack, ZoneVector, ZoneVector_pair_i32_i32};

pub static kPipelineCompilationJobZoneName: rt::Const<[i8; 30]> =
    rt::Const::new(rt::chars(b"pipeline-compilation-job-zone"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineImpl {
    pub data_: *mut TFPipelineData,
}

impl PipelineImpl {
    #[inline]
    pub unsafe fn new(data: *mut TFPipelineData) -> Self { Self { data_: data } }

    #[inline]
    pub unsafe fn data(self) -> *mut TFPipelineData { self.data_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionWrapper {
    pub base: Reducer,
    pub reducer_: *mut Reducer,
    pub table_: *mut SourcePositionTable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionWrapper_vtable {
    pub destroy: unsafe fn(*mut SourcePositionWrapper),
    pub delete: unsafe fn(*mut SourcePositionWrapper),
    pub reducer_name: unsafe fn(*const SourcePositionWrapper) -> *const i8,
    pub Finalize: unsafe fn(*mut SourcePositionWrapper),
    pub Reduce: unsafe fn(*mut SourcePositionWrapper, *mut Node) -> Reduction,
}

pub static SourcePositionWrapper_VTABLE: rt::Const<(rt::VTable<SourcePositionWrapper_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SourcePositionWrapper_vtable {
            destroy: SourcePositionWrapper::dtor,
            delete: |p0| unsafe {
                SourcePositionWrapper::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: SourcePositionWrapper::reducer_name,
            Finalize: SourcePositionWrapper::Finalize,
            Reduce: SourcePositionWrapper::Reduce,
        },
    },));

impl SourcePositionWrapper {
    #[inline]
    pub unsafe fn new(reducer: *mut Reducer, table: *mut SourcePositionTable) -> Self {
        let mut this = Self { base: Reducer::new(), reducer_: reducer, table_: table };
        this.base.vptr = &raw const SourcePositionWrapper_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Reducer::dtor(this as *mut Reducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 {
        ((**((*this).reducer_ as *const *const Reducer_vtable)).reducer_name)((*this).reducer_)
    }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        let pos = SourcePositionTable::GetSourcePosition_Node_ptr((*this).table_, node);
        let _position = rt::scoped(SourcePositionTable_Scope::new((*this).table_, pos));
        Reducer::Reduce((*this).reducer_, node, std::ptr::null_mut::<ObserveNodeManager>())
    }

    #[inline]
    pub unsafe fn Finalize(this: *mut Self) {
        ((**((*this).reducer_ as *const *const Reducer_vtable)).Finalize)((*this).reducer_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeOriginsWrapper {
    pub base: Reducer,
    pub reducer_: *mut Reducer,
    pub table_: *mut NodeOriginTable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeOriginsWrapper_vtable {
    pub destroy: unsafe fn(*mut NodeOriginsWrapper),
    pub delete: unsafe fn(*mut NodeOriginsWrapper),
    pub reducer_name: unsafe fn(*const NodeOriginsWrapper) -> *const i8,
    pub Finalize: unsafe fn(*mut NodeOriginsWrapper),
    pub Reduce: unsafe fn(*mut NodeOriginsWrapper, *mut Node) -> Reduction,
}

pub static NodeOriginsWrapper_VTABLE: rt::Const<(rt::VTable<NodeOriginsWrapper_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NodeOriginsWrapper_vtable {
            destroy: NodeOriginsWrapper::dtor,
            delete: |p0| unsafe {
                NodeOriginsWrapper::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            reducer_name: NodeOriginsWrapper::reducer_name,
            Finalize: NodeOriginsWrapper::Finalize,
            Reduce: NodeOriginsWrapper::Reduce,
        },
    },));

impl NodeOriginsWrapper {
    #[inline]
    pub unsafe fn new(reducer: *mut Reducer, table: *mut NodeOriginTable) -> Self {
        let mut this = Self { base: Reducer::new(), reducer_: reducer, table_: table };
        this.base.vptr = &raw const NodeOriginsWrapper_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Reducer::dtor(this as *mut Reducer); }

    #[inline]
    pub unsafe fn reducer_name(this: *const Self) -> *const i8 {
        ((**((*this).reducer_ as *const *const Reducer_vtable)).reducer_name)((*this).reducer_)
    }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, node: *mut Node) -> Reduction {
        let _position = rt::scoped(NodeOriginTable_Scope::new((*this).table_, Self::reducer_name(this), node));
        Reducer::Reduce((*this).reducer_, node, std::ptr::null_mut::<ObserveNodeManager>())
    }

    #[inline]
    pub unsafe fn Finalize(this: *mut Self) {
        ((**((*this).reducer_ as *const *const Reducer_vtable)).Finalize)((*this).reducer_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineRunScope {
    pub phase_scope_: PhaseScope,
    pub zone_scope_: ZoneStats_Scope,
    pub origin_scope_: NodeOriginTable_PhaseScope,
}

impl rt::Destroy for PipelineRunScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PipelineRunScope) { PipelineRunScope::dtor(this) }
}

impl PipelineRunScope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        NodeOriginTable_PhaseScope::dtor(&raw mut (*this).origin_scope_);
        ZoneStats_Scope::dtor(&raw mut (*this).zone_scope_);
        PhaseScope::dtor(&raw mut (*this).phase_scope_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut TFPipelineData, phase_name: *const i8) {
        (*this).phase_scope_ = PhaseScope::new(TFPipelineData::pipeline_statistics(data), phase_name);
        (*this).zone_scope_ = ZoneStats_Scope::new(TFPipelineData::zone_stats(data), phase_name, false);
        NodeOriginTable_PhaseScope::ctor(
            &raw mut (*this).origin_scope_,
            TFPipelineData::node_origins(data),
            phase_name,
        );
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { ZoneStats_Scope::zone(&raw mut (*this).zone_scope_) }
}

/// LocalIsolateScope encapsulates the phase where persistent handles are
/// attached to the LocalHeap inside {local_isolate}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocalIsolateScope {
    pub broker_: *mut JSHeapBroker,
    pub info_: *mut OptimizedCompilationInfo,
}

impl rt::Destroy for LocalIsolateScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalIsolateScope) { LocalIsolateScope::dtor(this) }
}

impl LocalIsolateScope {
    #[inline]
    pub unsafe fn new(
        broker: *mut JSHeapBroker,
        info: *mut OptimizedCompilationInfo,
        local_isolate: *mut LocalIsolate,
    ) -> Self {
        let this = Self { broker_: broker, info_: info };
        JSHeapBroker::AttachLocalIsolate(this.broker_, this.info_, local_isolate);
        TickCounter::AttachLocalHeap(
            OptimizedCompilationInfo::tick_counter(this.info_),
            LocalIsolate::heap(local_isolate),
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TickCounter::DetachLocalHeap(OptimizedCompilationInfo::tick_counter((*this).info_));
        JSHeapBroker::DetachLocalIsolate((*this).broker_, (*this).info_);
    }
}

pub unsafe fn PrintFunctionSource(
    info: *mut OptimizedCompilationInfo,
    isolate: *mut Isolate,
    source_id: i32,
    shared: DirectHandle<SharedFunctionInfo>,
) {
    if !IsUndefined_Tagged_HeapObject(SharedFunctionInfo::script(
        shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
    )) {
        let script = DirectHandle::<Script>::internal_new_T_Isolate_ptr_439a9(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                SharedFunctionInfo::script(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                SourceLocation::CurrentIfDebug(),
            ),
            isolate,
        );
        if !IsUndefined_Tagged_HeapObject(
            Script::source(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()).base,
        ) {
            rt::local!(tracing_scope, CodeTracer_StreamScope);
            CodeTracer_StreamScope::ctor(tracing_scope, Isolate::GetCodeTracer(isolate));
            let _tracing_scope = rt::guard(tracing_scope);
            let source_name = Script::name(script.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            let os = CodeTracer_StreamScope::stream(tracing_scope);
            op_shl_char_traits_i8_i8_ptr(os, c"--- FUNCTION SOURCE (".as_ptr());
            if IsString(source_name) {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        os,
                        rt::scoped(String_::ToCString(
                            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                                source_name,
                                SourceLocation::CurrentIfDebug(),
                            )
                            .op_arrow(),
                            std::ptr::null_mut::<usize>(),
                        ))
                        .0
                        .get(),
                    ),
                    c":".as_ptr(),
                );
            }
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    os,
                    rt::scoped(SharedFunctionInfo::DebugNameCStr(
                        shared.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    ))
                    .0
                    .get(),
                ),
                c") id{".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(os, OptimizedCompilationInfo::optimization_id(info)),
                        c",".as_ptr(),
                    ),
                    source_id,
                ),
                c"} start{".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    os,
                    SharedFunctionInfo::StartPosition(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                ),
                c"} ---\n".as_ptr(),
            );
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let start = SharedFunctionInfo::StartPosition(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow());
            let len = SharedFunctionInfo::EndPosition(shared.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                .wrapping_sub(start);
            let mut source = SubStringRange::new(
                internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<String_, Undefined>, String_>(
                    Script::source(script.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                &raw const no_gc,
                start,
                len,
            );
            {
                let mut begin_1 = rt::room!(SubStringRange_iterator);
                SubStringRange::begin(&raw mut begin_1, &raw mut source);
                let mut end_1 = rt::room!(SubStringRange_iterator);
                SubStringRange::end(&raw mut end_1, &raw mut source);
                while SubStringRange_iterator::op_ne(&raw const begin_1, &raw const end_1) {
                    let c = SubStringRange_iterator::op_deref(&raw mut begin_1);
                    op_shl_AsReversiblyEscapedUC16_ref(os, &AsReversiblyEscapedUC16::new(c));
                    SubStringRange_iterator::op_inc(&raw mut begin_1);
                }
            }
            op_shl_char_traits_i8_i8_ptr(os, c"\n--- END ---\n".as_ptr());
        }
    }
}

/// Print information for the given inlining: which function was inlined and
/// where the inlining occurred.
pub unsafe fn PrintInlinedFunctionInfo(
    info: *mut OptimizedCompilationInfo,
    isolate: *mut Isolate,
    source_id: i32,
    inlining_id: i32,
    h: *const OptimizedCompilationInfo_InlinedFunctionHolder,
) {
    rt::local!(tracing_scope, CodeTracer_StreamScope);
    CodeTracer_StreamScope::ctor(tracing_scope, Isolate::GetCodeTracer(isolate));
    let _tracing_scope = rt::guard(tracing_scope);
    let os = CodeTracer_StreamScope::stream(tracing_scope);
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_i32(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(os, c"INLINE (".as_ptr()),
                                    rt::scoped(SharedFunctionInfo::DebugNameCStr(
                                        (*h).shared_info.internal_op_arrow_const_e867b().op_arrow(),
                                    ))
                                    .0
                                    .get(),
                                ),
                                c") id{".as_ptr(),
                            ),
                            OptimizedCompilationInfo::optimization_id(info),
                        ),
                        c",".as_ptr(),
                    ),
                    source_id,
                ),
                c"} AS ".as_ptr(),
            ),
            inlining_id,
        ),
        c" AT ".as_ptr(),
    );
    let position = (*h).position.position;
    if position.IsKnown() {
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"<".as_ptr()), position.InliningId()),
                    c":".as_ptr(),
                ),
                position.ScriptOffset(),
            ),
            c">".as_ptr(),
        );
    } else {
        op_shl_char_traits_i8_i8_ptr(os, c"<?>".as_ptr());
    }
    ostream::__Cr_op_shl_fn_54236(os, Some(endl_i8_char_traits_i8));
}

/// Print the source of all functions that participated in this optimizing
/// compilation. For inlined functions print source position of their inlining.
pub unsafe fn PrintParticipatingSource(info: *mut OptimizedCompilationInfo, isolate: *mut Isolate) {
    rt::local!(id_assigner, SourceIdAssigner);
    SourceIdAssigner::ctor(
        id_assigner,
        vector_InlinedFunctionHolder::size(OptimizedCompilationInfo::inlined_functions(info)),
    );
    let _id_assigner = rt::guard(id_assigner);
    PrintFunctionSource(
        info,
        isolate,
        -1,
        DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(OptimizedCompilationInfo::shared_info(info)),
    );
    let inlined = OptimizedCompilationInfo::inlined_functions(info) as *const vector_InlinedFunctionHolder;
    let mut id: u32 = 0;
    while (id as usize) < vector_InlinedFunctionHolder::size(inlined) {
        let source_id = SourceIdAssigner::GetIdFor(
            id_assigner,
            (*vector_InlinedFunctionHolder::op_index_const(inlined, id as usize)).shared_info,
        );
        PrintFunctionSource(
            info,
            isolate,
            source_id,
            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(
                (*vector_InlinedFunctionHolder::op_index_const(inlined, id as usize)).shared_info,
            ),
        );
        PrintInlinedFunctionInfo(
            info,
            isolate,
            source_id,
            id as i32,
            vector_InlinedFunctionHolder::op_index_const(inlined, id as usize),
        );
        id = id.wrapping_add(1);
    }
}

pub unsafe fn TraceScheduleAndVerify(
    info: *mut OptimizedCompilationInfo,
    data: *mut TFPipelineData,
    schedule: *mut Schedule,
    phase_name: *const i8,
) {
    TraceSchedule(info, data, schedule, phase_name);
    if (*v8_flags.p()).turbo_verify.to_bool() {
        ScheduleVerifier::Run(schedule);
    }
}

pub unsafe fn AddReducer(data: *mut TFPipelineData, graph_reducer: *mut GraphReducer, mut reducer: *mut Reducer) {
    if OptimizedCompilationInfo::source_positions(TFPipelineData::info(data)) {
        let wrapper = Zone::internal_New_T_102_41a51::<SourcePositionWrapper>(
            TFPipelineData::graph_zone(data),
            SourcePositionWrapper::new(reducer, TFPipelineData::source_positions(data)),
        );
        reducer = wrapper as *mut Reducer;
    }
    if OptimizedCompilationInfo::trace_turbo_json(TFPipelineData::info(data)) {
        let wrapper = Zone::internal_New_T_102_41a51::<NodeOriginsWrapper>(
            TFPipelineData::graph_zone(data),
            NodeOriginsWrapper::new(reducer, TFPipelineData::node_origins(data)),
        );
        reducer = wrapper as *mut Reducer;
    }
    GraphReducer::AddReducer(graph_reducer, reducer);
}

pub unsafe fn CreatePipelineStatistics(
    script: DirectHandle<Script>,
    info: *mut OptimizedCompilationInfo,
    isolate: *mut Isolate,
    zone_stats: *mut ZoneStats,
) -> *mut TurbofanPipelineStatistics {
    let mut pipeline_statistics: *mut TurbofanPipelineStatistics = std::ptr::null_mut::<TurbofanPipelineStatistics>();
    let mut trace_event_unique_category_group_enabled413 =
        Acquire_Load_isize(CreatePipelineStatistics_trace_event_unique_atomic413.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled413.is_null() {
        let this_1 = TraceEventHelper::GetTracingController();
        trace_event_unique_category_group_enabled413 = ((**(this_1 as *const *const TracingController_vtable))
            .GetCategoryGroupEnabled)(
            this_1, c"disabled-by-default-v8.turbofan".as_ptr()
        );
        Release_Store_isize(
            CreatePipelineStatistics_trace_event_unique_atomic413.p(),
            trace_event_unique_category_group_enabled413 as usize as isize,
        );
    }
    let tracing_enabled = (Relaxed_Load_i8(trace_event_unique_category_group_enabled413 as *const i8) as i32
        & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
            | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
        != 0;
    if tracing_enabled || (*v8_flags.p()).turbo_stats.to_bool() || (*v8_flags.p()).turbo_stats_nvp.to_bool() {
        let p_2 = Malloced::op_new(size_of::<TurbofanPipelineStatistics>()) as *mut TurbofanPipelineStatistics;
        TurbofanPipelineStatistics::ctor(p_2, info, Isolate::GetTurboStatistics(isolate), zone_stats);
        pipeline_statistics = p_2;
        TurbofanPipelineStatistics::BeginPhaseKind(pipeline_statistics, c"V8.TFInitializing".as_ptr());
    }
    if OptimizedCompilationInfo::trace_turbo_json(info) {
        rt::local!(json_of, TurboJsonFile);
        TurboJsonFile::ctor(json_of, info, ios_base::trunc);
        let _json_of = rt::guard(json_of);
        op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c"{\"function\" : ".as_ptr());
        JsonPrintFunctionSource(
            json_of as *mut ostream,
            -1,
            OptimizedCompilationInfo::GetDebugName(info),
            script,
            isolate,
            DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(OptimizedCompilationInfo::shared_info(info)),
            false,
        );
        op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c",\n\"phases\":[".as_ptr());
    }
    pipeline_statistics
}

pub static CreatePipelineStatistics_trace_event_unique_atomic413: rt::Global<isize> = rt::Global::new(0);

pub unsafe fn CreatePipelineStatistics_WasmCompilationData_ref(
    compilation_data: *mut WasmCompilationData,
    wasm_module: *const WasmModule,
    info: *mut OptimizedCompilationInfo,
    zone_stats: *mut ZoneStats,
) -> *mut TurbofanPipelineStatistics {
    let mut pipeline_statistics: *mut TurbofanPipelineStatistics = std::ptr::null_mut::<TurbofanPipelineStatistics>();
    let mut trace_event_unique_category_group_enabled438 =
        Acquire_Load_isize(CreatePipelineStatistics_trace_event_unique_atomic438.p()) as usize as *const u8;
    if trace_event_unique_category_group_enabled438.is_null() {
        let this_1 = TraceEventHelper::GetTracingController();
        trace_event_unique_category_group_enabled438 = ((**(this_1 as *const *const TracingController_vtable))
            .GetCategoryGroupEnabled)(
            this_1, c"disabled-by-default-v8.wasm.turbofan".as_ptr()
        );
        Release_Store_isize(
            CreatePipelineStatistics_trace_event_unique_atomic438.p(),
            trace_event_unique_category_group_enabled438 as usize as isize,
        );
    }
    let tracing_enabled = (Relaxed_Load_i8(trace_event_unique_category_group_enabled438 as *const i8) as i32
        & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
            | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
        != 0;
    if tracing_enabled || (*v8_flags.p()).turbo_stats_wasm.to_bool() {
        let p_2 = Malloced::op_new(size_of::<TurbofanPipelineStatistics>()) as *mut TurbofanPipelineStatistics;
        TurbofanPipelineStatistics::ctor(
            p_2,
            info,
            WasmEngine::GetOrCreateTurboStatistics(GetWasmEngine()),
            zone_stats,
        );
        pipeline_statistics = p_2;
        TurbofanPipelineStatistics::BeginPhaseKind(pipeline_statistics, c"V8.WasmInitializing".as_ptr());
    }
    if OptimizedCompilationInfo::trace_turbo_json(info) {
        rt::local!(json_of, TurboJsonFile);
        TurboJsonFile::ctor(json_of, info, ios_base::trunc);
        let _json_of = rt::guard(json_of);
        let mut function_name = OptimizedCompilationInfo::GetDebugName(info);
        let _function_name = rt::guard(&raw mut function_name);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c"{\"function\":\"".as_ptr()),
                function_name.get(),
            ),
            c"\", \"source\":\"".as_ptr(),
        );
        rt::local!(disassembly, ostringstream);
        ostringstream::ctor(disassembly);
        let _disassembly = rt::guard(disassembly);
        let mut source_positions = vector_BigO::new();
        let _source_positions = rt::guard(&raw mut source_positions);
        let function_bytes = base_Vector_d161b::<u8>::new_T_usize(
            (*(*compilation_data).func_body).start,
            WasmCompilationData::body_size(compilation_data),
        );
        let mut module_bytes = base_Vector_d161b::<u8>::new_T_usize(std::ptr::null::<u8>(), 0);
        let mut maybe_wire_bytes: __Cr_optional_15d95<ModuleWireBytes> =
            ((**((*compilation_data).wire_bytes_storage as *const *const WireBytesStorage_vtable)).GetModuleBytes)(
                (*compilation_data).wire_bytes_storage,
            );
        if __Cr_optional_15d95::<ModuleWireBytes>::__Cr_to_bool_const_7821f(&raw const maybe_wire_bytes) {
            module_bytes = (*__Cr_optional_15d95::<ModuleWireBytes>::__Cr_op_arrow_35013(&raw mut maybe_wire_bytes))
                .module_bytes();
        }
        DisassembleFunction_Vector_const_u8(
            wasm_module,
            (*compilation_data).func_index,
            function_bytes,
            module_bytes,
            (*(*compilation_data).func_body).offset,
            disassembly as *mut ostream,
            &raw mut source_positions,
        );
        {
            let mut range_1 = rt::room!(string);
            ostringstream::str__const(&raw mut range_1, disassembly);
            let _range_1 = rt::guard(&raw mut range_1);
            for c in rt::each(string::__Cr_begin_97e26(&raw mut range_1).__i_, string::end(&raw mut range_1).__i_) {
                op_shl_AsEscapedUC16ForJSON_ref(json_of as *mut ostream, &AsEscapedUC16ForJSON::new(*c as u16));
            }
        }
        op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c"\",\n\"sourceLineToBytecodePosition\" : [".as_ptr());
        let mut insert_comma = false;
        for val in rt::values(
            vector_BigO::begin(&raw mut source_positions).__i_,
            vector_BigO::end(&raw mut source_positions).__i_,
        ) {
            if insert_comma {
                op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c", ".as_ptr());
            }
            ostream::op_shl_u32(json_of as *mut ostream, val);
            insert_comma = true;
        }
        op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c"],\n\"phases\":[".as_ptr());
    }
    pipeline_statistics
}

pub static CreatePipelineStatistics_trace_event_unique_atomic438: rt::Global<isize> = rt::Global::new(0);

pub unsafe fn GenerateCodeFromTurboshaftGraph(
    linkage: *mut Linkage,
    turboshaft_pipeline: *mut crate::src::compiler::turboshaft::pipelines::Pipeline,
    turbofan_pipeline: *mut PipelineImpl,
    mut osr_helper: shared_ptr<OsrHelper, *mut OsrHelper>,
) -> bool {
    let _osr_helper = rt::guard(&raw mut osr_helper);
    let turboshaft_data = crate::src::compiler::turboshaft::pipelines::Pipeline::data(turboshaft_pipeline);
    PipelineData::InitializeCodegenComponent(
        turboshaft_data,
        shared_ptr::<OsrHelper, *mut OsrHelper>::__Cr_new_T_d58d3(osr_helper),
        std::ptr::null_mut::<JumpOptimizationInfo>(),
    );
    let mut clear_on_failure = Pipeline_ClearComponentsOnFailureScope::new(turboshaft_data);
    let _clear_on_failure = rt::guard(&raw mut clear_on_failure);
    // Run Turboshaft instruction selection.
    if !crate::src::compiler::turboshaft::pipelines::Pipeline::PrepareForInstructionSelection(
        turboshaft_pipeline,
        std::ptr::null::<ProfileDataFromFile>(),
    ) {
        return false;
    }
    if !crate::src::compiler::turboshaft::pipelines::Pipeline::SelectInstructions(turboshaft_pipeline, linkage) {
        return false;
    }
    // We can release the graph now.
    PipelineData::ClearGraphComponent(turboshaft_data);
    if !crate::src::compiler::turboshaft::pipelines::Pipeline::AllocateRegisters(
        turboshaft_pipeline,
        Linkage::GetIncomingDescriptor(linkage),
    ) {
        return false;
    }
    if !crate::src::compiler::turboshaft::pipelines::Pipeline::AssembleCode(turboshaft_pipeline, linkage) {
        return false;
    }
    Pipeline_ClearComponentsOnFailureScope::MarkSucceeded(&raw mut clear_on_failure);
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineCompilationJob {
    pub base: TurbofanCompilationJob,
    pub zone_: __Cr_optional_695cf<Zone, __optional_move_base_Zone_0>,
    pub zone_stats_: ZoneStats,
    pub compilation_info_: OptimizedCompilationInfo,
    pub state_: __Cr_optional_695cf<PipelineCompilationJob_PipelineState, __optional_move_base_PipelineState_0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineCompilationJob_vtable {
    pub destroy: unsafe fn(*mut PipelineCompilationJob),
    pub delete: unsafe fn(*mut PipelineCompilationJob),
    pub PrepareJobImpl: unsafe fn(*mut PipelineCompilationJob, *mut Isolate) -> CompilationJob_Status,
    pub ExecuteJobImpl:
        unsafe fn(*mut PipelineCompilationJob, *mut RuntimeCallStats, *mut LocalIsolate) -> CompilationJob_Status,
    pub FinalizeJobImpl: unsafe fn(*mut PipelineCompilationJob, *mut Isolate) -> CompilationJob_Status,
    pub FinalizeOrder: unsafe fn(*const PipelineCompilationJob) -> i32,
}

pub static PipelineCompilationJob_VTABLE: rt::Const<(rt::VTable<PipelineCompilationJob_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PipelineCompilationJob_vtable {
            destroy: PipelineCompilationJob::dtor,
            delete: |p0| unsafe {
                PipelineCompilationJob::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            PrepareJobImpl: PipelineCompilationJob::PrepareJobImpl,
            ExecuteJobImpl: PipelineCompilationJob::ExecuteJobImpl,
            FinalizeJobImpl: PipelineCompilationJob::FinalizeJobImpl,
            FinalizeOrder: |p0| unsafe { TurbofanCompilationJob::FinalizeOrder(p0 as *const TurbofanCompilationJob) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineCompilationJob_PipelineState {
    pub pipeline_statistics: unique_ptr_TurbofanPipelineStatistics,
    pub data: TFPipelineData,
    pub turboshaft_data: PipelineData,
    pub pipeline: PipelineImpl,
    pub linkage: *mut Linkage,
}

impl PipelineCompilationJob_PipelineState {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        PipelineData::dtor(&raw mut (*this).turboshaft_data);
        TFPipelineData::dtor(&raw mut (*this).data);
        unique_ptr_TurbofanPipelineStatistics::__Cr_dtor_cffd1(&raw mut (*this).pipeline_statistics);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        shared_info: Handle<SharedFunctionInfo>,
        compilation_info: *mut OptimizedCompilationInfo,
        zone_stats: *mut ZoneStats,
    ) {
        (*this).pipeline_statistics = unique_ptr_TurbofanPipelineStatistics::new_165(CreatePipelineStatistics(
            internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Script>(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                    SharedFunctionInfo::script(shared_info.internal_op_arrow_const_e867b().op_arrow()),
                    SourceLocation::CurrentIfDebug(),
                ),
                isolate,
            ),
            compilation_info,
            isolate,
            zone_stats,
        ));
        TFPipelineData::ctor(
            &raw mut (*this).data,
            zone_stats,
            isolate,
            compilation_info,
            (*this).pipeline_statistics.get(),
        );
        PipelineData::ctor(
            &raw mut (*this).turboshaft_data,
            zone_stats,
            turboshaft_pipeline_kind::kJS,
            isolate,
            compilation_info,
            &AssemblerOptions::Default_(isolate),
            kNoSourcePosition,
        );
        (*this).pipeline = PipelineImpl::new(&raw mut (*this).data);
        (*this).linkage = std::ptr::null_mut::<Linkage>();
        PipelineData::set_pipeline_statistics(&raw mut (*this).turboshaft_data, (*this).pipeline_statistics.get());
    }
}

impl PipelineCompilationJob {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        shared_info: Handle<SharedFunctionInfo>,
        function: Handle<JSFunction>,
        osr_offset: BytecodeOffset,
        code_kind: CodeKind,
    ) {
        *(this as *mut *const rt::Table) = &raw const PipelineCompilationJob_VTABLE.0.0.slots as *const rt::Table;
        TurbofanCompilationJob::ctor(
            this as *mut TurbofanCompilationJob,
            isolate,
            &raw mut (*this).compilation_info_,
            compilation_job_state::kReadyToPrepare,
        );
        *(this as *mut *const rt::Table) = &raw const PipelineCompilationJob_VTABLE.0.0.slots as *const rt::Table;
        __Cr_optional_695cf::<Zone, __optional_move_base_Zone_0>::ctor_in_place_t::<30>(
            &raw mut (*this).zone_,
            in_place,
            Isolate::allocator(isolate),
            kPipelineCompilationJobZoneName.p(),
        );
        ZoneStats::ctor(&raw mut (*this).zone_stats_, Isolate::allocator(isolate));
        OptimizedCompilationInfo::internal_ctor_Zone_ptr_Isolate_ptr_Handle_SharedFunctionInfo__74ac4(
            &raw mut (*this).compilation_info_,
            __Cr_optional_695cf::<Zone, __optional_move_base_Zone_0>::__Cr_op_deref_3969b(&raw mut (*this).zone_),
            isolate,
            shared_info,
            function,
            code_kind,
            osr_offset,
        );
        __Cr_optional_695cf::<PipelineCompilationJob_PipelineState, __optional_move_base_PipelineState_0>::ctor_in_place_t_f7b2(&raw mut (*this).state_, in_place, isolate, shared_info, TurbofanCompilationJob::compilation_info(this as *const TurbofanCompilationJob), &raw mut (*this).zone_stats_);
    }

    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_695cf::<PipelineCompilationJob_PipelineState, __optional_move_base_PipelineState_0>::__Cr_dtor_8e4dc(&raw mut (*this).state_);
        OptimizedCompilationInfo::dtor(&raw mut (*this).compilation_info_);
        ZoneStats::dtor(&raw mut (*this).zone_stats_);
        __Cr_optional_695cf::<Zone, __optional_move_base_Zone_0>::__Cr_dtor_7b62e(&raw mut (*this).zone_);
        TurbofanCompilationJob::dtor(this as *mut TurbofanCompilationJob);
    }
}

pub unsafe fn TraceSchedule(
    info: *mut OptimizedCompilationInfo,
    data: *mut TFPipelineData,
    schedule: *mut Schedule,
    phase_name: *const i8,
) {
    if OptimizedCompilationInfo::trace_turbo_json(info) {
        rt::local!(scope, UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(scope, TFPipelineData::broker(data), true);
        let _scope = rt::guard(scope);
        rt::local!(json_of, TurboJsonFile);
        TurboJsonFile::ctor(json_of, info, ios_base::app);
        let _json_of = rt::guard(json_of);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c"{\"name\":\"".as_ptr()),
                    phase_name,
                ),
                c"\",\"type\":\"schedule\"".as_ptr(),
            ),
            c",\"data\":\"".as_ptr(),
        );
        rt::local!(schedule_stream, stringstream);
        stringstream::ctor(schedule_stream);
        let _schedule_stream = rt::guard(schedule_stream);
        op_shl_Schedule_ref((schedule_stream as *mut u8).add(16) as *mut ostream, schedule);
        let mut schedule_string = rt::room!(string);
        stringstream::str__const(&raw mut schedule_string, schedule_stream);
        let _schedule_string = rt::guard(&raw mut schedule_string);
        for c in rt::each(
            string::__Cr_begin_97e26(&raw mut schedule_string).__i_,
            string::end(&raw mut schedule_string).__i_,
        ) {
            op_shl_AsEscapedUC16ForJSON_ref(json_of as *mut ostream, &AsEscapedUC16ForJSON::new(*c as u16));
        }
        op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c"\"},\n".as_ptr());
    }
    if OptimizedCompilationInfo::trace_turbo_graph(info) || (*v8_flags.p()).trace_turbo_scheduler.to_bool() {
        rt::local!(scope, UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(scope, TFPipelineData::broker(data), true);
        let _scope_2 = rt::guard(scope);
        rt::local!(tracing_scope, CodeTracer_StreamScope);
        CodeTracer_StreamScope::ctor(tracing_scope, TFPipelineData::GetCodeTracer(data));
        let _tracing_scope = rt::guard(tracing_scope);
        op_shl_Schedule_ref(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(CodeTracer_StreamScope::stream(tracing_scope), c"----- ".as_ptr()),
                    phase_name,
                ),
                c" -----\n".as_ptr(),
            ),
            schedule,
        );
    }
}

/// Print the code after compiling it.
pub unsafe fn PrintCode(isolate: *mut Isolate, code: DirectHandle<Code>, info: *mut OptimizedCompilationInfo) {
    if (*v8_flags.p()).print_opt_source.to_bool() && OptimizedCompilationInfo::IsOptimizing(info) {
        PrintParticipatingSource(info, isolate);
    }
}

/// The CheckMaps node can migrate objects with deprecated maps. Afterwards, we
/// check the resulting object against a fixed list of maps known at compile
/// time. This is problematic if we made any assumptions about an object with the
/// deprecated map, as it now changed shape. Therefore, we want to avoid
/// embedding deprecated maps, as objects with these maps can be changed by
/// CheckMaps.
/// The following code only checks for deprecated maps at the end of compilation,
/// but doesn't protect us against the embedded maps becoming deprecated later.
/// However, this is enough, since if the map becomes deprecated later, it will
/// migrate to a new map not yet known at compile time, so if we migrate to it as
/// part of a CheckMaps, this check will always fail afterwards and deoptimize.
/// This in turn relies on a runtime invariant that map migrations always target
/// newly allocated maps.
pub unsafe fn CheckNoDeprecatedMaps(maps: base_Vector_d161b<Handle<Map>>) -> bool {
    for at_1 in rt::each(maps.begin(), maps.end()) {
        let map = DirectHandle::<Map>::internal_new_T_674_f08ef(*at_1);
        if Map::is_deprecated(map.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return false;
        }
    }
    true
}

/// Ensure that the RuntimeStats table is set on the PipelineData for
/// duration of the job phase and unset immediately afterwards. Each job
/// needs to set the correct RuntimeCallStats table depending on whether it
/// is running on a background or foreground thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineJobScope {
    pub high_throughput_scope_: HighAllocationThroughputScope,
    pub data_: *mut TFPipelineData,
    pub turboshaft_data_: *mut PipelineData,
    pub current_broker_: CurrentHeapBrokerScope,
}

impl rt::Destroy for PipelineJobScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PipelineJobScope) { PipelineJobScope::dtor(this) }
}

impl PipelineJobScope {
    #[inline]
    pub unsafe fn new_TFPipelineData_ptr(data: *mut TFPipelineData, stats: *mut RuntimeCallStats) -> Self {
        let this = Self {
            high_throughput_scope_: HighAllocationThroughputScope::new(V8::GetCurrentPlatform()),
            data_: data,
            turboshaft_data_: std::ptr::null_mut::<PipelineData>(),
            current_broker_: rt::room!(CurrentHeapBrokerScope),
        };
        _ = CurrentHeapBrokerScope::new(TFPipelineData::broker(this.data_));
        TFPipelineData::set_runtime_call_stats(this.data_, stats);
        this
    }

    #[inline]
    pub unsafe fn new(turboshaft_data: *mut PipelineData, stats: *mut RuntimeCallStats) -> Self {
        let this = Self {
            high_throughput_scope_: HighAllocationThroughputScope::new(V8::GetCurrentPlatform()),
            data_: std::ptr::null_mut::<TFPipelineData>(),
            turboshaft_data_: turboshaft_data,
            current_broker_: rt::room!(CurrentHeapBrokerScope),
        };
        _ = CurrentHeapBrokerScope::new(PipelineData::broker(this.turboshaft_data_));
        PipelineData::set_runtime_call_stats(this.turboshaft_data_, stats);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).data_.is_null() {
            TFPipelineData::set_runtime_call_stats((*this).data_, std::ptr::null_mut::<RuntimeCallStats>());
        }
        if !(*this).turboshaft_data_.is_null() {
            PipelineData::set_runtime_call_stats((*this).turboshaft_data_, std::ptr::null_mut::<RuntimeCallStats>());
        }
        HighAllocationThroughputScope::dtor(&raw mut (*this).high_throughput_scope_);
    }
}

impl PipelineCompilationJob {
    pub unsafe fn PrepareJobImpl(this: *mut Self, isolate: *mut Isolate) -> CompilationJob_Status {
        // Ensure that the RuntimeCallStats table of main thread is available for
        // phases happening during PrepareJob.
        let _scope =
            rt::scoped(PipelineJobScope::new_TFPipelineData_ptr(
                &raw mut (*__Cr_optional_695cf::<
                    PipelineCompilationJob_PipelineState,
                    __optional_move_base_PipelineState_0,
                >::__Cr_op_arrow_f3827(&raw mut (*this).state_))
                .data,
                Counters::runtime_call_stats(Isolate::counters(isolate)),
            ));
        {
            rt::temp!(t_2, unique_ptr_i8_array);
            rt::temp!(t_1, string);
            OptimizedCompilationInfo::set_debug_name(
                TurbofanCompilationJob::compilation_info(this as *const TurbofanCompilationJob),
                {
                    string::ctor_0(
                        t_1.p(),
                        (*{
                            *t_2.p() = OptimizedCompilationInfo::GetDebugName(
                                TurbofanCompilationJob::compilation_info(this as *const TurbofanCompilationJob),
                            );
                            t_2.live()
                        })
                        .get(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_1.live()
                },
            );
        }
        if BytecodeArray::length(
            OptimizedCompilationInfo::bytecode_array(TurbofanCompilationJob::compilation_info(
                this as *const TurbofanCompilationJob,
            ))
            .internal_op_arrow_const_e867b()
            .op_arrow(),
        ) > (*v8_flags.p()).max_optimized_bytecode_size.to_i32()
        {
            return TurbofanCompilationJob::AbortOptimization(
                this as *mut TurbofanCompilationJob,
                bailout_reason::kFunctionTooBig,
            );
        }
        // TODO(victorgomes): We can remove this compilation option. This should
        // always be true.
        OptimizedCompilationInfo::set_bailout_on_uninitialized(TurbofanCompilationJob::compilation_info(
            this as *const TurbofanCompilationJob,
        ));
        if (*v8_flags.p()).turbo_loop_peeling.to_bool() {
            OptimizedCompilationInfo::set_loop_peeling(TurbofanCompilationJob::compilation_info(
                this as *const TurbofanCompilationJob,
            ));
        }
        if (*v8_flags.p()).turbo_inlining.to_bool() {
            OptimizedCompilationInfo::set_inlining(TurbofanCompilationJob::compilation_info(
                this as *const TurbofanCompilationJob,
            ));
        }
        if (*v8_flags.p()).turbo_allocation_folding.to_bool() {
            OptimizedCompilationInfo::set_allocation_folding(TurbofanCompilationJob::compilation_info(
                this as *const TurbofanCompilationJob,
            ));
        }
        // Determine whether to specialize the code for the function's context.
        // We can't do this in the case of OSR, because we want to cache the
        // generated code on the native context keyed on SharedFunctionInfo.
        // TODO(mythria): Check if it is better to key the OSR cache on JSFunction and
        // allow context specialization for OSR code.
        if !SharedFunctionInfo::function_context_independent_compiled(
            OptimizedCompilationInfo::shared_info(TurbofanCompilationJob::compilation_info(
                this as *const TurbofanCompilationJob,
            ))
            .internal_op_arrow_const_e867b()
            .op_arrow(),
        ) && HeapObject::map(
            JSFunction::raw_feedback_cell(
                OptimizedCompilationInfo::closure(TurbofanCompilationJob::compilation_info(
                    this as *const TurbofanCompilationJob,
                ))
                .internal_op_arrow_const_e867b()
                .op_arrow(),
            )
            .op_arrow() as *const HeapObject,
        )
        .base
        .base
        .op_eq::<1>(ReadOnlyRoots::new_Isolate_ptr(isolate).one_closure_cell_map().base.base.base)
            && !OptimizedCompilationInfo::is_osr(TurbofanCompilationJob::compilation_info(
                this as *const TurbofanCompilationJob,
            ))
        {
            OptimizedCompilationInfo::set_function_context_specializing(TurbofanCompilationJob::compilation_info(
                this as *const TurbofanCompilationJob,
            ));
            TFPipelineData::ChooseSpecializationContext(
                &raw mut (*__Cr_optional_695cf::<
                    PipelineCompilationJob_PipelineState,
                    __optional_move_base_PipelineState_0,
                >::__Cr_op_arrow_f3827(&raw mut (*this).state_))
                .data,
            );
        } else if (*v8_flags.p()).always_specialize_for_script_context.to_bool()
            && !OptimizedCompilationInfo::is_osr(TurbofanCompilationJob::compilation_info(
                this as *const TurbofanCompilationJob,
            ))
        {
            TFPipelineData::ChooseSpecializationContext(
                &raw mut (*__Cr_optional_695cf::<
                    PipelineCompilationJob_PipelineState,
                    __optional_move_base_PipelineState_0,
                >::__Cr_op_arrow_f3827(&raw mut (*this).state_))
                .data,
            );
        }
        if OptimizedCompilationInfo::source_positions(TurbofanCompilationJob::compilation_info(
            this as *const TurbofanCompilationJob,
        )) {
            SharedFunctionInfo::EnsureSourcePositionsAvailable(
                isolate,
                DirectHandle::<SharedFunctionInfo>::internal_new_T_674_f08ef(OptimizedCompilationInfo::shared_info(
                    TurbofanCompilationJob::compilation_info(this as *const TurbofanCompilationJob),
                )),
            );
        }
        TFPipelineData::set_start_source_position(&raw mut (*__Cr_optional_695cf::<PipelineCompilationJob_PipelineState, __optional_move_base_PipelineState_0>::__Cr_op_arrow_f3827(&raw mut (*this).state_)).data, SharedFunctionInfo::StartPosition(OptimizedCompilationInfo::shared_info(TurbofanCompilationJob::compilation_info(this as *const TurbofanCompilationJob)).internal_op_arrow_const_e867b().op_arrow()));
        (*__Cr_optional_695cf::<PipelineCompilationJob_PipelineState, __optional_move_base_PipelineState_0>::__Cr_op_arrow_f3827(&raw mut (*this).state_)).linkage = Zone::internal_New_T_102_41a51::<Linkage>(OptimizedCompilationInfo::zone(TurbofanCompilationJob::compilation_info(this as *const TurbofanCompilationJob)), Linkage::new(Linkage::ComputeIncoming(OptimizedCompilationInfo::zone(TurbofanCompilationJob::compilation_info(this as *const TurbofanCompilationJob)), TurbofanCompilationJob::compilation_info(this as *const TurbofanCompilationJob))));
        if OptimizedCompilationInfo::is_osr(TurbofanCompilationJob::compilation_info(
            this as *const TurbofanCompilationJob,
        )) {
            TFPipelineData::InitializeOsrHelper(
                &raw mut (*__Cr_optional_695cf::<
                    PipelineCompilationJob_PipelineState,
                    __optional_move_base_PipelineState_0,
                >::__Cr_op_arrow_f3827(&raw mut (*this).state_))
                .data,
            );
        }
        // InitializeHeapBroker() and CreateGraph() may already use
        // IsPendingAllocation.
        Heap::PublishMainThreadPendingAllocations(Isolate::heap(isolate));
        if !PipelineImpl::InitializeHeapBroker(&raw mut (*__Cr_optional_695cf::<PipelineCompilationJob_PipelineState, __optional_move_base_PipelineState_0>::__Cr_op_arrow_f3827(&raw mut (*this).state_)).pipeline) {
            return CompilationJob::FAILED;
        }
        // Serialization may have allocated.
        Heap::PublishMainThreadPendingAllocations(Isolate::heap(isolate));
        CompilationJob::SUCCEEDED
    }

    pub unsafe fn ExecuteJobImpl(
        this: *mut Self,
        stats: *mut RuntimeCallStats,
        local_isolate: *mut LocalIsolate,
    ) -> CompilationJob_Status {
        let status =
            PipelineCompilationJob_ExecuteJobImpl_Lambda::call(&PipelineCompilationJob_ExecuteJobImpl_Lambda {
                this_: this,
                stats,
                local_isolate,
            });
        if status != CompilationJob::SUCCEEDED {
            {
                rt::local!(unparked_scope, UnparkedScopeIfNeeded);
                UnparkedScopeIfNeeded::ctor_LocalIsolate_ptr(unparked_scope, local_isolate, true);
                let _unparked_scope = rt::guard(unparked_scope);
                JSHeapBroker::DetachCanonicalHandles_OptimizedCompilationInfo(
                    TFPipelineData::broker(
                        &raw const (*__Cr_optional_695cf::<
                            PipelineCompilationJob_PipelineState,
                            __optional_move_base_PipelineState_0,
                        >::__Cr_op_arrow_f3827(&raw mut (*this).state_))
                        .data,
                    ),
                    TurbofanCompilationJob::compilation_info(this as *const TurbofanCompilationJob),
                );
            }
            Self::CleanupAfterFailedExecute(this);
        }
        status
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PipelineCompilationJob_ExecuteJobImpl_Lambda {
    pub this_: *mut PipelineCompilationJob,
    pub stats: *mut RuntimeCallStats,
    pub local_isolate: *mut LocalIsolate,
}

impl PipelineCompilationJob_ExecuteJobImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> CompilationJob_Status {
        // Ensure that the RuntimeCallStats table is only available during execution
        // and not during finalization as that might be on a different thread.
        let _scope =
            rt::scoped(PipelineJobScope::new_TFPipelineData_ptr(
                &raw mut (*__Cr_optional_695cf::<
                    PipelineCompilationJob_PipelineState,
                    __optional_move_base_PipelineState_0,
                >::__Cr_op_arrow_f3827(&raw mut (*(*this).this_).state_))
                .data,
                (*this).stats,
            ));
        let _local_isolate_scope = rt::scoped(LocalIsolateScope::new(
            TFPipelineData::broker(
                &raw const (*__Cr_optional_695cf::<
                    PipelineCompilationJob_PipelineState,
                    __optional_move_base_PipelineState_0,
                >::__Cr_op_arrow_f3827(&raw mut (*(*this).this_).state_))
                .data,
            ),
            TFPipelineData::info(
                &raw const (*__Cr_optional_695cf::<
                    PipelineCompilationJob_PipelineState,
                    __optional_move_base_PipelineState_0,
                >::__Cr_op_arrow_f3827(&raw mut (*(*this).this_).state_))
                .data,
            ),
            (*this).local_isolate,
        ));
        PipelineData::InitializeBrokerAndDependencies(&raw mut (*__Cr_optional_695cf::<PipelineCompilationJob_PipelineState, __optional_move_base_PipelineState_0>::__Cr_op_arrow_f3827(&raw mut (*(*this).this_).state_)).turboshaft_data, TFPipelineData::broker_ptr(&raw mut (*__Cr_optional_695cf::<PipelineCompilationJob_PipelineState, __optional_move_base_PipelineState_0>::__Cr_op_arrow_f3827(&raw mut (*(*this).this_).state_)).data), TFPipelineData::dependencies(&raw const (*__Cr_optional_695cf::<PipelineCompilationJob_PipelineState, __optional_move_base_PipelineState_0>::__Cr_op_arrow_f3827(&raw mut (*(*this).this_).state_)).data));
        let mut turboshaft_pipeline = crate::src::compiler::turboshaft::pipelines::Pipeline::new_Linkage_ptr(&raw mut (*__Cr_optional_695cf::<PipelineCompilationJob_PipelineState, __optional_move_base_PipelineState_0>::__Cr_op_arrow_f3827(&raw mut (*(*this).this_).state_)).turboshaft_data, (*__Cr_optional_695cf::<PipelineCompilationJob_PipelineState, __optional_move_base_PipelineState_0>::__Cr_op_arrow_f3827(&raw mut (*(*this).this_).state_)).linkage);
        let _turboshaft_pipeline = rt::guard(&raw mut turboshaft_pipeline);
        if OptimizedCompilationInfo::was_cancelled(&raw const (*(*this).this_).compilation_info_) {
            return TurbofanCompilationJob::AbortOptimization(
                (*this).this_ as *mut TurbofanCompilationJob,
                bailout_reason::kCancelled,
            );
        }
        if (*v8_flags.p()).turbolev.to_bool() {
            if !crate::src::compiler::turboshaft::pipelines::Pipeline::CreateGraphWithMaglev(&raw mut turboshaft_pipeline, (*__Cr_optional_695cf::<PipelineCompilationJob_PipelineState, __optional_move_base_PipelineState_0>::__Cr_op_arrow_f3827(&raw mut (*(*this).this_).state_)).linkage) {
                return TurbofanCompilationJob::AbortOptimization((*this).this_ as *mut TurbofanCompilationJob, bailout_reason::kTurbofanGraphBuildingFailed);
            }
        } else {
            if !PipelineImpl::CreateGraph(&raw mut (*__Cr_optional_695cf::<PipelineCompilationJob_PipelineState, __optional_move_base_PipelineState_0>::__Cr_op_arrow_f3827(&raw mut (*(*this).this_).state_)).pipeline, (*__Cr_optional_695cf::<PipelineCompilationJob_PipelineState, __optional_move_base_PipelineState_0>::__Cr_op_arrow_f3827(&raw mut (*(*this).this_).state_)).linkage) {
                return TurbofanCompilationJob::AbortOptimization((*this).this_ as *mut TurbofanCompilationJob, bailout_reason::kTurbofanGraphBuildingFailed);
            }
            // We selectively Unpark inside OptimizeTurbofanGraph.
            if !PipelineImpl::OptimizeTurbofanGraph(&raw mut (*__Cr_optional_695cf::<PipelineCompilationJob_PipelineState, __optional_move_base_PipelineState_0>::__Cr_op_arrow_f3827(&raw mut (*(*this).this_).state_)).pipeline, (*__Cr_optional_695cf::<PipelineCompilationJob_PipelineState, __optional_move_base_PipelineState_0>::__Cr_op_arrow_f3827(&raw mut (*(*this).this_).state_)).linkage) {
                return CompilationJob::FAILED;
            }
            // We convert the turbofan graph to turboshaft.
            if !crate::src::compiler::turboshaft::pipelines::Pipeline::CreateGraphFromTurbofan(&raw mut turboshaft_pipeline, &raw mut (*__Cr_optional_695cf::<PipelineCompilationJob_PipelineState, __optional_move_base_PipelineState_0>::__Cr_op_arrow_f3827(&raw mut (*(*this).this_).state_)).data, (*__Cr_optional_695cf::<PipelineCompilationJob_PipelineState, __optional_move_base_PipelineState_0>::__Cr_op_arrow_f3827(&raw mut (*(*this).this_).state_)).linkage) {
                TFPipelineData::EndPhaseKind(&raw mut (*__Cr_optional_695cf::<PipelineCompilationJob_PipelineState, __optional_move_base_PipelineState_0>::__Cr_op_arrow_f3827(&raw mut (*(*this).this_).state_)).data);
                return CompilationJob::FAILED;
            }
        }
        if !crate::src::compiler::turboshaft::pipelines::Pipeline::OptimizeTurboshaftGraph(&raw mut turboshaft_pipeline, (*__Cr_optional_695cf::<PipelineCompilationJob_PipelineState, __optional_move_base_PipelineState_0>::__Cr_op_arrow_f3827(&raw mut (*(*this).this_).state_)).linkage) {
            return CompilationJob::FAILED;
        }
        let success = GenerateCodeFromTurboshaftGraph((*__Cr_optional_695cf::<PipelineCompilationJob_PipelineState, __optional_move_base_PipelineState_0>::__Cr_op_arrow_f3827(&raw mut (*(*this).this_).state_)).linkage, &raw mut turboshaft_pipeline, &raw mut (*__Cr_optional_695cf::<PipelineCompilationJob_PipelineState, __optional_move_base_PipelineState_0>::__Cr_op_arrow_f3827(&raw mut (*(*this).this_).state_)).pipeline, TFPipelineData::osr_helper_ptr(&raw const (*__Cr_optional_695cf::<PipelineCompilationJob_PipelineState, __optional_move_base_PipelineState_0>::__Cr_op_arrow_f3827(&raw mut (*(*this).this_).state_)).data));
        if success { CompilationJob::SUCCEEDED } else { CompilationJob::FAILED }
    }
}

impl PipelineCompilationJob {
    pub unsafe fn CleanupAfterFailedExecute(this: *mut Self) {
        // Failed jobs sit in OptimizingCompileDispatcher's output queue until the
        // main thread drains them, and FinalizeJobImpl is never called on them.
        // Destroy all execution pipeline state (including JSHeapBroker and
        // TurbofanPipelineStatistics, which reference zone_) before resetting zone_.
        __Cr___optional_destruct_base_85709::<PipelineCompilationJob_PipelineState>::__Cr_reset_3d09a(
            &raw mut (*this).state_.base.base.base.base.base.base,
        );
        OptimizedCompilationInfo::reset_zone(&raw mut (*this).compilation_info_);
        __Cr___optional_destruct_base_85709::<Zone>::__Cr_reset_5c9d2(
            &raw mut (*this).zone_.base.base.base.base.base.base,
        );
    }

    pub unsafe fn FinalizeJobImpl(this: *mut Self, isolate: *mut Isolate) -> CompilationJob_Status {
        // Ensure that the RuntimeCallStats table of main thread is available for
        // phases happening during PrepareJob.
        let _scope =
            rt::scoped(PipelineJobScope::new_TFPipelineData_ptr(
                &raw mut (*__Cr_optional_695cf::<
                    PipelineCompilationJob_PipelineState,
                    __optional_move_base_PipelineState_0,
                >::__Cr_op_arrow_f3827(&raw mut (*this).state_))
                .data,
                Counters::runtime_call_stats(Isolate::counters(isolate)),
            ));
        let mut code = Handle::<Code>::new();
        let mut turboshaft_pipeline =
            crate::src::compiler::turboshaft::pipelines::Pipeline::new(
                &raw mut (*__Cr_optional_695cf::<
                    PipelineCompilationJob_PipelineState,
                    __optional_move_base_PipelineState_0,
                >::__Cr_op_arrow_f3827(&raw mut (*this).state_))
                .turboshaft_data,
                kNoLinkage,
            );
        let _turboshaft_pipeline = rt::guard(&raw mut turboshaft_pipeline);
        let maybe_code =
            crate::src::compiler::turboshaft::pipelines::Pipeline::FinalizeCode(&raw mut turboshaft_pipeline, true);
        if !maybe_code.internal_ToHandle_T_const_64_1503d(&raw mut code) {
            if OptimizedCompilationInfo::bailout_reason(TurbofanCompilationJob::compilation_info(
                this as *const TurbofanCompilationJob,
            )) == bailout_reason::kNoReason
            {
                return TurbofanCompilationJob::AbortOptimization(
                    this as *mut TurbofanCompilationJob,
                    bailout_reason::kTurbofanCodeGenerationFailed,
                );
            }
            return CompilationJob::FAILED;
        }
        let context = DirectHandle::<NativeContext>::internal_new_T_Isolate_ptr_439a9(
            OptimizedCompilationInfo::native_context(TurbofanCompilationJob::compilation_info(
                this as *const TurbofanCompilationJob,
            )),
            isolate,
        );
        if NativeContext::IsDetached(context.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            return TurbofanCompilationJob::AbortOptimization(
                this as *mut TurbofanCompilationJob,
                bailout_reason::kDetachedNativeContext,
            );
        }
        let code_generator = PipelineData::code_generator(
            &raw const (*__Cr_optional_695cf::<
                PipelineCompilationJob_PipelineState,
                __optional_move_base_PipelineState_0,
            >::__Cr_op_arrow_f3827(&raw mut (*this).state_))
            .turboshaft_data,
        );
        let maps = CodeGenerator::retained_maps(code_generator);
        if !CheckNoDeprecatedMaps(maps) {
            return TurbofanCompilationJob::RetryOptimization(
                this as *mut TurbofanCompilationJob,
                bailout_reason::kConcurrentMapDeprecation,
            );
        }
        if !crate::src::compiler::turboshaft::pipelines::Pipeline::CommitDependencies(
            &raw mut turboshaft_pipeline,
            code,
        ) {
            return TurbofanCompilationJob::RetryOptimization(
                this as *mut TurbofanCompilationJob,
                bailout_reason::kBailedOutDueToDependencyChange,
            );
        }
        OptimizedCompilationInfo::SetCode(
            TurbofanCompilationJob::compilation_info(this as *const TurbofanCompilationJob),
            code,
        );
        OptimizedCompilationJob::RegisterWeakObjectsInOptimizedCode(
            this as *mut OptimizedCompilationJob,
            isolate,
            context,
            DirectHandle::<Code>::internal_new_T_674_f08ef(code),
            maps,
        );
        CompilationJob::SUCCEEDED
    }
}

impl PipelineImpl {
    /// Helpers for executing pipeline phases.
    pub unsafe fn Run_ComputeSchedulePhase(this: *mut Self) -> bool {
        rt::local!(scope, PipelineRunScope);
        PipelineRunScope::ctor(scope, (*this).data_, ComputeSchedulePhase::phase_name());
        let _scope = rt::guard(scope);
        let mut phase = rt::room!(ComputeSchedulePhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            ComputeSchedulePhase::synchronization_point_name(),
        );
        ComputeSchedulePhase::Run(&raw mut phase, (*this).data_, PipelineRunScope::zone(scope));
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    pub unsafe fn Run_EarlyGraphTrimmingPhase(this: *mut Self) -> bool {
        rt::local!(scope, PipelineRunScope);
        PipelineRunScope::ctor(scope, (*this).data_, EarlyGraphTrimmingPhase::phase_name());
        let _scope = rt::guard(scope);
        let mut phase = rt::room!(EarlyGraphTrimmingPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            EarlyGraphTrimmingPhase::synchronization_point_name(),
        );
        EarlyGraphTrimmingPhase::Run(&raw mut phase, (*this).data_, PipelineRunScope::zone(scope));
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    pub unsafe fn Run_EarlyOptimizationPhase(this: *mut Self) -> bool {
        rt::local!(scope, PipelineRunScope);
        PipelineRunScope::ctor(scope, (*this).data_, EarlyOptimizationPhase::phase_name());
        let _scope = rt::guard(scope);
        let mut phase = rt::room!(EarlyOptimizationPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            EarlyOptimizationPhase::synchronization_point_name(),
        );
        EarlyOptimizationPhase::Run(&raw mut phase, (*this).data_, PipelineRunScope::zone(scope));
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    pub unsafe fn Run_EscapeAnalysisPhase(this: *mut Self) -> bool {
        rt::local!(scope, PipelineRunScope);
        PipelineRunScope::ctor(scope, (*this).data_, EscapeAnalysisPhase::phase_name());
        let _scope = rt::guard(scope);
        let mut phase = rt::room!(EscapeAnalysisPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            EscapeAnalysisPhase::synchronization_point_name(),
        );
        EscapeAnalysisPhase::Run(&raw mut phase, (*this).data_, PipelineRunScope::zone(scope));
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    pub unsafe fn Run_GenericLoweringPhase(this: *mut Self) -> bool {
        rt::local!(scope, PipelineRunScope);
        PipelineRunScope::ctor(scope, (*this).data_, GenericLoweringPhase::phase_name());
        let _scope = rt::guard(scope);
        let mut phase = rt::room!(GenericLoweringPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            GenericLoweringPhase::synchronization_point_name(),
        );
        GenericLoweringPhase::Run(&raw mut phase, (*this).data_, PipelineRunScope::zone(scope));
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    pub unsafe fn Run_12da(this: *mut Self, args: *mut *mut Linkage) -> bool {
        rt::local!(scope, PipelineRunScope);
        PipelineRunScope::ctor(scope, (*this).data_, GraphBuilderPhase::phase_name());
        let _scope = rt::guard(scope);
        let mut phase = rt::room!(GraphBuilderPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            GraphBuilderPhase::synchronization_point_name(),
        );
        GraphBuilderPhase::Run(&raw mut phase, (*this).data_, PipelineRunScope::zone(scope), *args);
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    pub unsafe fn Run_HeapBrokerInitializationPhase(this: *mut Self) -> bool {
        rt::local!(scope, PipelineRunScope);
        PipelineRunScope::ctor(scope, (*this).data_, HeapBrokerInitializationPhase::phase_name());
        let _scope = rt::guard(scope);
        let mut phase = rt::room!(HeapBrokerInitializationPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            HeapBrokerInitializationPhase::synchronization_point_name(),
        );
        HeapBrokerInitializationPhase::Run(&raw mut phase, (*this).data_, PipelineRunScope::zone(scope));
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    pub unsafe fn Run_InliningPhase(this: *mut Self) -> bool {
        rt::local!(scope, PipelineRunScope);
        PipelineRunScope::ctor(scope, (*this).data_, InliningPhase::phase_name());
        let _scope = rt::guard(scope);
        let mut phase = rt::room!(InliningPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            InliningPhase::synchronization_point_name(),
        );
        InliningPhase::Run(&raw mut phase, (*this).data_, PipelineRunScope::zone(scope));
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    pub unsafe fn Run_JSWasmInliningPhase(this: *mut Self) -> bool {
        rt::local!(scope, PipelineRunScope);
        PipelineRunScope::ctor(scope, (*this).data_, JSWasmInliningPhase::phase_name());
        let _scope = rt::guard(scope);
        let mut phase = rt::room!(JSWasmInliningPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            JSWasmInliningPhase::synchronization_point_name(),
        );
        JSWasmInliningPhase::Run(&raw mut phase, (*this).data_, PipelineRunScope::zone(scope));
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    pub unsafe fn Run_JSWasmLoweringPhase(this: *mut Self) -> bool {
        rt::local!(scope, PipelineRunScope);
        PipelineRunScope::ctor(scope, (*this).data_, JSWasmLoweringPhase::phase_name());
        let _scope = rt::guard(scope);
        let mut phase = rt::room!(JSWasmLoweringPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            JSWasmLoweringPhase::synchronization_point_name(),
        );
        JSWasmLoweringPhase::Run(&raw mut phase, (*this).data_, PipelineRunScope::zone(scope));
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    pub unsafe fn Run_LoadEliminationPhase(this: *mut Self) -> bool {
        rt::local!(scope, PipelineRunScope);
        PipelineRunScope::ctor(scope, (*this).data_, LoadEliminationPhase::phase_name());
        let _scope = rt::guard(scope);
        let mut phase = rt::room!(LoadEliminationPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            LoadEliminationPhase::synchronization_point_name(),
        );
        LoadEliminationPhase::Run(&raw mut phase, (*this).data_, PipelineRunScope::zone(scope));
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    pub unsafe fn Run_LoopExitEliminationPhase(this: *mut Self) -> bool {
        rt::local!(scope, PipelineRunScope);
        PipelineRunScope::ctor(scope, (*this).data_, LoopExitEliminationPhase::phase_name());
        let _scope = rt::guard(scope);
        let mut phase = rt::room!(LoopExitEliminationPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            LoopExitEliminationPhase::synchronization_point_name(),
        );
        LoopExitEliminationPhase::Run(&raw mut phase, (*this).data_, PipelineRunScope::zone(scope));
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    pub unsafe fn Run_LoopPeelingPhase(this: *mut Self) -> bool {
        rt::local!(scope, PipelineRunScope);
        PipelineRunScope::ctor(scope, (*this).data_, LoopPeelingPhase::phase_name());
        let _scope = rt::guard(scope);
        let mut phase = rt::room!(LoopPeelingPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            LoopPeelingPhase::synchronization_point_name(),
        );
        LoopPeelingPhase::Run(&raw mut phase, (*this).data_, PipelineRunScope::zone(scope));
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    pub unsafe fn Run_PrintGraphPhase_i8_array_ref(this: *mut Self, args: *const [i8; 17]) -> bool {
        rt::local!(scope, PipelineRunScope);
        PipelineRunScope::ctor(scope, (*this).data_, PrintGraphPhase::phase_name());
        let _scope = rt::guard(scope);
        let mut phase = rt::room!(PrintGraphPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            PrintGraphPhase::synchronization_point_name(),
        );
        PrintGraphPhase::Run(&raw mut phase, (*this).data_, PipelineRunScope::zone(scope), args as *const i8);
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    pub unsafe fn Run_PrintGraphPhase_i8_ptr_ref(this: *mut Self, args: *mut *const i8) -> bool {
        rt::local!(scope, PipelineRunScope);
        PipelineRunScope::ctor(scope, (*this).data_, PrintGraphPhase::phase_name());
        let _scope = rt::guard(scope);
        let mut phase = rt::room!(PrintGraphPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            PrintGraphPhase::synchronization_point_name(),
        );
        PrintGraphPhase::Run(&raw mut phase, (*this).data_, PipelineRunScope::zone(scope), *args);
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    pub unsafe fn Run_e202(this: *mut Self, args: *mut *mut Linkage) -> bool {
        rt::local!(scope, PipelineRunScope);
        PipelineRunScope::ctor(scope, (*this).data_, SimplifiedLoweringPhase::phase_name());
        let _scope = rt::guard(scope);
        let mut phase = rt::room!(SimplifiedLoweringPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            SimplifiedLoweringPhase::synchronization_point_name(),
        );
        SimplifiedLoweringPhase::Run(&raw mut phase, (*this).data_, PipelineRunScope::zone(scope), *args);
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    pub unsafe fn Run_TypeAssertionsPhase(this: *mut Self) -> bool {
        rt::local!(scope, PipelineRunScope);
        PipelineRunScope::ctor(scope, (*this).data_, TypeAssertionsPhase::phase_name());
        let _scope = rt::guard(scope);
        let mut phase = rt::room!(TypeAssertionsPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            TypeAssertionsPhase::synchronization_point_name(),
        );
        TypeAssertionsPhase::Run(&raw mut phase, (*this).data_, PipelineRunScope::zone(scope));
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    pub unsafe fn Run_TypedLoweringPhase(this: *mut Self) -> bool {
        rt::local!(scope, PipelineRunScope);
        PipelineRunScope::ctor(scope, (*this).data_, TypedLoweringPhase::phase_name());
        let _scope = rt::guard(scope);
        let mut phase = rt::room!(TypedLoweringPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            TypedLoweringPhase::synchronization_point_name(),
        );
        TypedLoweringPhase::Run(&raw mut phase, (*this).data_, PipelineRunScope::zone(scope));
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    pub unsafe fn Run_TyperPhase_Typer_ptr(this: *mut Self, args: *mut *mut Typer) -> bool {
        rt::local!(scope, PipelineRunScope);
        PipelineRunScope::ctor(scope, (*this).data_, TyperPhase::phase_name());
        let _scope = rt::guard(scope);
        let mut phase = rt::room!(TyperPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            TyperPhase::synchronization_point_name(),
        );
        TyperPhase::Run(&raw mut phase, (*this).data_, PipelineRunScope::zone(scope), *args);
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    pub unsafe fn Run_VerifyGraphPhase_bool_ref(this: *mut Self, args: *mut bool) -> bool {
        rt::local!(scope, PipelineRunScope);
        PipelineRunScope::ctor(scope, (*this).data_, VerifyGraphPhase::phase_name());
        let _scope = rt::guard(scope);
        let mut phase = rt::room!(VerifyGraphPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            VerifyGraphPhase::synchronization_point_name(),
        );
        VerifyGraphPhase::Run(&raw mut phase, (*this).data_, PipelineRunScope::zone(scope), *args, false);
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    pub unsafe fn Run_6c5c(this: *mut Self, args: *mut *const WasmModule, args_2: *mut *mut JSGraph) -> bool {
        rt::local!(scope, PipelineRunScope);
        PipelineRunScope::ctor(scope, (*this).data_, WasmGCOptimizationPhase::phase_name());
        let _scope = rt::guard(scope);
        let mut phase = rt::room!(WasmGCOptimizationPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            WasmGCOptimizationPhase::synchronization_point_name(),
        );
        WasmGCOptimizationPhase::Run(
            &raw mut phase,
            (*this).data_,
            PipelineRunScope::zone(scope),
            *args,
            *args_2 as *mut MachineGraph,
        );
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    pub unsafe fn Run_ca7b(
        this: *mut Self,
        args: *mut MachineOperatorReducer_SignallingNanPropagation,
        args_2: *mut WasmDetectedFeatures,
    ) -> bool {
        rt::local!(scope, PipelineRunScope);
        PipelineRunScope::ctor(scope, (*this).data_, WasmOptimizationPhase::phase_name());
        let _scope = rt::guard(scope);
        let mut phase = rt::room!(WasmOptimizationPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            WasmOptimizationPhase::synchronization_point_name(),
        );
        WasmOptimizationPhase::Run(&raw mut phase, (*this).data_, PipelineRunScope::zone(scope), *args, *args_2);
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    pub unsafe fn Run_WasmTypingPhase_i32(this: *mut Self, args: *mut i32) -> bool {
        rt::local!(scope, PipelineRunScope);
        PipelineRunScope::ctor(scope, (*this).data_, WasmTypingPhase::phase_name());
        let _scope = rt::guard(scope);
        let mut phase = rt::room!(WasmTypingPhase);
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            WasmTypingPhase::synchronization_point_name(),
        );
        WasmTypingPhase::Run(&raw mut phase, (*this).data_, PipelineRunScope::zone(scope), *args as u32);
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuilderPhase {
    pub _empty: u8,
}

impl GraphBuilderPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFBytecodeGraphBuilder".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurbofanBytecodeGraphBuilder".as_ptr(),
            __size_: 28,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone, linkage: *mut Linkage) {
        let mut flags = Flags::<u8, u8>::base_new_c7c33();
        if OptimizedCompilationInfo::analyze_environment_liveness(TFPipelineData::info(data)) {
            Flags::<u8, u8>::base_op_or_assign_T_c7051(
                &raw mut flags,
                bytecode_graph_builder_flag::kAnalyzeEnvironmentLiveness,
            );
        }
        if OptimizedCompilationInfo::bailout_on_uninitialized(TFPipelineData::info(data)) {
            Flags::<u8, u8>::base_op_or_assign_T_c7051(
                &raw mut flags,
                bytecode_graph_builder_flag::kBailoutOnUninitialized,
            );
        }
        let broker = TFPipelineData::broker(data);
        rt::local!(scope, UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(scope, broker, true);
        let _scope = rt::guard(scope);
        let sfi_ref =
            MakeRef_SharedFunctionInfo(broker, OptimizedCompilationInfo::shared_info(TFPipelineData::info(data)));
        let feedback_cell_ref = MakeRef_FeedbackCell_Tagged_FeedbackCell(
            broker,
            JSFunction::raw_feedback_cell(
                OptimizedCompilationInfo::closure(TFPipelineData::info(data))
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
            ),
        );
        let bytecode =
            MakeRef_BytecodeArray(broker, OptimizedCompilationInfo::bytecode_array(TFPipelineData::info(data)));
        let frequency = CallFrequency::new_f32(1.0);
        BuildGraphFromBytecode(
            broker,
            temp_zone,
            sfi_ref,
            bytecode,
            feedback_cell_ref,
            OptimizedCompilationInfo::osr_offset(TFPipelineData::info(data)),
            TFPipelineData::jsgraph(data),
            &raw const frequency,
            TFPipelineData::source_positions(data),
            TFPipelineData::node_origins(data),
            SourcePosition::kNotInlined,
            OptimizedCompilationInfo::code_kind(TFPipelineData::info(data)),
            flags,
            OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
            &ObserveNodeInfo::new_ObserveNodeManager_ptr(
                TFPipelineData::observe_node_manager(data),
                OptimizedCompilationInfo::node_observer(TFPipelineData::info(data)),
            ),
        );
        // We need to be certain that the parameter count reported by our output
        // Code object matches what the code we compile expects. Otherwise, this
        // may lead to effectively signature mismatches during function calls. This
        // CHECK is a defense-in-depth measure to ensure this doesn't happen.
        let _cmp = CmpEQImpl_i32_usize(
            StartNode::new(TFGraph::start(MachineGraph::graph(TFPipelineData::jsgraph(data) as *const MachineGraph)))
                .FormalParameterCount(),
            CallDescriptor::ParameterSlotCount(Linkage::GetIncomingDescriptor(linkage)),
        );
        rt::check!(_cmp, V8_Fatal, c"StartNode(data->jsgraph()->graph()->start()).FormalParameterCount() == linkage->GetIncomingDescriptor()->ParameterSlotCount()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InliningPhase {
    pub _empty: u8,
}

impl InliningPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFInlining".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurbofanInlining".as_ptr(),
            __size_: 16,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        let info = TFPipelineData::info(data);
        rt::local!(graph_reducer, GraphReducer);
        GraphReducer::ctor(
            graph_reducer,
            temp_zone,
            TFPipelineData::graph(data),
            OptimizedCompilationInfo::tick_counter(info),
            TFPipelineData::broker(data),
            MachineGraph::Dead(TFPipelineData::jsgraph(data) as *mut MachineGraph),
            TFPipelineData::observe_node_manager(data),
        );
        let _graph_reducer = rt::guard(graph_reducer);
        rt::local!(dead_code_elimination, DeadCodeElimination);
        DeadCodeElimination::ctor(
            dead_code_elimination,
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::graph(data),
            TFPipelineData::common(data),
            temp_zone,
        );
        rt::local!(checkpoint_elimination, CheckpointElimination);
        CheckpointElimination::ctor(checkpoint_elimination, graph_reducer as *mut AdvancedReducer_Editor);
        rt::local!(common_reducer, CommonOperatorReducer);
        CommonOperatorReducer::ctor(
            common_reducer,
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::graph(data),
            TFPipelineData::broker(data),
            TFPipelineData::common(data),
            TFPipelineData::machine(data),
            temp_zone,
            branch_semantics::kJS,
        );
        let mut call_reducer_flags = Flags::<u32, u32>::base_new_T_a7beb(JSCallReducer::kNoFlags);
        if OptimizedCompilationInfo::bailout_on_uninitialized(TFPipelineData::info(data)) {
            Flags::<u32, u32>::base_op_or_assign_T_1775b(
                &raw mut call_reducer_flags,
                JSCallReducer::kBailoutOnUninitialized,
            );
        }
        if OptimizedCompilationInfo::inline_js_wasm_calls(TFPipelineData::info(data))
            && OptimizedCompilationInfo::inlining(TFPipelineData::info(data))
        {
            Flags::<u32, u32>::base_op_or_assign_T_1775b(
                &raw mut call_reducer_flags,
                JSCallReducer::kInlineJSToWasmCalls,
            );
        }
        rt::local!(call_reducer, JSCallReducer);
        JSCallReducer::ctor(
            call_reducer,
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::jsgraph(data),
            TFPipelineData::broker(data),
            temp_zone,
            call_reducer_flags,
        );
        let _call_reducer = rt::guard(call_reducer);
        let mut context_specialization = JSContextSpecialization::new(
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::jsgraph(data),
            TFPipelineData::broker(data),
            TFPipelineData::specialization_context(data),
            if OptimizedCompilationInfo::function_context_specializing(TFPipelineData::info(data)) {
                MaybeHandle::<JSFunction>::new_T_39::<JSFunction>(OptimizedCompilationInfo::closure(
                    TFPipelineData::info(data),
                ))
            } else {
                MaybeHandle::<JSFunction>::new()
            },
        );
        let mut flags = Flags::<u32, u32>::base_new_T_a7beb(JSNativeContextSpecialization::kNoFlags);
        if OptimizedCompilationInfo::bailout_on_uninitialized(TFPipelineData::info(data)) {
            Flags::<u32, u32>::base_op_or_assign_T_1775b(
                &raw mut flags,
                JSNativeContextSpecialization::kBailoutOnUninitialized,
            );
        }
        // Passing the OptimizedCompilationInfo's shared zone here as
        // JSNativeContextSpecialization allocates out-of-heap objects
        // that need to live until code generation.
        rt::local!(native_context_specialization, JSNativeContextSpecialization);
        JSNativeContextSpecialization::ctor(
            native_context_specialization,
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::jsgraph(data),
            TFPipelineData::broker(data),
            flags,
            temp_zone,
            OptimizedCompilationInfo::zone(info),
        );
        let _native_context_specialization = rt::guard(native_context_specialization);
        rt::local!(inlining, JSInliningHeuristic);
        JSInliningHeuristic::ctor(
            inlining,
            graph_reducer as *mut AdvancedReducer_Editor,
            temp_zone,
            TFPipelineData::info(data),
            TFPipelineData::jsgraph(data),
            TFPipelineData::broker(data),
            TFPipelineData::source_positions(data),
            TFPipelineData::node_origins(data),
            JSInliningHeuristic::kJSOnly,
            std::ptr::null::<NativeModule>(),
        );
        let _inlining = rt::guard(inlining);
        rt::local!(intrinsic_lowering, JSIntrinsicLowering);
        JSIntrinsicLowering::ctor(
            intrinsic_lowering,
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::jsgraph(data),
            TFPipelineData::broker(data),
        );
        AddReducer(data, graph_reducer, &raw mut (*dead_code_elimination).base.base);
        AddReducer(data, graph_reducer, &raw mut (*checkpoint_elimination).base.base);
        AddReducer(data, graph_reducer, common_reducer as *mut Reducer);
        AddReducer(data, graph_reducer, native_context_specialization as *mut Reducer);
        AddReducer(data, graph_reducer, &raw mut context_specialization.base.base);
        AddReducer(data, graph_reducer, &raw mut (*intrinsic_lowering).base.base);
        AddReducer(data, graph_reducer, call_reducer as *mut Reducer);
        if OptimizedCompilationInfo::inlining(TFPipelineData::info(data)) {
            AddReducer(data, graph_reducer, inlining as *mut Reducer);
        }
        GraphReducer::ReduceGraph(graph_reducer);
        OptimizedCompilationInfo::set_inlined_bytecode_size(
            info,
            JSInliningHeuristic::total_inlined_bytecode_size(inlining) as u32,
        );
        // Not forwarding this information to the TurboFan pipeline data here later
        // skips `JSWasmInliningPhase` if there are no JS-to-Wasm functions calls.
        if JSCallReducer::has_js_wasm_calls(call_reducer) {
            let native_module = JSCallReducer::wasm_native_module_for_inlining(call_reducer);
            TFPipelineData::set_wasm_native_module_for_inlining(data, native_module);
            // Enable source positions if not enabled yet. While JS only uses the
            // source position table for tracing, profiling, ..., wasm needs it at
            // compile time for keeping track of source locations for wasm traps.
            // Note: By not setting data->info()->set_source_positions(), even with
            // wasm inlining, source positions shouldn't be kept alive after
            // compilation is finished (if not for tracing, ...)
            if !SourcePositionTable::IsEnabled(TFPipelineData::source_positions(data)) {
                SourcePositionTable::Enable(TFPipelineData::source_positions(data));
                SourcePositionTable::AddDecorator(TFPipelineData::source_positions(data));
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWasmInliningPhase {
    pub _empty: u8,
}

impl JSWasmInliningPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFJSWasmInlining".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurbofanJSWasmInlining".as_ptr(),
            __size_: 22,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        // Unpark the LocalHeap because JSInliner::ReduceJSWasmCall dereferences
        // `internal_function` and creates a canonical persistent handle for its
        // `implicit_arg`.
        rt::local!(scope, UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(scope, TFPipelineData::broker(data), true);
        let _scope = rt::guard(scope);
        let info = TFPipelineData::info(data);
        rt::local!(graph_reducer, GraphReducer);
        GraphReducer::ctor(
            graph_reducer,
            temp_zone,
            TFPipelineData::graph(data),
            OptimizedCompilationInfo::tick_counter(info),
            TFPipelineData::broker(data),
            MachineGraph::Dead(TFPipelineData::jsgraph(data) as *mut MachineGraph),
            std::ptr::null_mut::<ObserveNodeManager>(),
        );
        let _graph_reducer = rt::guard(graph_reducer);
        rt::local!(dead_code_elimination, DeadCodeElimination);
        DeadCodeElimination::ctor(
            dead_code_elimination,
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::graph(data),
            TFPipelineData::common(data),
            temp_zone,
        );
        rt::local!(common_reducer, CommonOperatorReducer);
        CommonOperatorReducer::ctor(
            common_reducer,
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::graph(data),
            TFPipelineData::broker(data),
            TFPipelineData::common(data),
            TFPipelineData::machine(data),
            temp_zone,
            branch_semantics::kMachine,
        );
        rt::local!(inlining, JSInliningHeuristic);
        JSInliningHeuristic::ctor(
            inlining,
            graph_reducer as *mut AdvancedReducer_Editor,
            temp_zone,
            TFPipelineData::info(data),
            TFPipelineData::jsgraph(data),
            TFPipelineData::broker(data),
            TFPipelineData::source_positions(data),
            TFPipelineData::node_origins(data),
            JSInliningHeuristic::kWasmFullInlining,
            TFPipelineData::wasm_native_module_for_inlining(data),
        );
        let _inlining = rt::guard(inlining);
        AddReducer(data, graph_reducer, &raw mut (*dead_code_elimination).base.base);
        AddReducer(data, graph_reducer, common_reducer as *mut Reducer);
        AddReducer(data, graph_reducer, inlining as *mut Reducer);
        GraphReducer::ReduceGraph(graph_reducer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWasmLoweringPhase {
    pub _empty: u8,
}

impl JSWasmLoweringPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFJSWasmLowering".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurbofanJSWasmLowering".as_ptr(),
            __size_: 22,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        let info = TFPipelineData::info(data);
        rt::local!(graph_reducer, GraphReducer);
        GraphReducer::ctor(
            graph_reducer,
            temp_zone,
            TFPipelineData::graph(data),
            OptimizedCompilationInfo::tick_counter(info),
            TFPipelineData::broker(data),
            MachineGraph::Dead(TFPipelineData::jsgraph(data) as *mut MachineGraph),
            std::ptr::null_mut::<ObserveNodeManager>(),
        );
        let _graph_reducer = rt::guard(graph_reducer);
        // The Wasm trap handler is not supported in JavaScript.
        let disable_trap_handler = true;
        rt::local!(lowering, WasmGCLowering);
        WasmGCLowering::ctor(
            lowering,
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::jsgraph(data) as *mut MachineGraph,
            NativeModule::module(TFPipelineData::wasm_native_module_for_inlining(data)),
            disable_trap_handler,
            TFPipelineData::source_positions(data),
        );
        let _lowering = rt::guard(lowering);
        AddReducer(data, graph_reducer, lowering as *mut Reducer);
        GraphReducer::ReduceGraph(graph_reducer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EarlyGraphTrimmingPhase {
    pub _empty: u8,
}

impl EarlyGraphTrimmingPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFEarlyGraphTrimming".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurbofanEarlyGraphTrimming".as_ptr(),
            __size_: 26,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        rt::local!(trimmer, GraphTrimmer);
        GraphTrimmer::ctor(trimmer, temp_zone, TFPipelineData::graph(data));
        let _trimmer = rt::guard(trimmer);
        let mut roots = ZoneVector::<*mut Node>::new(temp_zone);
        JSGraph::GetCachedNodes(TFPipelineData::jsgraph(data), &raw mut roots);
        rt::local!(scope, UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(scope, TFPipelineData::broker(data), FlagValues::trace_turbo_trimming.to_bool());
        let _scope = rt::guard(scope);
        GraphTrimmer::TrimGraph_Node_ptr_ptr(
            trimmer,
            ZoneVector::<*mut Node>::begin(&raw mut roots),
            ZoneVector::<*mut Node>::end(&raw mut roots),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TyperPhase {
    pub _empty: u8,
}

impl TyperPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTyper".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurbofanTyper".as_ptr(),
            __size_: 13,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone, typer: *mut Typer) {
        let mut roots = ZoneVector::<*mut Node>::new(temp_zone);
        JSGraph::GetCachedNodes(TFPipelineData::jsgraph(data), &raw mut roots);
        // Make sure we always type True and False. Needed for escape analysis.
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut roots,
            &mut JSGraph::TrueConstant(TFPipelineData::jsgraph(data)).to_Node_ptr(),
        );
        ZoneVector::<*mut Node>::internal_push_back_T_ed28d(
            &raw mut roots,
            &mut JSGraph::FalseConstant(TFPipelineData::jsgraph(data)).to_Node_ptr(),
        );
        rt::local!(induction_vars, LoopVariableOptimizer);
        LoopVariableOptimizer::ctor(
            induction_vars,
            MachineGraph::graph(TFPipelineData::jsgraph(data) as *const MachineGraph),
            TFPipelineData::common(data),
            temp_zone,
        );
        let _induction_vars = rt::guard(induction_vars);
        if (*v8_flags.p()).turbo_loop_variable.to_bool() {
            LoopVariableOptimizer::Run(induction_vars);
        }
        // The typer inspects heap objects, so we need to unpark the local heap.
        rt::local!(scope, UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(scope, TFPipelineData::broker(data), true);
        let _scope = rt::guard(scope);
        Typer::Run_ZoneVector_Node_ptr_ref(typer, &raw const roots, induction_vars);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapBrokerInitializationPhase {
    pub _empty: u8,
}

impl HeapBrokerInitializationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFHeapBrokerInitialization".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurbofanHeapBrokerInitialization".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        JSHeapBroker::AttachCompilationInfo_OptimizedCompilationInfo(
            TFPipelineData::broker(data),
            TFPipelineData::info(data),
        );
        JSHeapBroker::InitializeAndStartSerializing(TFPipelineData::broker(data), TFPipelineData::native_context(data));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedLoweringPhase {
    pub _empty: u8,
}

impl TypedLoweringPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTypedLowering".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurbofanTypedLowering".as_ptr(),
            __size_: 21,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        rt::local!(graph_reducer, GraphReducer);
        GraphReducer::ctor(
            graph_reducer,
            temp_zone,
            TFPipelineData::graph(data),
            OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
            TFPipelineData::broker(data),
            MachineGraph::Dead(TFPipelineData::jsgraph(data) as *mut MachineGraph),
            TFPipelineData::observe_node_manager(data),
        );
        let _graph_reducer = rt::guard(graph_reducer);
        rt::local!(dead_code_elimination, DeadCodeElimination);
        DeadCodeElimination::ctor(
            dead_code_elimination,
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::graph(data),
            TFPipelineData::common(data),
            temp_zone,
        );
        let mut create_lowering = JSCreateLowering::new(
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::jsgraph(data),
            TFPipelineData::broker(data),
            temp_zone,
        );
        rt::local!(typed_lowering, JSTypedLowering);
        JSTypedLowering::ctor(
            typed_lowering,
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::jsgraph(data),
            TFPipelineData::broker(data),
            temp_zone,
        );
        rt::local!(constant_folding_reducer, ConstantFoldingReducer);
        ConstantFoldingReducer::ctor(
            constant_folding_reducer,
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::jsgraph(data),
            TFPipelineData::broker(data),
        );
        let _constant_folding_reducer = rt::guard(constant_folding_reducer);
        rt::local!(typed_optimization, TypedOptimization);
        TypedOptimization::ctor(
            typed_optimization,
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::dependencies(data),
            TFPipelineData::jsgraph(data),
            TFPipelineData::broker(data),
        );
        let _typed_optimization = rt::guard(typed_optimization);
        rt::local!(simple_reducer, SimplifiedOperatorReducer);
        SimplifiedOperatorReducer::ctor(
            simple_reducer,
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::jsgraph(data),
            TFPipelineData::broker(data),
            branch_semantics::kJS,
        );
        let _simple_reducer = rt::guard(simple_reducer);
        rt::local!(checkpoint_elimination, CheckpointElimination);
        CheckpointElimination::ctor(checkpoint_elimination, graph_reducer as *mut AdvancedReducer_Editor);
        rt::local!(common_reducer, CommonOperatorReducer);
        CommonOperatorReducer::ctor(
            common_reducer,
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::graph(data),
            TFPipelineData::broker(data),
            TFPipelineData::common(data),
            TFPipelineData::machine(data),
            temp_zone,
            branch_semantics::kJS,
        );
        AddReducer(data, graph_reducer, &raw mut (*dead_code_elimination).base.base);
        AddReducer(data, graph_reducer, &raw mut create_lowering.base.base);
        AddReducer(data, graph_reducer, &raw mut (*constant_folding_reducer).base.base);
        AddReducer(data, graph_reducer, &raw mut (*typed_lowering).base.base);
        AddReducer(data, graph_reducer, &raw mut (*typed_optimization).base.base);
        AddReducer(data, graph_reducer, &raw mut (*simple_reducer).base.base);
        AddReducer(data, graph_reducer, &raw mut (*checkpoint_elimination).base.base);
        AddReducer(data, graph_reducer, common_reducer as *mut Reducer);
        // ConstantFoldingReducer, JSCreateLowering, JSTypedLowering, and
        // TypedOptimization access the heap.
        rt::local!(scope, UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(scope, TFPipelineData::broker(data), true);
        let _scope = rt::guard(scope);
        GraphReducer::ReduceGraph(graph_reducer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EscapeAnalysisPhase {
    pub _empty: u8,
}

impl EscapeAnalysisPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFEscapeAnalysis".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurbofanEscapeAnalysis".as_ptr(),
            __size_: 22,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        rt::local!(escape_analysis, EscapeAnalysis);
        EscapeAnalysis::ctor(
            escape_analysis,
            TFPipelineData::jsgraph(data),
            OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
            temp_zone,
        );
        let _escape_analysis = rt::guard(escape_analysis);
        EffectGraphReducer::ReduceGraph(escape_analysis as *mut EffectGraphReducer);
        rt::local!(reducer, GraphReducer);
        GraphReducer::ctor(
            reducer,
            temp_zone,
            TFPipelineData::graph(data),
            OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
            TFPipelineData::broker(data),
            MachineGraph::Dead(TFPipelineData::jsgraph(data) as *mut MachineGraph),
            TFPipelineData::observe_node_manager(data),
        );
        let _reducer = rt::guard(reducer);
        rt::local!(escape_reducer, EscapeAnalysisReducer);
        EscapeAnalysisReducer::ctor(
            escape_reducer,
            reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::jsgraph(data),
            TFPipelineData::broker(data),
            EscapeAnalysis::analysis_result(escape_analysis),
            temp_zone,
        );
        let _escape_reducer = rt::guard(escape_reducer);
        AddReducer(data, reducer, escape_reducer as *mut Reducer);
        // EscapeAnalysisReducer accesses the heap.
        rt::local!(scope, UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(scope, TFPipelineData::broker(data), true);
        let _scope = rt::guard(scope);
        GraphReducer::ReduceGraph(reducer);
        // TODO(turbofan): Turn this into a debug mode check once we have
        // confidence.
        EscapeAnalysisReducer::VerifyReplacement(escape_reducer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeAssertionsPhase {
    pub _empty: u8,
}

impl TypeAssertionsPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFTypeAssertions".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurbofanTypeAssertions".as_ptr(),
            __size_: 22,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        let schedule = Scheduler::ComputeSchedule(
            temp_zone,
            TFPipelineData::graph(data),
            Flags::<u32, u32>::base_new_T_a7beb(Scheduler::kTempSchedule),
            OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
            TFPipelineData::profile_data(data),
        );
        AddTypeAssertions(TFPipelineData::jsgraph(data), schedule, temp_zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedLoweringPhase {
    pub _empty: u8,
}

impl SimplifiedLoweringPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFSimplifiedLowering".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurbofanSimplifiedLowering".as_ptr(),
            __size_: 26,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone, linkage: *mut Linkage) {
        rt::local!(lowering, SimplifiedLowering);
        SimplifiedLowering::ctor(
            lowering,
            TFPipelineData::jsgraph(data),
            TFPipelineData::broker(data),
            temp_zone,
            TFPipelineData::source_positions(data),
            TFPipelineData::node_origins(data),
            OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
            linkage,
            TFPipelineData::info(data),
            TFPipelineData::observe_node_manager(data),
        );
        // RepresentationChanger accesses the heap.
        rt::local!(scope, UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(scope, TFPipelineData::broker(data), true);
        let _scope = rt::guard(scope);
        SimplifiedLowering::LowerAllNodes(lowering);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingPhase {
    pub _empty: u8,
}

impl LoopPeelingPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFLoopPeeling".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurbofanLoopPeeling".as_ptr(),
            __size_: 19,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        rt::local!(trimmer, GraphTrimmer);
        GraphTrimmer::ctor(trimmer, temp_zone, TFPipelineData::graph(data));
        let _trimmer = rt::guard(trimmer);
        let mut roots = ZoneVector::<*mut Node>::new(temp_zone);
        JSGraph::GetCachedNodes(TFPipelineData::jsgraph(data), &raw mut roots);
        {
            rt::local!(scope, UnparkedScopeIfNeeded);
            UnparkedScopeIfNeeded::ctor(
                scope,
                TFPipelineData::broker(data),
                FlagValues::trace_turbo_trimming.to_bool(),
            );
            let _scope = rt::guard(scope);
            GraphTrimmer::TrimGraph_Node_ptr_ptr(
                trimmer,
                ZoneVector::<*mut Node>::begin(&raw mut roots),
                ZoneVector::<*mut Node>::end(&raw mut roots),
            );
        }
        let loop_tree = LoopFinder::BuildLoopTree(
            MachineGraph::graph(TFPipelineData::jsgraph(data) as *const MachineGraph),
            OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
            temp_zone,
        );
        // We call the typer inside of PeelInnerLoopsOfTree which inspects heap
        // objects, so we need to unpark the local heap.
        rt::local!(scope, UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(scope, TFPipelineData::broker(data), true);
        let _scope_2 = rt::guard(scope);
        LoopPeeler::PeelInnerLoopsOfTree(&mut LoopPeeler::new(
            TFPipelineData::graph(data),
            TFPipelineData::common(data),
            loop_tree,
            temp_zone,
            TFPipelineData::source_positions(data),
            TFPipelineData::node_origins(data),
        ));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopExitEliminationPhase {
    pub _empty: u8,
}

impl LoopExitEliminationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFLoopExitElimination".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurbofanLoopExitElimination".as_ptr(),
            __size_: 27,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        LoopPeeler::EliminateLoopExits(TFPipelineData::graph(data), temp_zone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenericLoweringPhase {
    pub _empty: u8,
}

impl GenericLoweringPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFGenericLowering".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurbofanGenericLowering".as_ptr(),
            __size_: 23,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        rt::local!(graph_reducer, GraphReducer);
        GraphReducer::ctor(
            graph_reducer,
            temp_zone,
            TFPipelineData::graph(data),
            OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
            TFPipelineData::broker(data),
            MachineGraph::Dead(TFPipelineData::jsgraph(data) as *mut MachineGraph),
            TFPipelineData::observe_node_manager(data),
        );
        let _graph_reducer = rt::guard(graph_reducer);
        rt::local!(generic_lowering, JSGenericLowering);
        JSGenericLowering::ctor(
            generic_lowering,
            TFPipelineData::jsgraph(data),
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::broker(data),
        );
        let _generic_lowering = rt::guard(generic_lowering);
        AddReducer(data, graph_reducer, &raw mut (*generic_lowering).base.base);
        // JSGEnericLowering accesses the heap due to ObjectRef's type checks.
        rt::local!(scope, UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(scope, TFPipelineData::broker(data), true);
        let _scope = rt::guard(scope);
        GraphReducer::ReduceGraph(graph_reducer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EarlyOptimizationPhase {
    pub _empty: u8,
}

impl EarlyOptimizationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFEarlyOptimization".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurbofanEarlyOptimization".as_ptr(),
            __size_: 25,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        rt::local!(graph_reducer, GraphReducer);
        GraphReducer::ctor(
            graph_reducer,
            temp_zone,
            TFPipelineData::graph(data),
            OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
            TFPipelineData::broker(data),
            MachineGraph::Dead(TFPipelineData::jsgraph(data) as *mut MachineGraph),
            TFPipelineData::observe_node_manager(data),
        );
        let _graph_reducer = rt::guard(graph_reducer);
        rt::local!(dead_code_elimination, DeadCodeElimination);
        DeadCodeElimination::ctor(
            dead_code_elimination,
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::graph(data),
            TFPipelineData::common(data),
            temp_zone,
        );
        rt::local!(simple_reducer, SimplifiedOperatorReducer);
        SimplifiedOperatorReducer::ctor(
            simple_reducer,
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::jsgraph(data),
            TFPipelineData::broker(data),
            branch_semantics::kMachine,
        );
        let _simple_reducer = rt::guard(simple_reducer);
        rt::local!(redundancy_elimination, RedundancyElimination);
        RedundancyElimination::ctor(
            redundancy_elimination,
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::jsgraph(data),
            temp_zone,
        );
        let _redundancy_elimination = rt::guard(redundancy_elimination);
        rt::local!(value_numbering, ValueNumberingReducer);
        ValueNumberingReducer::ctor(value_numbering, temp_zone, TFGraph::zone(TFPipelineData::graph(data)));
        let _value_numbering = rt::guard(value_numbering);
        rt::local!(machine_reducer, MachineOperatorReducer);
        MachineOperatorReducer::ctor(
            machine_reducer,
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::jsgraph(data) as *mut MachineGraph,
            MachineOperatorReducer::kPropagateSignallingNan,
        );
        let _machine_reducer = rt::guard(machine_reducer);
        rt::local!(common_reducer, CommonOperatorReducer);
        CommonOperatorReducer::ctor(
            common_reducer,
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::graph(data),
            TFPipelineData::broker(data),
            TFPipelineData::common(data),
            TFPipelineData::machine(data),
            temp_zone,
            branch_semantics::kMachine,
        );
        AddReducer(data, graph_reducer, &raw mut (*dead_code_elimination).base.base);
        AddReducer(data, graph_reducer, &raw mut (*simple_reducer).base.base);
        AddReducer(data, graph_reducer, &raw mut (*redundancy_elimination).base.base);
        AddReducer(data, graph_reducer, &raw mut (*machine_reducer).base.base);
        AddReducer(data, graph_reducer, common_reducer as *mut Reducer);
        AddReducer(data, graph_reducer, value_numbering as *mut Reducer);
        GraphReducer::ReduceGraph(graph_reducer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadEliminationPhase {
    pub _empty: u8,
}

impl LoadEliminationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFLoadElimination".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurbofanLoadElimination".as_ptr(),
            __size_: 23,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        rt::local!(graph_reducer, GraphReducer);
        GraphReducer::ctor(
            graph_reducer,
            temp_zone,
            TFPipelineData::graph(data),
            OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
            TFPipelineData::broker(data),
            MachineGraph::Dead(TFPipelineData::jsgraph(data) as *mut MachineGraph),
            TFPipelineData::observe_node_manager(data),
        );
        let _graph_reducer = rt::guard(graph_reducer);
        rt::local!(branch_condition_elimination, BranchElimination);
        BranchElimination::ctor(
            branch_condition_elimination,
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::jsgraph(data),
            temp_zone,
            BranchElimination::kEARLY,
        );
        let _branch_condition_elimination = rt::guard(branch_condition_elimination);
        rt::local!(dead_code_elimination, DeadCodeElimination);
        DeadCodeElimination::ctor(
            dead_code_elimination,
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::graph(data),
            TFPipelineData::common(data),
            temp_zone,
        );
        rt::local!(redundancy_elimination, RedundancyElimination);
        RedundancyElimination::ctor(
            redundancy_elimination,
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::jsgraph(data),
            temp_zone,
        );
        let _redundancy_elimination = rt::guard(redundancy_elimination);
        let mut load_elimination = LoadElimination::new(
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::broker(data),
            TFPipelineData::jsgraph(data),
            temp_zone,
        );
        let _load_elimination = rt::guard(&raw mut load_elimination);
        rt::local!(checkpoint_elimination, CheckpointElimination);
        CheckpointElimination::ctor(checkpoint_elimination, graph_reducer as *mut AdvancedReducer_Editor);
        rt::local!(value_numbering, ValueNumberingReducer);
        ValueNumberingReducer::ctor(value_numbering, temp_zone, TFGraph::zone(TFPipelineData::graph(data)));
        let _value_numbering = rt::guard(value_numbering);
        rt::local!(common_reducer, CommonOperatorReducer);
        CommonOperatorReducer::ctor(
            common_reducer,
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::graph(data),
            TFPipelineData::broker(data),
            TFPipelineData::common(data),
            TFPipelineData::machine(data),
            temp_zone,
            branch_semantics::kJS,
        );
        rt::local!(typed_optimization, TypedOptimization);
        TypedOptimization::ctor(
            typed_optimization,
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::dependencies(data),
            TFPipelineData::jsgraph(data),
            TFPipelineData::broker(data),
        );
        let _typed_optimization = rt::guard(typed_optimization);
        rt::local!(constant_folding_reducer, ConstantFoldingReducer);
        ConstantFoldingReducer::ctor(
            constant_folding_reducer,
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::jsgraph(data),
            TFPipelineData::broker(data),
        );
        let _constant_folding_reducer = rt::guard(constant_folding_reducer);
        rt::local!(type_narrowing_reducer, TypeNarrowingReducer);
        TypeNarrowingReducer::ctor(
            type_narrowing_reducer,
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::jsgraph(data),
            TFPipelineData::broker(data),
        );
        let _type_narrowing_reducer = rt::guard(type_narrowing_reducer);
        AddReducer(data, graph_reducer, branch_condition_elimination as *mut Reducer);
        AddReducer(data, graph_reducer, &raw mut (*dead_code_elimination).base.base);
        AddReducer(data, graph_reducer, &raw mut (*redundancy_elimination).base.base);
        AddReducer(data, graph_reducer, &raw mut load_elimination.base.base);
        AddReducer(data, graph_reducer, type_narrowing_reducer as *mut Reducer);
        AddReducer(data, graph_reducer, &raw mut (*constant_folding_reducer).base.base);
        AddReducer(data, graph_reducer, &raw mut (*typed_optimization).base.base);
        AddReducer(data, graph_reducer, &raw mut (*checkpoint_elimination).base.base);
        AddReducer(data, graph_reducer, common_reducer as *mut Reducer);
        AddReducer(data, graph_reducer, value_numbering as *mut Reducer);
        // ConstantFoldingReducer and TypedOptimization access the heap.
        rt::local!(scope, UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(scope, TFPipelineData::broker(data), true);
        let _scope = rt::guard(scope);
        GraphReducer::ReduceGraph(graph_reducer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTypingPhase {
    pub _empty: u8,
}

impl WasmTypingPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFWasmTyping".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurbofanWasmTyping".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone, function_index: u32) {
        let mcgraph: *mut MachineGraph = if !TFPipelineData::mcgraph(data).is_null() {
            TFPipelineData::mcgraph(data)
        } else {
            TFPipelineData::jsgraph(data) as *mut MachineGraph
        };
        rt::local!(graph_reducer, GraphReducer);
        GraphReducer::ctor(
            graph_reducer,
            temp_zone,
            TFPipelineData::graph(data),
            OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
            TFPipelineData::broker(data),
            MachineGraph::Dead(TFPipelineData::jsgraph(data) as *mut MachineGraph),
            TFPipelineData::observe_node_manager(data),
        );
        let _graph_reducer = rt::guard(graph_reducer);
        rt::local!(typer, WasmTyper);
        WasmTyper::ctor(typer, graph_reducer as *mut AdvancedReducer_Editor, mcgraph, function_index);
        AddReducer(data, graph_reducer, &raw mut (*typer).base.base);
        GraphReducer::ReduceGraph(graph_reducer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGCOptimizationPhase {
    pub _empty: u8,
}

impl WasmGCOptimizationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFWasmGCOptimization".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurbofanWasmGCOptimization".as_ptr(),
            __size_: 26,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(
        this: *mut Self,
        data: *mut TFPipelineData,
        temp_zone: *mut Zone,
        module: *const WasmModule,
        mcgraph: *mut MachineGraph,
    ) {
        rt::local!(graph_reducer, GraphReducer);
        GraphReducer::ctor(
            graph_reducer,
            temp_zone,
            TFPipelineData::graph(data),
            OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
            TFPipelineData::broker(data),
            MachineGraph::Dead(TFPipelineData::jsgraph(data) as *mut MachineGraph),
            TFPipelineData::observe_node_manager(data),
        );
        let _graph_reducer = rt::guard(graph_reducer);
        rt::local!(load_elimination, WasmLoadElimination);
        WasmLoadElimination::ctor(
            load_elimination,
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::jsgraph(data),
            temp_zone,
        );
        let _load_elimination = rt::guard(load_elimination);
        rt::local!(wasm_gc, WasmGCOperatorReducer);
        WasmGCOperatorReducer::ctor(
            wasm_gc,
            graph_reducer as *mut AdvancedReducer_Editor,
            temp_zone,
            mcgraph,
            module,
            TFPipelineData::source_positions(data),
        );
        let _wasm_gc = rt::guard(wasm_gc);
        rt::local!(dead_code_elimination, DeadCodeElimination);
        DeadCodeElimination::ctor(
            dead_code_elimination,
            graph_reducer as *mut AdvancedReducer_Editor,
            TFPipelineData::graph(data),
            TFPipelineData::common(data),
            temp_zone,
        );
        AddReducer(data, graph_reducer, load_elimination as *mut Reducer);
        AddReducer(data, graph_reducer, wasm_gc as *mut Reducer);
        AddReducer(data, graph_reducer, &raw mut (*dead_code_elimination).base.base);
        GraphReducer::ReduceGraph(graph_reducer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmOptimizationPhase {
    pub _empty: u8,
}

impl WasmOptimizationPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFWasmOptimization".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurbofanWasmOptimization".as_ptr(),
            __size_: 24,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(
        this: *mut Self,
        data: *mut TFPipelineData,
        temp_zone: *mut Zone,
        signalling_nan_propagation: MachineOperatorReducer_SignallingNanPropagation,
        detected_features: WasmDetectedFeatures,
    ) {
        // Run optimizations in two rounds: First one around load elimination and
        // then one around branch elimination. This is because those two
        // optimizations sometimes display quadratic complexity when run together.
        // We only need load elimination for managed objects.
        if detected_features.has_gc() {
            rt::local!(graph_reducer, GraphReducer);
            GraphReducer::ctor(
                graph_reducer,
                temp_zone,
                TFPipelineData::graph(data),
                OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
                TFPipelineData::broker(data),
                MachineGraph::Dead(TFPipelineData::jsgraph(data) as *mut MachineGraph),
                TFPipelineData::observe_node_manager(data),
            );
            let _graph_reducer = rt::guard(graph_reducer);
            rt::local!(machine_reducer, MachineOperatorReducer);
            MachineOperatorReducer::ctor(
                machine_reducer,
                graph_reducer as *mut AdvancedReducer_Editor,
                TFPipelineData::jsgraph(data) as *mut MachineGraph,
                signalling_nan_propagation,
            );
            let _machine_reducer = rt::guard(machine_reducer);
            rt::local!(dead_code_elimination, DeadCodeElimination);
            DeadCodeElimination::ctor(
                dead_code_elimination,
                graph_reducer as *mut AdvancedReducer_Editor,
                TFPipelineData::graph(data),
                TFPipelineData::common(data),
                temp_zone,
            );
            rt::local!(common_reducer, CommonOperatorReducer);
            CommonOperatorReducer::ctor(
                common_reducer,
                graph_reducer as *mut AdvancedReducer_Editor,
                TFPipelineData::graph(data),
                TFPipelineData::broker(data),
                TFPipelineData::common(data),
                TFPipelineData::machine(data),
                temp_zone,
                branch_semantics::kMachine,
            );
            rt::local!(value_numbering, ValueNumberingReducer);
            ValueNumberingReducer::ctor(value_numbering, temp_zone, TFGraph::zone(TFPipelineData::graph(data)));
            let _value_numbering = rt::guard(value_numbering);
            rt::local!(load_elimination, CsaLoadElimination);
            CsaLoadElimination::ctor(
                load_elimination,
                graph_reducer as *mut AdvancedReducer_Editor,
                TFPipelineData::jsgraph(data),
                temp_zone,
            );
            let _load_elimination = rt::guard(load_elimination);
            let mut escape =
                WasmEscapeAnalysis::new(graph_reducer as *mut AdvancedReducer_Editor, TFPipelineData::mcgraph(data));
            AddReducer(data, graph_reducer, &raw mut (*machine_reducer).base.base);
            AddReducer(data, graph_reducer, &raw mut (*dead_code_elimination).base.base);
            AddReducer(data, graph_reducer, common_reducer as *mut Reducer);
            AddReducer(data, graph_reducer, value_numbering as *mut Reducer);
            AddReducer(data, graph_reducer, load_elimination as *mut Reducer);
            AddReducer(data, graph_reducer, &raw mut escape.base.base);
            GraphReducer::ReduceGraph(graph_reducer);
        }
        {
            rt::local!(graph_reducer, GraphReducer);
            GraphReducer::ctor(
                graph_reducer,
                temp_zone,
                TFPipelineData::graph(data),
                OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
                TFPipelineData::broker(data),
                MachineGraph::Dead(TFPipelineData::jsgraph(data) as *mut MachineGraph),
                TFPipelineData::observe_node_manager(data),
            );
            let _graph_reducer_2 = rt::guard(graph_reducer);
            rt::local!(machine_reducer, MachineOperatorReducer);
            MachineOperatorReducer::ctor(
                machine_reducer,
                graph_reducer as *mut AdvancedReducer_Editor,
                TFPipelineData::jsgraph(data) as *mut MachineGraph,
                signalling_nan_propagation,
            );
            let _machine_reducer_2 = rt::guard(machine_reducer);
            rt::local!(dead_code_elimination, DeadCodeElimination);
            DeadCodeElimination::ctor(
                dead_code_elimination,
                graph_reducer as *mut AdvancedReducer_Editor,
                TFPipelineData::graph(data),
                TFPipelineData::common(data),
                temp_zone,
            );
            rt::local!(common_reducer, CommonOperatorReducer);
            CommonOperatorReducer::ctor(
                common_reducer,
                graph_reducer as *mut AdvancedReducer_Editor,
                TFPipelineData::graph(data),
                TFPipelineData::broker(data),
                TFPipelineData::common(data),
                TFPipelineData::machine(data),
                temp_zone,
                branch_semantics::kMachine,
            );
            rt::local!(value_numbering, ValueNumberingReducer);
            ValueNumberingReducer::ctor(value_numbering, temp_zone, TFGraph::zone(TFPipelineData::graph(data)));
            let _value_numbering_2 = rt::guard(value_numbering);
            rt::local!(branch_condition_elimination, BranchElimination);
            BranchElimination::ctor(
                branch_condition_elimination,
                graph_reducer as *mut AdvancedReducer_Editor,
                TFPipelineData::jsgraph(data),
                temp_zone,
                BranchElimination::kLATE,
            );
            let _branch_condition_elimination = rt::guard(branch_condition_elimination);
            AddReducer(data, graph_reducer, &raw mut (*machine_reducer).base.base);
            AddReducer(data, graph_reducer, &raw mut (*dead_code_elimination).base.base);
            AddReducer(data, graph_reducer, common_reducer as *mut Reducer);
            AddReducer(data, graph_reducer, value_numbering as *mut Reducer);
            AddReducer(data, graph_reducer, branch_condition_elimination as *mut Reducer);
            GraphReducer::ReduceGraph(graph_reducer);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComputeSchedulePhase {
    pub _empty: u8,
}

impl ComputeSchedulePhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFScheduling".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurbofanScheduling".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone) {
        let schedule = Scheduler::ComputeSchedule(
            temp_zone,
            TFPipelineData::graph(data),
            Flags::<u32, u32>::base_new_T_a7beb(if OptimizedCompilationInfo::splitting(TFPipelineData::info(data)) {
                Scheduler::kSplitNodes
            } else {
                Scheduler::kNoFlags
            }),
            OptimizedCompilationInfo::tick_counter(TFPipelineData::info(data)),
            TFPipelineData::profile_data(data),
        );
        TFPipelineData::set_schedule(data, schedule);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintGraphPhase {
    pub _empty: u8,
}

impl PrintGraphPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFPrintGraph".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurbofanPrintGraph".as_ptr(),
            __size_: 18,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self, data: *mut TFPipelineData, temp_zone: *mut Zone, phase: *const i8) {
        let info = TFPipelineData::info(data);
        let graph = TFPipelineData::graph(data);
        if OptimizedCompilationInfo::trace_turbo_json(info) {
            // Print JSON.
            rt::local!(scope, UnparkedScopeIfNeeded);
            UnparkedScopeIfNeeded::ctor(scope, TFPipelineData::broker(data), true);
            let _scope = rt::guard(scope);
            rt::local!(json_of, TurboJsonFile);
            TurboJsonFile::ctor(json_of, info, ios_base::app);
            let _json_of = rt::guard(json_of);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_GraphAsJSON_ref(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c"{\"name\":\"".as_ptr()),
                            phase,
                        ),
                        c"\",\"type\":\"graph\",\"data\":".as_ptr(),
                    ),
                    &AsJSON_TFGraph_ref(
                        graph,
                        TFPipelineData::source_positions(data),
                        TFPipelineData::node_origins(data),
                    ),
                ),
                c"},\n".as_ptr(),
            );
        }
        if OptimizedCompilationInfo::trace_turbo_scheduled(info) {
            let mut schedule = TFPipelineData::schedule(data);
            if schedule.is_null() {
                schedule = Scheduler::ComputeSchedule(
                    temp_zone,
                    TFPipelineData::graph(data),
                    Flags::<u32, u32>::base_new_T_a7beb(Scheduler::kNoFlags),
                    OptimizedCompilationInfo::tick_counter(info),
                    TFPipelineData::profile_data(data),
                );
            }
            rt::local!(scope, UnparkedScopeIfNeeded);
            UnparkedScopeIfNeeded::ctor(scope, TFPipelineData::broker(data), true);
            let _scope_2 = rt::guard(scope);
            rt::local!(tracing_scope, CodeTracer_StreamScope);
            CodeTracer_StreamScope::ctor(tracing_scope, TFPipelineData::GetCodeTracer(data));
            let _tracing_scope = rt::guard(tracing_scope);
            op_shl_AsScheduledGraph_ref(
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                CodeTracer_StreamScope::stream(tracing_scope),
                                c"----- Graph after ".as_ptr(),
                            ),
                            phase,
                        ),
                        c" ----- ".as_ptr(),
                    ),
                    Some(endl_i8_char_traits_i8),
                ),
                &AsScheduledGraph::new(schedule),
            );
        } else if OptimizedCompilationInfo::trace_turbo_graph(info) {
            // Simple textual RPO.
            rt::local!(scope, UnparkedScopeIfNeeded);
            UnparkedScopeIfNeeded::ctor(scope, TFPipelineData::broker(data), true);
            let _scope_3 = rt::guard(scope);
            rt::local!(tracing_scope, CodeTracer_StreamScope);
            CodeTracer_StreamScope::ctor(tracing_scope, TFPipelineData::GetCodeTracer(data));
            let _tracing_scope_2 = rt::guard(tracing_scope);
            op_shl_AsRPO_ref(
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                CodeTracer_StreamScope::stream(tracing_scope),
                                c"----- Graph after ".as_ptr(),
                            ),
                            phase,
                        ),
                        c" ----- ".as_ptr(),
                    ),
                    Some(endl_i8_char_traits_i8),
                ),
                &AsRPO::new(graph),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VerifyGraphPhase {
    pub _empty: u8,
}

impl VerifyGraphPhase {
    #[inline]
    pub unsafe fn phase_name() -> *const i8 { c"V8.TFVerifyGraph".as_ptr() }

    #[inline]
    pub unsafe fn synchronization_point_name() -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"TurbofanVerifyGraph".as_ptr(),
            __size_: 19,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Run(
        this: *mut Self,
        data: *mut TFPipelineData,
        temp_zone: *mut Zone,
        untyped: bool,
        values_only: bool,
    ) {
        let code_type: Verifier_CodeType = match OptimizedCompilationInfo::code_kind(TFPipelineData::info(data)) {
            code_kind::WASM_FUNCTION
            | code_kind::WASM_TO_CAPI_FUNCTION
            | code_kind::WASM_TO_JS_FUNCTION
            | code_kind::JS_TO_WASM_FUNCTION
            | code_kind::C_WASM_ENTRY => Verifier::kWasm,
            _ => Verifier::kDefault,
        };
        Verifier::Run(
            TFPipelineData::graph(data),
            if !untyped { Verifier::TYPED } else { Verifier::UNTYPED },
            if values_only { Verifier::kValuesOnly } else { Verifier::kAll },
            code_type,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTurboshaftWrapperCompilationJob {
    pub base: TurboshaftCompilationJob,
    pub zone_: Zone,
    pub debug_name_: unique_ptr_i8_array,
    pub info_: OptimizedCompilationInfo,
    pub sig_: *const CanonicalSig,
    pub wrapper_info_: WrapperCompilationInfo,
    /// Incoming call descriptor.
    pub call_descriptor_: *mut CallDescriptor,
    pub zone_stats_: ZoneStats,
    pub turboshaft_data_: PipelineData,
    pub data_: TFPipelineData,
    pub pipeline_: PipelineImpl,
    pub pipeline_statistics_: unique_ptr_TurbofanPipelineStatistics,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmTurboshaftWrapperCompilationJob_vtable {
    pub destroy: unsafe fn(*mut WasmTurboshaftWrapperCompilationJob),
    pub delete: unsafe fn(*mut WasmTurboshaftWrapperCompilationJob),
    pub PrepareJobImpl: unsafe fn(*mut WasmTurboshaftWrapperCompilationJob, *mut Isolate) -> CompilationJob_Status,
    pub ExecuteJobImpl: unsafe fn(
        *mut WasmTurboshaftWrapperCompilationJob,
        *mut RuntimeCallStats,
        *mut LocalIsolate,
    ) -> CompilationJob_Status,
    pub FinalizeJobImpl: unsafe fn(*mut WasmTurboshaftWrapperCompilationJob, *mut Isolate) -> CompilationJob_Status,
}

pub static WasmTurboshaftWrapperCompilationJob_VTABLE: rt::Const<(
    rt::VTable<WasmTurboshaftWrapperCompilationJob_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WasmTurboshaftWrapperCompilationJob_vtable {
        destroy: WasmTurboshaftWrapperCompilationJob::dtor,
        delete: |p0| unsafe {
            WasmTurboshaftWrapperCompilationJob::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        PrepareJobImpl: WasmTurboshaftWrapperCompilationJob::PrepareJobImpl,
        ExecuteJobImpl: WasmTurboshaftWrapperCompilationJob::ExecuteJobImpl,
        FinalizeJobImpl: WasmTurboshaftWrapperCompilationJob::FinalizeJobImpl,
    },
},));

impl WasmTurboshaftWrapperCompilationJob {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_TurbofanPipelineStatistics::__Cr_dtor_cffd1(&raw mut (*this).pipeline_statistics_);
        TFPipelineData::dtor(&raw mut (*this).data_);
        PipelineData::dtor(&raw mut (*this).turboshaft_data_);
        ZoneStats::dtor(&raw mut (*this).zone_stats_);
        OptimizedCompilationInfo::dtor(&raw mut (*this).info_);
        unique_ptr_i8_array::__Cr_dtor_1d923(&raw mut (*this).debug_name_);
        Zone::dtor(&raw mut (*this).zone_);
        TurboshaftCompilationJob::dtor(this as *mut TurboshaftCompilationJob);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        sig: *const CanonicalSig,
        wrapper_info: WrapperCompilationInfo,
        mut debug_name: unique_ptr_i8_array,
        options: *const AssemblerOptions,
    ) {
        let _debug_name = rt::guard(&raw mut debug_name);
        *(this as *mut *const rt::Table) =
            &raw const WasmTurboshaftWrapperCompilationJob_VTABLE.0.0.slots as *const rt::Table;
        *(this as *mut TurboshaftCompilationJob) =
            TurboshaftCompilationJob::new(&raw mut (*this).info_, compilation_job_state::kReadyToExecute);
        *(this as *mut *const rt::Table) =
            &raw const WasmTurboshaftWrapperCompilationJob_VTABLE.0.0.slots as *const rt::Table;
        Zone::ctor(
            &raw mut (*this).zone_,
            WasmEngine::allocator(GetWasmEngine()),
            c"WasmTurboshaftWrapperCompilationJob".as_ptr(),
        );
        (*this).debug_name_ = unique_ptr_i8_array::__Cr_new_T_79e49(&raw mut debug_name);
        OptimizedCompilationInfo::ctor(
            &raw mut (*this).info_,
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49((*this).debug_name_.get()),
            &raw mut (*this).zone_,
            wrapper_info.code_kind,
            builtin::NoBuiltinId,
        );
        (*this).sig_ = sig;
        (*this).wrapper_info_ = wrapper_info;
        (*this).call_descriptor_ =
            Self::GetCallDescriptor(&raw mut (*this).zone_, sig, (*this).wrapper_info_.code_kind);
        ZoneStats::ctor(&raw mut (*this).zone_stats_, Zone::allocator(&raw const (*this).zone_));
        PipelineData::ctor(
            &raw mut (*this).turboshaft_data_,
            &raw mut (*this).zone_stats_,
            if (*this).wrapper_info_.code_kind == code_kind::JS_TO_WASM_FUNCTION {
                turboshaft_pipeline_kind::kJSToWasm
            } else {
                turboshaft_pipeline_kind::kWasm
            },
            isolate,
            &raw mut (*this).info_,
            options,
            kNoSourcePosition,
        );
        TFPipelineData::ctor_OptimizedCompilationInfo_ptr(
            &raw mut (*this).data_,
            &raw mut (*this).zone_stats_,
            &raw mut (*this).info_,
            isolate,
            WasmEngine::allocator(GetWasmEngine()),
            std::ptr::null_mut::<TFGraph>(),
            std::ptr::null_mut::<JSGraph>(),
            std::ptr::null_mut::<Schedule>(),
            std::ptr::null_mut::<SourcePositionTable>(),
            std::ptr::null_mut::<NodeOriginTable>(),
            std::ptr::null_mut::<JumpOptimizationInfo>(),
            options,
            std::ptr::null::<ProfileDataFromFile>(),
        );
        (*this).pipeline_ = PipelineImpl::new(&raw mut (*this).data_);
        (*this).pipeline_statistics_ = unique_ptr_TurbofanPipelineStatistics::new_157();
    }

    #[inline]
    pub unsafe fn GetCallDescriptor(
        zone: *mut Zone,
        sig: *const CanonicalSig,
        code_kind: CodeKind,
    ) -> *mut CallDescriptor {
        if code_kind == code_kind::WASM_TO_JS_FUNCTION {
            let call_descriptor = GetWasmCallDescriptor_CanonicalValueType(
                zone,
                sig as *const Signature<CanonicalValueType>,
                kWasmImportWrapper,
                false,
            );
            return if Is64() { call_descriptor } else { GetI32WasmCallDescriptor(zone, call_descriptor) };
        }
        if code_kind == code_kind::JS_TO_WASM_FUNCTION {
            return Linkage::GetJSCallDescriptor(
                zone,
                false,
                (Signature::<CanonicalValueType>::parameter_count(sig as *const Signature<CanonicalValueType>) as i32)
                    .wrapping_add(1),
                Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
            );
        }
        if code_kind == code_kind::C_WASM_ENTRY {
            let flags = Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kInitializeRootRegister);
            return Linkage::GetSimplifiedCDescriptor(
                zone,
                CWasmEntrySignature(),
                flags,
                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
            );
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Pipeline {
    pub unsafe fn NewWasmTurboshaftWrapperCompilationJob(
        isolate: *mut Isolate,
        sig: *const CanonicalSig,
        wrapper_info: WrapperCompilationInfo,
        mut debug_name: unique_ptr_i8_array,
        options: *const AssemblerOptions,
    ) -> unique_ptr_TurboshaftCompilationJob {
        let _debug_name = rt::guard(&raw mut debug_name);
        unique_ptr_TurboshaftCompilationJob::__Cr_new_T_192_5224d::<WasmTurboshaftWrapperCompilationJob>(
            &mut rt::scoped(make_unique_f293(isolate, sig, wrapper_info, &raw mut debug_name, options)).0,
        )
    }
}

/// Temporary helpers for logic shared by the TurboFan and Turboshaft wrapper
/// compilation jobs. Remove them once wrappers are fully ported to Turboshaft.
pub unsafe fn TraceWrapperCompilation_i8_ptr(
    compiler: *const i8,
    info: *mut OptimizedCompilationInfo,
    data: *mut TFPipelineData,
) {
    if OptimizedCompilationInfo::trace_turbo_json(info) || OptimizedCompilationInfo::trace_turbo_graph(info) {
        rt::local!(tracing_scope, CodeTracer_StreamScope);
        CodeTracer_StreamScope::ctor(tracing_scope, TFPipelineData::GetCodeTracer(data));
        let _tracing_scope = rt::guard(tracing_scope);
        ostream::__Cr_op_shl_fn_54236(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                CodeTracer_StreamScope::stream(tracing_scope),
                                c"---------------------------------------------------\n".as_ptr(),
                            ),
                            c"Begin compiling method ".as_ptr(),
                        ),
                        rt::scoped(OptimizedCompilationInfo::GetDebugName(info)).0.get(),
                    ),
                    c" using ".as_ptr(),
                ),
                compiler,
            ),
            Some(endl_i8_char_traits_i8),
        );
    }
    if OptimizedCompilationInfo::trace_turbo_json(info) {
        rt::local!(json_of, TurboJsonFile);
        TurboJsonFile::ctor(json_of, info, ios_base::trunc);
        let _json_of = rt::guard(json_of);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c"{\"function\":\"".as_ptr()),
                rt::scoped(OptimizedCompilationInfo::GetDebugName(info)).0.get(),
            ),
            c"\", \"source\":\"\",\n\"phases\":[".as_ptr(),
        );
    }
}

pub unsafe fn TraceWrapperCompilation(info: *mut OptimizedCompilationInfo, data: *mut PipelineData) {
    if OptimizedCompilationInfo::trace_turbo_json(info) || OptimizedCompilationInfo::trace_turbo_graph(info) {
        rt::local!(tracing_scope, CodeTracer_StreamScope);
        CodeTracer_StreamScope::ctor(tracing_scope, PipelineData::GetCodeTracer(data));
        let _tracing_scope = rt::guard(tracing_scope);
        ostream::__Cr_op_shl_fn_54236(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            CodeTracer_StreamScope::stream(tracing_scope),
                            c"---------------------------------------------------\n".as_ptr(),
                        ),
                        c"Begin compiling method ".as_ptr(),
                    ),
                    rt::scoped(OptimizedCompilationInfo::GetDebugName(info)).0.get(),
                ),
                c" using Turboshaft".as_ptr(),
            ),
            Some(endl_i8_char_traits_i8),
        );
    }
    if OptimizedCompilationInfo::trace_turbo_json(info) {
        rt::local!(json_of, TurboJsonFile);
        TurboJsonFile::ctor(json_of, info, ios_base::trunc);
        let _json_of = rt::guard(json_of);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c"{\"function\":\"".as_ptr()),
                rt::scoped(OptimizedCompilationInfo::GetDebugName(info)).0.get(),
            ),
            c"\", \"source\":\"\",\n\"phases\":[".as_ptr(),
        );
    }
}

pub unsafe fn FinalizeWrapperCompilation(
    turboshaft_data: *mut PipelineData,
    info: *mut OptimizedCompilationInfo,
    call_descriptor: *mut CallDescriptor,
    isolate: *mut Isolate,
    method_name: *const i8,
) -> CompilationJob_Status {
    let mut code = Handle::<Code>::new();
    let mut pipeline = crate::src::compiler::turboshaft::pipelines::Pipeline::new(turboshaft_data, kNoLinkage);
    let _pipeline = rt::guard(&raw mut pipeline);
    if !crate::src::compiler::turboshaft::pipelines::Pipeline::FinalizeCode(
        &raw mut pipeline,
        !call_descriptor.is_null(),
    )
    .internal_ToHandle_T_const_64_1503d(&raw mut code)
    {
        V8::FatalProcessOutOfMemory(isolate, method_name, V8_kNoOOMDetails.p());
    }
    OptimizedCompilationInfo::SetCode(info, code);
    if Isolate::IsLoggingCodeCreation(isolate) {
        Logger::CodeCreateEvent(
            Isolate::logger(isolate),
            log_event_listener_code_tag::kStub,
            DirectHandle::<AbstractCode>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                Code,
                AbstractCode,
            >(
                code, SourceLocation::CurrentIfDebug()
            )),
            rt::scoped(OptimizedCompilationInfo::GetDebugName(info)).0.get(),
        );
    }
    if Code::kind(code.internal_op_arrow_const_e867b().op_arrow()) == code_kind::WASM_TO_JS_FUNCTION {
        Code::set_wasm_js_tagged_parameter_count(
            code.internal_op_arrow_const_e867b().op_arrow(),
            (CallDescriptor::GetTaggedParameterSlots(call_descriptor) & 0xffff) as u16,
        );
        Code::set_wasm_js_first_tagged_parameter(
            code.internal_op_arrow_const_e867b().op_arrow(),
            (CallDescriptor::GetTaggedParameterSlots(call_descriptor) >> 16) as u16,
        );
    }
    CompilationJob::SUCCEEDED
}

impl WasmTurboshaftWrapperCompilationJob {
    pub unsafe fn PrepareJobImpl(this: *mut Self, isolate: *mut Isolate) -> CompilationJob_Status {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ExecuteJobImpl(
        this: *mut Self,
        stats: *mut RuntimeCallStats,
        local_isolate: *mut LocalIsolate,
    ) -> CompilationJob_Status {
        if (*v8_flags.p()).turbo_stats.to_bool() || (*v8_flags.p()).turbo_stats_nvp.to_bool() {
            unique_ptr_TurbofanPipelineStatistics::op_assign_unique_ptr_TurbofanPipelineStatistics_ref(
                &raw mut (*this).pipeline_statistics_,
                &mut rt::scoped(make_unique_0a6f(
                    &raw mut (*this).info_,
                    &mut rt::scoped(WasmEngine::GetOrCreateTurboStatistics(GetWasmEngine())).0,
                    &mut &raw mut (*this).zone_stats_,
                ))
                .0,
            );
            TurbofanPipelineStatistics::BeginPhaseKind(
                (*this).pipeline_statistics_.op_arrow(),
                c"V8.WasmStubCodegen".as_ptr(),
            );
        }
        TraceWrapperCompilation(&raw mut (*this).info_, &raw mut (*this).turboshaft_data_);
        let mut linkage = Linkage::new((*this).call_descriptor_);
        PipelineData::set_pipeline_statistics(&raw mut (*this).turboshaft_data_, (*this).pipeline_statistics_.get());
        PipelineData::SetIsWasmWrapper(&raw mut (*this).turboshaft_data_, (*this).sig_);
        PipelineData::InitializeGraphComponent(
            &raw mut (*this).turboshaft_data_,
            std::ptr::null_mut::<SourcePositionTable>(),
            graph_origin::kPureTurboshaft,
        );
        BuildWasmWrapper(
            &raw mut (*this).turboshaft_data_,
            PipelineData::graph(&raw const (*this).turboshaft_data_),
            (*this).sig_,
            (*this).wrapper_info_,
            DirectHandle::<JSReceiver>::new(),
        );
        let mut code_tracer: *mut CodeTracer = std::ptr::null_mut::<CodeTracer>();
        if OptimizedCompilationInfo::trace_turbo_graph(&raw const (*this).info_) {
            // NOTE: We must not call `GetCodeTracer` if tracing is not enabled,
            // because it may not yet be initialized then and doing so from the
            // background thread is not threadsafe.
            code_tracer = PipelineData::GetCodeTracer(&raw const (*this).turboshaft_data_);
        }
        PrintTurboshaftGraph(&raw mut (*this).turboshaft_data_, code_tracer, c"Graph generation".as_ptr());
        let mut turboshaft_pipeline = crate::src::compiler::turboshaft::pipelines::Pipeline::new_Linkage_ptr(
            &raw mut (*this).turboshaft_data_,
            &raw const linkage,
        );
        let _turboshaft_pipeline = rt::guard(&raw mut turboshaft_pipeline);
        // Skip the LoopUnrolling, WasmGCOptimize and WasmLowering phases for
        // wrappers.
        // TODO(14108): Do we need value numbering if wasm_opt is turned off?
        if FlagValues::wasm_opt.to_bool() {
            if !crate::src::compiler::turboshaft::pipelines::Pipeline::Run_WasmOptimizePhase(
                &raw mut turboshaft_pipeline,
            ) {
                return CompilationJob::FAILED;
            }
        }
        if !Is64() {
            if !crate::src::compiler::turboshaft::pipelines::Pipeline::Run_Int64LoweringPhase(
                &raw mut turboshaft_pipeline,
            ) {
                return CompilationJob::FAILED;
            }
        }
        if !crate::src::compiler::turboshaft::pipelines::Pipeline::Run_WasmDeadCodeEliminationPhase(
            &raw mut turboshaft_pipeline,
        ) {
            return CompilationJob::FAILED;
        }
        if (*v8_flags.p()).turboshaft_enable_debug_features.to_bool() {
            // This phase has to run very late to allow all previous phases to use
            // debug features.
            if !crate::src::compiler::turboshaft::pipelines::Pipeline::Run_DebugFeatureLoweringPhase(
                &raw mut turboshaft_pipeline,
            ) {
                return CompilationJob::FAILED;
            }
        }
        crate::src::compiler::turboshaft::pipelines::Pipeline::BeginPhaseKind(
            &raw mut turboshaft_pipeline,
            c"V8.InstructionSelection".as_ptr(),
        );
        let success = GenerateCodeFromTurboshaftGraph(
            &raw mut linkage,
            &raw mut turboshaft_pipeline,
            &raw mut (*this).pipeline_,
            shared_ptr::<OsrHelper, *mut OsrHelper>::__Cr_new_2f63b(),
        );
        if success { CompilationJob::SUCCEEDED } else { CompilationJob::FAILED }
    }

    pub unsafe fn FinalizeJobImpl(this: *mut Self, isolate: *mut Isolate) -> CompilationJob_Status {
        FinalizeWrapperCompilation(
            &raw mut (*this).turboshaft_data_,
            &raw mut (*this).info_,
            (*this).call_descriptor_,
            isolate,
            c"WasmTurboshaftWrapperCompilationJob::FinalizeJobImpl".as_ptr(),
        )
    }
}

impl PipelineImpl {
    pub unsafe fn RunPrintAndVerify(this: *mut Self, mut phase: *const i8, mut untyped: bool) {
        if OptimizedCompilationInfo::trace_turbo_json(Self::info(this))
            || OptimizedCompilationInfo::trace_turbo_graph(Self::info(this))
        {
            let unused_tmp_array_for_use_macro: [Use; 1] =
                [Use::new::<bool>(&mut Self::Run_PrintGraphPhase_i8_ptr_ref(this, &raw mut phase))];
        }
        if (*v8_flags.p()).turbo_verify.to_bool() {
            let unused_tmp_array_for_use_macro: [Use; 1] =
                [Use::new::<bool>(&mut Self::Run_VerifyGraphPhase_bool_ref(this, &raw mut untyped))];
        }
    }

    /// Step A.1. Initialize the heap broker.
    pub unsafe fn InitializeHeapBroker(this: *mut Self) -> bool {
        let data = (*this).data_;
        TFPipelineData::BeginPhaseKind(data, c"V8.TFBrokerInitAndSerialization".as_ptr());
        if OptimizedCompilationInfo::trace_turbo_json(Self::info(this))
            || OptimizedCompilationInfo::trace_turbo_graph(Self::info(this))
        {
            rt::local!(tracing_scope, CodeTracer_StreamScope);
            CodeTracer_StreamScope::ctor(tracing_scope, TFPipelineData::GetCodeTracer(data));
            let _tracing_scope = rt::guard(tracing_scope);
            ostream::__Cr_op_shl_fn_54236(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                CodeTracer_StreamScope::stream(tracing_scope),
                                c"---------------------------------------------------\n".as_ptr(),
                            ),
                            c"Begin compiling method ".as_ptr(),
                        ),
                        rt::scoped(OptimizedCompilationInfo::GetDebugName(Self::info(this))).0.get(),
                    ),
                    c" using TurboFan".as_ptr(),
                ),
                Some(endl_i8_char_traits_i8),
            );
        }
        if OptimizedCompilationInfo::trace_turbo_json(Self::info(this)) {
            rt::local!(tcf, TurboCfgFile);
            TurboCfgFile::ctor(tcf, Self::isolate(this));
            let _tcf = rt::guard(tcf);
            op_shl_AsC1VCompilation_ref(tcf as *mut ostream, &AsC1VCompilation::new(Self::info(this)));
        }
        if OptimizedCompilationInfo::has_bytecode_array(TFPipelineData::info(data)) {
            if PrimitiveArrayBase_TrustedByteArray_4388::DataSize(
                BytecodeArray::SourcePositionTable(
                    OptimizedCompilationInfo::bytecode_array(TFPipelineData::info(data))
                        .internal_op_arrow_const_e867b()
                        .op_arrow(),
                )
                .op_arrow() as *const PrimitiveArrayBase_TrustedByteArray_4388,
            ) == 0
            {
                SourcePositionTable::Disable(TFPipelineData::source_positions(data));
            }
            SourcePositionTable::AddDecorator(TFPipelineData::source_positions(data));
        }
        if OptimizedCompilationInfo::trace_turbo_json(TFPipelineData::info(data)) {
            NodeOriginTable::AddDecorator(TFPipelineData::node_origins(data));
        }
        if !Self::Run_HeapBrokerInitializationPhase(this) {
            return false;
        }
        JSHeapBroker::StopSerializing(TFPipelineData::broker(data));
        TFPipelineData::EndPhaseKind(data);
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    /// Step A.2. Run the graph creation and initial optimization passes.
    pub unsafe fn CreateGraph(this: *mut Self, mut linkage: *mut Linkage) -> bool {
        let data = (*this).data_;
        rt::local!(unparked_scope, UnparkedScopeIfNeeded);
        UnparkedScopeIfNeeded::ctor(unparked_scope, TFPipelineData::broker(data), true);
        let _unparked_scope = rt::guard(unparked_scope);
        TFPipelineData::BeginPhaseKind(data, c"V8.TFGraphCreation".as_ptr());
        if !Self::Run_12da(this, &raw mut linkage) {
            return false;
        }
        Self::RunPrintAndVerify(this, GraphBuilderPhase::phase_name(), true);
        // Perform function context specialization and inlining (if enabled).
        if !Self::Run_InliningPhase(this) {
            return false;
        }
        Self::RunPrintAndVerify(this, InliningPhase::phase_name(), true);
        // Determine the Typer operation flags.
        let shared_info = MakeRef_SharedFunctionInfo(
            TFPipelineData::broker(data),
            OptimizedCompilationInfo::shared_info(Self::info(this)),
        );
        if is_sloppy(SharedFunctionInfoRef::language_mode(&raw const shared_info))
            && SharedFunctionInfoRef::IsUserJavaScript(&raw const shared_info)
        {
            // Sloppy mode functions always have an Object for this.
            TFPipelineData::AddTyperFlag(data, Typer::kThisIsReceiver);
        }
        if IsClassConstructor(SharedFunctionInfoRef::kind(&raw const shared_info)) {
            // Class constructors cannot be [[Call]]ed.
            TFPipelineData::AddTyperFlag(data, Typer::kNewTargetIsReceiver);
        }
        TFPipelineData::EndPhaseKind(data);
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }

    /// Step B. Run the concurrent optimization passes.
    pub unsafe fn OptimizeTurbofanGraph(this: *mut Self, mut linkage: *mut Linkage) -> bool {
        let data = (*this).data_;
        TFPipelineData::BeginPhaseKind(data, c"V8.TFLowering".as_ptr());
        // Trim the graph before typing to ensure all nodes are typed.
        if !Self::Run_EarlyGraphTrimmingPhase(this) {
            return false;
        }
        Self::RunPrintAndVerify(this, EarlyGraphTrimmingPhase::phase_name(), true);
        // Type the graph and keep the Typer running such that new nodes get
        // automatically typed when they are created.
        if !Self::Run_TyperPhase_Typer_ptr(this, &mut TFPipelineData::CreateTyper(data)) {
            return false;
        }
        Self::RunPrintAndVerify(this, TyperPhase::phase_name(), false);
        if !Self::Run_TypedLoweringPhase(this) {
            return false;
        }
        Self::RunPrintAndVerify(this, TypedLoweringPhase::phase_name(), false);
        if OptimizedCompilationInfo::loop_peeling(TFPipelineData::info(data)) {
            if !Self::Run_LoopPeelingPhase(this) {
                return false;
            }
            Self::RunPrintAndVerify(this, LoopPeelingPhase::phase_name(), true);
        } else {
            if !Self::Run_LoopExitEliminationPhase(this) {
                return false;
            }
            Self::RunPrintAndVerify(this, LoopExitEliminationPhase::phase_name(), true);
        }
        if (*v8_flags.p()).turbo_load_elimination.to_bool() {
            if !Self::Run_LoadEliminationPhase(this) {
                return false;
            }
            Self::RunPrintAndVerify(this, LoadEliminationPhase::phase_name(), false);
        }
        TFPipelineData::DeleteTyper(data);
        if (*v8_flags.p()).turbo_escape.to_bool() {
            if !Self::Run_EscapeAnalysisPhase(this) {
                return false;
            }
            Self::RunPrintAndVerify(this, EscapeAnalysisPhase::phase_name(), false);
        }
        if (*v8_flags.p()).assert_types.to_bool() {
            if !Self::Run_TypeAssertionsPhase(this) {
                return false;
            }
            Self::RunPrintAndVerify(this, TypeAssertionsPhase::phase_name(), false);
        }
        // Perform simplified lowering. This has to run w/o the Typer decorator,
        // because we cannot compute meaningful types anyways, and the computed
        // types might even conflict with the representation/truncation logic.
        if !Self::Run_e202(this, &raw mut linkage) {
            return false;
        }
        Self::RunPrintAndVerify(this, SimplifiedLoweringPhase::phase_name(), true);
        if TFPipelineData::has_js_wasm_calls(data) {
            if !Self::Run_JSWasmInliningPhase(this) {
                return false;
            }
            Self::RunPrintAndVerify(this, JSWasmInliningPhase::phase_name(), true);
            if !Self::Run_WasmTypingPhase_i32(this, &mut -1) {
                return false;
            }
            Self::RunPrintAndVerify(this, WasmTypingPhase::phase_name(), true);
            if FlagValues::wasm_opt.to_bool() {
                if !Self::Run_6c5c(
                    this,
                    &mut NativeModule::module(TFPipelineData::wasm_native_module_for_inlining(data)),
                    &mut TFPipelineData::jsgraph(data),
                ) {
                    return false;
                }
                Self::RunPrintAndVerify(this, WasmGCOptimizationPhase::phase_name(), true);
            }
            if !Self::Run_JSWasmLoweringPhase(this) {
                return false;
            }
            Self::RunPrintAndVerify(this, JSWasmLoweringPhase::phase_name(), true);
            if (*v8_flags.p()).turbo_optimize_inlined_js_wasm_wrappers.to_bool() && FlagValues::wasm_opt.to_bool() {
                let mut detected =
                    WasmDetectedFeatures::new_EnumSet_WasmDetectedFeature_usize(
                        EnumSet::<WasmDetectedFeature, usize> { bits_: 2097152, _of: std::marker::PhantomData },
                    );
                if !Self::Run_ca7b(this, &mut MachineOperatorReducer::kSilenceSignallingNan, &raw mut detected) {
                    return false;
                }
                Self::RunPrintAndVerify(this, WasmOptimizationPhase::phase_name(), true);
            }
        }
        // Run generic lowering pass.
        if !Self::Run_GenericLoweringPhase(this) {
            return false;
        }
        Self::RunPrintAndVerify(this, GenericLoweringPhase::phase_name(), true);
        TFPipelineData::BeginPhaseKind(data, c"V8.TFBlockBuilding".as_ptr());
        TFPipelineData::InitializeFrameData(data, Linkage::GetIncomingDescriptor(linkage));
        // Run early optimization pass.
        if !Self::Run_EarlyOptimizationPhase(this) {
            return false;
        }
        Self::RunPrintAndVerify(this, EarlyOptimizationPhase::phase_name(), true);
        SourcePositionTable::RemoveDecorator(TFPipelineData::source_positions(data));
        if OptimizedCompilationInfo::trace_turbo_json(TFPipelineData::info(data)) {
            NodeOriginTable::RemoveDecorator(TFPipelineData::node_origins(data));
        }
        if !Self::ComputeScheduledGraph(this) {
            return false;
        }
        !OptimizedCompilationInfo::was_cancelled(Self::info(this))
    }
}

pub unsafe fn HashGraphForPGO(mut graph: *const Graph) -> i32 {
    let mut hash: usize = 0;
    let range_1 = Graph::AllOperations_const(graph);
    let mut begin_1 =
        iterator_range::<Graph_OperationIterator<*const Graph>>::base_begin_const_1eae7(&raw const range_1);
    let end_1 = iterator_range::<Graph_OperationIterator<*const Graph>>::base_end_const_5cd47(&raw const range_1);
    while begin_1.op_ne(end_1) {
        let op = Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(&raw mut begin_1);
        VisitOperation_Lambda(op, &mut HashGraphForPGO_Lambda { hash: &raw mut hash, graph: &raw mut graph });
        Graph_OperationIterator::<*const Graph>::turboshaft_op_inc_fade3(&raw mut begin_1);
    }
    Tagged_Smi::new_usize(IntToSmi(hash as i32)).value()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashGraphForPGO_Lambda {
    pub hash: *mut usize,
    pub graph: *mut *const Graph,
}

impl HashGraphForPGO_Lambda {
    #[inline]
    pub unsafe fn call_AbortCSADcheckOp(this: *const Self, derived: *const AbortCSADcheckOp) {
        let op_hash = OperationT::<AbortCSADcheckOp>::turboshaft_hash_value_HashingStrategy_const_86be3(
            derived as *const OperationT<AbortCSADcheckOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_AllocateOp(this: *const Self, derived: *const AllocateOp) {
        let op_hash = OperationT::<AllocateOp>::turboshaft_hash_value_HashingStrategy_const_5b325(
            derived as *const OperationT<AllocateOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_AnyConvertExternOp(this: *const Self, derived: *const AnyConvertExternOp) {
        let op_hash = OperationT::<AnyConvertExternOp>::turboshaft_hash_value_HashingStrategy_const_dbe6e(
            derived as *const OperationT<AnyConvertExternOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_ArgumentsLengthOp(this: *const Self, derived: *const ArgumentsLengthOp) {
        let op_hash = OperationT::<ArgumentsLengthOp>::turboshaft_hash_value_HashingStrategy_const_ee034(
            derived as *const OperationT<ArgumentsLengthOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_ArrayAtomicRMWOp(this: *const Self, derived: *const ArrayAtomicRMWOp) {
        let op_hash = OperationT::<ArrayAtomicRMWOp>::turboshaft_hash_value_HashingStrategy_const_e0b67(
            derived as *const OperationT<ArrayAtomicRMWOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_ArrayGetOp(this: *const Self, derived: *const ArrayGetOp) {
        let op_hash = OperationT::<ArrayGetOp>::turboshaft_hash_value_HashingStrategy_const_a79df(
            derived as *const OperationT<ArrayGetOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_ArrayLengthOp(this: *const Self, derived: *const ArrayLengthOp) {
        let op_hash = OperationT::<ArrayLengthOp>::turboshaft_hash_value_HashingStrategy_const_395f5(
            derived as *const OperationT<ArrayLengthOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_ArraySetOp(this: *const Self, derived: *const ArraySetOp) {
        let op_hash = OperationT::<ArraySetOp>::turboshaft_hash_value_HashingStrategy_const_79b03(
            derived as *const OperationT<ArraySetOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_AssertNotNullOp(this: *const Self, derived: *const AssertNotNullOp) {
        let op_hash = OperationT::<AssertNotNullOp>::turboshaft_hash_value_HashingStrategy_const_d7395(
            derived as *const OperationT<AssertNotNullOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_AssumeMapOp(this: *const Self, derived: *const AssumeMapOp) {
        let op_hash = OperationT::<AssumeMapOp>::turboshaft_hash_value_HashingStrategy_const_b1036(
            derived as *const OperationT<AssumeMapOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_AtomicRMWOp(this: *const Self, derived: *const AtomicRMWOp) {
        let op_hash = OperationT::<AtomicRMWOp>::turboshaft_hash_value_HashingStrategy_const_0ff0d(
            derived as *const OperationT<AtomicRMWOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_AtomicWord32PairOp(this: *const Self, derived: *const AtomicWord32PairOp) {
        let op_hash = OperationT::<AtomicWord32PairOp>::turboshaft_hash_value_HashingStrategy_const_8d981(
            derived as *const OperationT<AtomicWord32PairOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_BigIntBinopOp(this: *const Self, derived: *const BigIntBinopOp) {
        let op_hash = OperationT::<BigIntBinopOp>::turboshaft_hash_value_HashingStrategy_const_b1f27(
            derived as *const OperationT<BigIntBinopOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_BigIntComparisonOp(this: *const Self, derived: *const BigIntComparisonOp) {
        let op_hash = OperationT::<BigIntComparisonOp>::turboshaft_hash_value_HashingStrategy_const_832c6(
            derived as *const OperationT<BigIntComparisonOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_BigIntUnaryOp(this: *const Self, derived: *const BigIntUnaryOp) {
        let op_hash = OperationT::<BigIntUnaryOp>::turboshaft_hash_value_HashingStrategy_const_b46ee(
            derived as *const OperationT<BigIntUnaryOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_BitcastWord32PairToFloat64Op(this: *const Self, derived: *const BitcastWord32PairToFloat64Op) {
        let op_hash = OperationT::<BitcastWord32PairToFloat64Op>::turboshaft_hash_value_HashingStrategy_const_ee424(
            derived as *const OperationT<BitcastWord32PairToFloat64Op>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_BranchOp(this: *const Self, derived: *const BranchOp) {
        let op_hash = BranchOp::hash_value(derived, hashing_strategy::kMakeSnapshotStable);
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_CallOp(this: *const Self, derived: *const CallOp) {
        let op_hash = CallOp::hash_value(derived, hashing_strategy::kMakeSnapshotStable);
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_CatchBlockBeginOp(this: *const Self, derived: *const CatchBlockBeginOp) {
        let op_hash = OperationT::<CatchBlockBeginOp>::turboshaft_hash_value_HashingStrategy_const_66f94(
            derived as *const OperationT<CatchBlockBeginOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_ChangeOp(this: *const Self, derived: *const ChangeOp) {
        let op_hash = OperationT::<ChangeOp>::turboshaft_hash_value_HashingStrategy_const_73347(
            derived as *const OperationT<ChangeOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_ChangeOrDeoptOp(this: *const Self, derived: *const ChangeOrDeoptOp) {
        let op_hash = OperationT::<ChangeOrDeoptOp>::turboshaft_hash_value_HashingStrategy_const_98190(
            derived as *const OperationT<ChangeOrDeoptOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_CheckEqualsInternalizedStringOp(
        this: *const Self,
        derived: *const CheckEqualsInternalizedStringOp,
    ) {
        let op_hash = OperationT::<CheckEqualsInternalizedStringOp>::turboshaft_hash_value_HashingStrategy_const_a60c8(
            derived as *const OperationT<CheckEqualsInternalizedStringOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_CheckExceptionOp(this: *const Self, derived: *const CheckExceptionOp) {
        let op_hash = CheckExceptionOp::hash_value(derived, hashing_strategy::kMakeSnapshotStable);
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_CheckHomomorphicOp(this: *const Self, derived: *const CheckHomomorphicOp) {
        let op_hash = OperationT::<CheckHomomorphicOp>::turboshaft_hash_value_HashingStrategy_const_50d84(
            derived as *const OperationT<CheckHomomorphicOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_CheckMaglevTypeOp(this: *const Self, derived: *const CheckMaglevTypeOp) {
        let op_hash = OperationT::<CheckMaglevTypeOp>::turboshaft_hash_value_HashingStrategy_const_957f3(
            derived as *const OperationT<CheckMaglevTypeOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_CheckMapsOp(this: *const Self, derived: *const CheckMapsOp) {
        let op_hash = OperationT::<CheckMapsOp>::turboshaft_hash_value_HashingStrategy_const_74459(
            derived as *const OperationT<CheckMapsOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_CheckTurboshaftTypeOfOp(this: *const Self, derived: *const CheckTurboshaftTypeOfOp) {
        let op_hash = OperationT::<CheckTurboshaftTypeOfOp>::turboshaft_hash_value_HashingStrategy_const_6ab28(
            derived as *const OperationT<CheckTurboshaftTypeOfOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_CheckedClosureOp(this: *const Self, derived: *const CheckedClosureOp) {
        let op_hash = OperationT::<CheckedClosureOp>::turboshaft_hash_value_HashingStrategy_const_57021(
            derived as *const OperationT<CheckedClosureOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_CommentOp(this: *const Self, derived: *const CommentOp) {
        let op_hash = OperationT::<CommentOp>::turboshaft_hash_value_HashingStrategy_const_2e78a(
            derived as *const OperationT<CommentOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_CompareMapsOp(this: *const Self, derived: *const CompareMapsOp) {
        let op_hash = OperationT::<CompareMapsOp>::turboshaft_hash_value_HashingStrategy_const_1467e(
            derived as *const OperationT<CompareMapsOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_ComparisonOp(this: *const Self, derived: *const ComparisonOp) {
        let op_hash = OperationT::<ComparisonOp>::turboshaft_hash_value_HashingStrategy_const_8cc50(
            derived as *const OperationT<ComparisonOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_ConstantOp(this: *const Self, derived: *const ConstantOp) {
        let op_hash = ConstantOp::hash_value(derived, hashing_strategy::kMakeSnapshotStable);
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_ConvertJSPrimitiveToObjectOp(this: *const Self, derived: *const ConvertJSPrimitiveToObjectOp) {
        let op_hash = OperationT::<ConvertJSPrimitiveToObjectOp>::turboshaft_hash_value_HashingStrategy_const_0e483(
            derived as *const OperationT<ConvertJSPrimitiveToObjectOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_ConvertJSPrimitiveToUntaggedOp(
        this: *const Self,
        derived: *const ConvertJSPrimitiveToUntaggedOp,
    ) {
        let op_hash = OperationT::<ConvertJSPrimitiveToUntaggedOp>::turboshaft_hash_value_HashingStrategy_const_d336a(
            derived as *const OperationT<ConvertJSPrimitiveToUntaggedOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_38b1(this: *const Self, derived: *const ConvertJSPrimitiveToUntaggedOrDeoptOp) {
        let op_hash =
            OperationT::<ConvertJSPrimitiveToUntaggedOrDeoptOp>::turboshaft_hash_value_HashingStrategy_const_a5c59(
                derived as *const OperationT<ConvertJSPrimitiveToUntaggedOrDeoptOp>,
                hashing_strategy::kMakeSnapshotStable,
            );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_ConvertOp(this: *const Self, derived: *const ConvertOp) {
        let op_hash = OperationT::<ConvertOp>::turboshaft_hash_value_HashingStrategy_const_59bc9(
            derived as *const OperationT<ConvertOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_ConvertUntaggedToJSPrimitiveOp(
        this: *const Self,
        derived: *const ConvertUntaggedToJSPrimitiveOp,
    ) {
        let op_hash = OperationT::<ConvertUntaggedToJSPrimitiveOp>::turboshaft_hash_value_HashingStrategy_const_22913(
            derived as *const OperationT<ConvertUntaggedToJSPrimitiveOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_ConvertWordToSmiOrDeoptOp(this: *const Self, derived: *const ConvertWordToSmiOrDeoptOp) {
        let op_hash = OperationT::<ConvertWordToSmiOrDeoptOp>::turboshaft_hash_value_HashingStrategy_const_f23a3(
            derived as *const OperationT<ConvertWordToSmiOrDeoptOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_DeadOp(this: *const Self, derived: *const DeadOp) {
        let op_hash = OperationT::<DeadOp>::turboshaft_hash_value_HashingStrategy_const_28606(
            derived as *const OperationT<DeadOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_DebugBreakOp(this: *const Self, derived: *const DebugBreakOp) {
        let op_hash = OperationT::<DebugBreakOp>::turboshaft_hash_value_HashingStrategy_const_3f8fe(
            derived as *const OperationT<DebugBreakOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_DebugPrintOp(this: *const Self, derived: *const DebugPrintOp) {
        let op_hash = OperationT::<DebugPrintOp>::turboshaft_hash_value_HashingStrategy_const_48a51(
            derived as *const OperationT<DebugPrintOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_DeoptimizeIfOp(this: *const Self, derived: *const DeoptimizeIfOp) {
        let op_hash = DeoptimizeIfOp::hash_value(derived, hashing_strategy::kMakeSnapshotStable);
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_DeoptimizeOp(this: *const Self, derived: *const DeoptimizeOp) {
        let op_hash = OperationT::<DeoptimizeOp>::turboshaft_hash_value_HashingStrategy_const_702f4(
            derived as *const OperationT<DeoptimizeOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_DidntThrowOp(this: *const Self, derived: *const DidntThrowOp) {
        let op_hash = OperationT::<DidntThrowOp>::turboshaft_hash_value_HashingStrategy_const_99b9c(
            derived as *const OperationT<DidntThrowOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_DoubleArrayMinMaxOp(this: *const Self, derived: *const DoubleArrayMinMaxOp) {
        let op_hash = OperationT::<DoubleArrayMinMaxOp>::turboshaft_hash_value_HashingStrategy_const_cb42e(
            derived as *const OperationT<DoubleArrayMinMaxOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_EnsureWritableFastElementsOp(this: *const Self, derived: *const EnsureWritableFastElementsOp) {
        let op_hash = OperationT::<EnsureWritableFastElementsOp>::turboshaft_hash_value_HashingStrategy_const_3fbf2(
            derived as *const OperationT<EnsureWritableFastElementsOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_ExternConvertAnyOp(this: *const Self, derived: *const ExternConvertAnyOp) {
        let op_hash = OperationT::<ExternConvertAnyOp>::turboshaft_hash_value_HashingStrategy_const_5dbaf(
            derived as *const OperationT<ExternConvertAnyOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_FastApiCallOp(this: *const Self, derived: *const FastApiCallOp) {
        let op_hash = OperationT::<FastApiCallOp>::turboshaft_hash_value_HashingStrategy_const_3c4d8(
            derived as *const OperationT<FastApiCallOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_FindOrderedHashEntryOp(this: *const Self, derived: *const FindOrderedHashEntryOp) {
        let op_hash = OperationT::<FindOrderedHashEntryOp>::turboshaft_hash_value_HashingStrategy_const_76520(
            derived as *const OperationT<FindOrderedHashEntryOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Float64SameValueOp(this: *const Self, derived: *const Float64SameValueOp) {
        let op_hash = OperationT::<Float64SameValueOp>::turboshaft_hash_value_HashingStrategy_const_76165(
            derived as *const OperationT<Float64SameValueOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_FloatBinopOp(this: *const Self, derived: *const FloatBinopOp) {
        let op_hash = OperationT::<FloatBinopOp>::turboshaft_hash_value_HashingStrategy_const_b43de(
            derived as *const OperationT<FloatBinopOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_FloatIsOp(this: *const Self, derived: *const FloatIsOp) {
        let op_hash = OperationT::<FloatIsOp>::turboshaft_hash_value_HashingStrategy_const_abd4b(
            derived as *const OperationT<FloatIsOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_FloatUnaryOp(this: *const Self, derived: *const FloatUnaryOp) {
        let op_hash = OperationT::<FloatUnaryOp>::turboshaft_hash_value_HashingStrategy_const_540fd(
            derived as *const OperationT<FloatUnaryOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_FrameConstantOp(this: *const Self, derived: *const FrameConstantOp) {
        let op_hash = OperationT::<FrameConstantOp>::turboshaft_hash_value_HashingStrategy_const_61629(
            derived as *const OperationT<FrameConstantOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_FrameStateOp(this: *const Self, derived: *const FrameStateOp) {
        let op_hash = FrameStateOp::hash_value(derived, hashing_strategy::kMakeSnapshotStable);
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_GenericBinopOp(this: *const Self, derived: *const GenericBinopOp) {
        let op_hash = OperationT::<GenericBinopOp>::turboshaft_hash_value_HashingStrategy_const_43901(
            derived as *const OperationT<GenericBinopOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_GenericUnopOp(this: *const Self, derived: *const GenericUnopOp) {
        let op_hash = OperationT::<GenericUnopOp>::turboshaft_hash_value_HashingStrategy_const_f18dd(
            derived as *const OperationT<GenericUnopOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_d345(this: *const Self, derived: *const GetContinuationPreservedEmbedderDataOp) {
        let op_hash =
            OperationT::<GetContinuationPreservedEmbedderDataOp>::turboshaft_hash_value_HashingStrategy_const_85be2(
                derived as *const OperationT<GetContinuationPreservedEmbedderDataOp>,
                hashing_strategy::kMakeSnapshotStable,
            );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_GlobalGetOp(this: *const Self, derived: *const GlobalGetOp) {
        let op_hash = OperationT::<GlobalGetOp>::turboshaft_hash_value_HashingStrategy_const_25255(
            derived as *const OperationT<GlobalGetOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_GlobalSetOp(this: *const Self, derived: *const GlobalSetOp) {
        let op_hash = OperationT::<GlobalSetOp>::turboshaft_hash_value_HashingStrategy_const_34b8d(
            derived as *const OperationT<GlobalSetOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_GotoOp(this: *const Self, derived: *const GotoOp) {
        let op_hash = GotoOp::hash_value(derived, hashing_strategy::kMakeSnapshotStable);
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_IsNullOp(this: *const Self, derived: *const IsNullOp) {
        let op_hash = OperationT::<IsNullOp>::turboshaft_hash_value_HashingStrategy_const_c042b(
            derived as *const OperationT<IsNullOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_IsRootConstantOp(this: *const Self, derived: *const IsRootConstantOp) {
        let op_hash = OperationT::<IsRootConstantOp>::turboshaft_hash_value_HashingStrategy_const_e11d8(
            derived as *const OperationT<IsRootConstantOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_JSStackCheckOp(this: *const Self, derived: *const JSStackCheckOp) {
        let op_hash = OperationT::<JSStackCheckOp>::turboshaft_hash_value_HashingStrategy_const_0c7b1(
            derived as *const OperationT<JSStackCheckOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_LoadDataViewElementOp(this: *const Self, derived: *const LoadDataViewElementOp) {
        let op_hash = OperationT::<LoadDataViewElementOp>::turboshaft_hash_value_HashingStrategy_const_2eacd(
            derived as *const OperationT<LoadDataViewElementOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_LoadDictionaryFieldOp(this: *const Self, derived: *const LoadDictionaryFieldOp) {
        let op_hash = OperationT::<LoadDictionaryFieldOp>::turboshaft_hash_value_HashingStrategy_const_5dff5(
            derived as *const OperationT<LoadDictionaryFieldOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_LoadExternalPointerOp(this: *const Self, derived: *const LoadExternalPointerOp) {
        let op_hash = OperationT::<LoadExternalPointerOp>::turboshaft_hash_value_HashingStrategy_const_551f4(
            derived as *const OperationT<LoadExternalPointerOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_LoadFieldByIndexOp(this: *const Self, derived: *const LoadFieldByIndexOp) {
        let op_hash = OperationT::<LoadFieldByIndexOp>::turboshaft_hash_value_HashingStrategy_const_b81aa(
            derived as *const OperationT<LoadFieldByIndexOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_LoadMessageOp(this: *const Self, derived: *const LoadMessageOp) {
        let op_hash = OperationT::<LoadMessageOp>::turboshaft_hash_value_HashingStrategy_const_45b72(
            derived as *const OperationT<LoadMessageOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_LoadOp(this: *const Self, derived: *const LoadOp) {
        let op_hash = OperationT::<LoadOp>::turboshaft_hash_value_HashingStrategy_const_eee61(
            derived as *const OperationT<LoadOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_LoadRootRegisterOp(this: *const Self, derived: *const LoadRootRegisterOp) {
        let op_hash = OperationT::<LoadRootRegisterOp>::turboshaft_hash_value_HashingStrategy_const_1f117(
            derived as *const OperationT<LoadRootRegisterOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_LoadStackArgumentOp(this: *const Self, derived: *const LoadStackArgumentOp) {
        let op_hash = OperationT::<LoadStackArgumentOp>::turboshaft_hash_value_HashingStrategy_const_acb3a(
            derived as *const OperationT<LoadStackArgumentOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_LoadStackPointerOp(this: *const Self, derived: *const LoadStackPointerOp) {
        let op_hash = OperationT::<LoadStackPointerOp>::turboshaft_hash_value_HashingStrategy_const_6df90(
            derived as *const OperationT<LoadStackPointerOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_LoadTrustedPointerOp(this: *const Self, derived: *const LoadTrustedPointerOp) {
        let op_hash = OperationT::<LoadTrustedPointerOp>::turboshaft_hash_value_HashingStrategy_const_383ae(
            derived as *const OperationT<LoadTrustedPointerOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_LoadTypedElementOp(this: *const Self, derived: *const LoadTypedElementOp) {
        let op_hash = OperationT::<LoadTypedElementOp>::turboshaft_hash_value_HashingStrategy_const_43435(
            derived as *const OperationT<LoadTypedElementOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_MajorGCForCompilerTestingOp(this: *const Self, derived: *const MajorGCForCompilerTestingOp) {
        let op_hash = OperationT::<MajorGCForCompilerTestingOp>::turboshaft_hash_value_HashingStrategy_const_e38b4(
            derived as *const OperationT<MajorGCForCompilerTestingOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_MakeTupleOp(this: *const Self, derived: *const MakeTupleOp) {
        let op_hash = OperationT::<MakeTupleOp>::turboshaft_hash_value_HashingStrategy_const_b410b(
            derived as *const OperationT<MakeTupleOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_MaybeGrowFastElementsOp(this: *const Self, derived: *const MaybeGrowFastElementsOp) {
        let op_hash = OperationT::<MaybeGrowFastElementsOp>::turboshaft_hash_value_HashingStrategy_const_ba1b3(
            derived as *const OperationT<MaybeGrowFastElementsOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_MemoryBarrierOp(this: *const Self, derived: *const MemoryBarrierOp) {
        let op_hash = OperationT::<MemoryBarrierOp>::turboshaft_hash_value_HashingStrategy_const_55321(
            derived as *const OperationT<MemoryBarrierOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_MemoryCopyOp(this: *const Self, derived: *const MemoryCopyOp) {
        let op_hash = OperationT::<MemoryCopyOp>::turboshaft_hash_value_HashingStrategy_const_009b2(
            derived as *const OperationT<MemoryCopyOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_MemoryFillOp(this: *const Self, derived: *const MemoryFillOp) {
        let op_hash = OperationT::<MemoryFillOp>::turboshaft_hash_value_HashingStrategy_const_46c09(
            derived as *const OperationT<MemoryFillOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_NewArgumentsElementsOp(this: *const Self, derived: *const NewArgumentsElementsOp) {
        let op_hash = OperationT::<NewArgumentsElementsOp>::turboshaft_hash_value_HashingStrategy_const_e8520(
            derived as *const OperationT<NewArgumentsElementsOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_NewArrayOp(this: *const Self, derived: *const NewArrayOp) {
        let op_hash = OperationT::<NewArrayOp>::turboshaft_hash_value_HashingStrategy_const_cc169(
            derived as *const OperationT<NewArrayOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_NewConsStringOp(this: *const Self, derived: *const NewConsStringOp) {
        let op_hash = OperationT::<NewConsStringOp>::turboshaft_hash_value_HashingStrategy_const_1cfa0(
            derived as *const OperationT<NewConsStringOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_NullOp(this: *const Self, derived: *const NullOp) {
        let op_hash = OperationT::<NullOp>::turboshaft_hash_value_HashingStrategy_const_be626(
            derived as *const OperationT<NullOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_ObjectIsNumericValueOp(this: *const Self, derived: *const ObjectIsNumericValueOp) {
        let op_hash = OperationT::<ObjectIsNumericValueOp>::turboshaft_hash_value_HashingStrategy_const_31c56(
            derived as *const OperationT<ObjectIsNumericValueOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_ObjectIsOp(this: *const Self, derived: *const ObjectIsOp) {
        let op_hash = OperationT::<ObjectIsOp>::turboshaft_hash_value_HashingStrategy_const_51488(
            derived as *const OperationT<ObjectIsOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_OsrValueOp(this: *const Self, derived: *const OsrValueOp) {
        let op_hash = OperationT::<OsrValueOp>::turboshaft_hash_value_HashingStrategy_const_ce2df(
            derived as *const OperationT<OsrValueOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_OverflowCheckedBinopOp(this: *const Self, derived: *const OverflowCheckedBinopOp) {
        let op_hash = OperationT::<OverflowCheckedBinopOp>::turboshaft_hash_value_HashingStrategy_const_a3c80(
            derived as *const OperationT<OverflowCheckedBinopOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_OverflowCheckedUnaryOp(this: *const Self, derived: *const OverflowCheckedUnaryOp) {
        let op_hash = OperationT::<OverflowCheckedUnaryOp>::turboshaft_hash_value_HashingStrategy_const_5b271(
            derived as *const OperationT<OverflowCheckedUnaryOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_ParameterOp(this: *const Self, derived: *const ParameterOp) {
        let op_hash = OperationT::<ParameterOp>::turboshaft_hash_value_HashingStrategy_const_0b805(
            derived as *const OperationT<ParameterOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_PauseOp(this: *const Self, derived: *const PauseOp) {
        let op_hash = OperationT::<PauseOp>::turboshaft_hash_value_HashingStrategy_const_40c1a(
            derived as *const OperationT<PauseOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_PendingLoopPhiOp(this: *const Self, derived: *const PendingLoopPhiOp) {
        let op_hash = OperationT::<PendingLoopPhiOp>::turboshaft_hash_value_HashingStrategy_const_eafc9(
            derived as *const OperationT<PendingLoopPhiOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_PhiOp(this: *const Self, derived: *const PhiOp) {
        let op_hash = OperationT::<PhiOp>::turboshaft_hash_value_HashingStrategy_const_83044(
            derived as *const OperationT<PhiOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_PrepareForLoopOp(this: *const Self, derived: *const PrepareForLoopOp) {
        let op_hash = OperationT::<PrepareForLoopOp>::turboshaft_hash_value_HashingStrategy_const_e3ce1(
            derived as *const OperationT<PrepareForLoopOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_ProcessWasmArgumentOp(this: *const Self, derived: *const ProcessWasmArgumentOp) {
        let op_hash = OperationT::<ProcessWasmArgumentOp>::turboshaft_hash_value_HashingStrategy_const_cf4fe(
            derived as *const OperationT<ProcessWasmArgumentOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_ProjectionOp(this: *const Self, derived: *const ProjectionOp) {
        let op_hash = OperationT::<ProjectionOp>::turboshaft_hash_value_HashingStrategy_const_e827b(
            derived as *const OperationT<ProjectionOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_RetainOp(this: *const Self, derived: *const RetainOp) {
        let op_hash = OperationT::<RetainOp>::turboshaft_hash_value_HashingStrategy_const_19104(
            derived as *const OperationT<RetainOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_ReturnOp(this: *const Self, derived: *const ReturnOp) {
        let op_hash = OperationT::<ReturnOp>::turboshaft_hash_value_HashingStrategy_const_f88da(
            derived as *const OperationT<ReturnOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_RootConstantOp(this: *const Self, derived: *const RootConstantOp) {
        let op_hash = OperationT::<RootConstantOp>::turboshaft_hash_value_HashingStrategy_const_ef625(
            derived as *const OperationT<RootConstantOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_RttCanonOp(this: *const Self, derived: *const RttCanonOp) {
        let op_hash = OperationT::<RttCanonOp>::turboshaft_hash_value_HashingStrategy_const_49f42(
            derived as *const OperationT<RttCanonOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_RuntimeAbortOp(this: *const Self, derived: *const RuntimeAbortOp) {
        let op_hash = OperationT::<RuntimeAbortOp>::turboshaft_hash_value_HashingStrategy_const_33bdd(
            derived as *const OperationT<RuntimeAbortOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_SameValueOp(this: *const Self, derived: *const SameValueOp) {
        let op_hash = OperationT::<SameValueOp>::turboshaft_hash_value_HashingStrategy_const_40e05(
            derived as *const OperationT<SameValueOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_SelectOp(this: *const Self, derived: *const SelectOp) {
        let op_hash = OperationT::<SelectOp>::turboshaft_hash_value_HashingStrategy_const_cf53f(
            derived as *const OperationT<SelectOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_30a2(this: *const Self, derived: *const SetContinuationPreservedEmbedderDataOp) {
        let op_hash =
            OperationT::<SetContinuationPreservedEmbedderDataOp>::turboshaft_hash_value_HashingStrategy_const_d5f14(
                derived as *const OperationT<SetContinuationPreservedEmbedderDataOp>,
                hashing_strategy::kMakeSnapshotStable,
            );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_SetStackPointerOp(this: *const Self, derived: *const SetStackPointerOp) {
        let op_hash = OperationT::<SetStackPointerOp>::turboshaft_hash_value_HashingStrategy_const_9081c(
            derived as *const OperationT<SetStackPointerOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_ShiftOp(this: *const Self, derived: *const ShiftOp) {
        let op_hash = OperationT::<ShiftOp>::turboshaft_hash_value_HashingStrategy_const_e7bdd(
            derived as *const OperationT<ShiftOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Simd128BinopOp(this: *const Self, derived: *const Simd128BinopOp) {
        let op_hash = OperationT::<Simd128BinopOp>::turboshaft_hash_value_HashingStrategy_const_12cd5(
            derived as *const OperationT<Simd128BinopOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Simd128ConstantOp(this: *const Self, derived: *const Simd128ConstantOp) {
        let op_hash = OperationT::<Simd128ConstantOp>::turboshaft_hash_value_HashingStrategy_const_88770(
            derived as *const OperationT<Simd128ConstantOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Simd128ExtractLaneOp(this: *const Self, derived: *const Simd128ExtractLaneOp) {
        let op_hash = OperationT::<Simd128ExtractLaneOp>::turboshaft_hash_value_HashingStrategy_const_92016(
            derived as *const OperationT<Simd128ExtractLaneOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Simd128LaneMemoryOp(this: *const Self, derived: *const Simd128LaneMemoryOp) {
        let op_hash = OperationT::<Simd128LaneMemoryOp>::turboshaft_hash_value_HashingStrategy_const_5ec86(
            derived as *const OperationT<Simd128LaneMemoryOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Simd128LoadPairDeinterleaveOp(this: *const Self, derived: *const Simd128LoadPairDeinterleaveOp) {
        let op_hash = OperationT::<Simd128LoadPairDeinterleaveOp>::turboshaft_hash_value_HashingStrategy_const_c7c7c(
            derived as *const OperationT<Simd128LoadPairDeinterleaveOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Simd128LoadTransformOp(this: *const Self, derived: *const Simd128LoadTransformOp) {
        let op_hash = OperationT::<Simd128LoadTransformOp>::turboshaft_hash_value_HashingStrategy_const_62b19(
            derived as *const OperationT<Simd128LoadTransformOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Simd128MoveLaneOp(this: *const Self, derived: *const Simd128MoveLaneOp) {
        let op_hash = OperationT::<Simd128MoveLaneOp>::turboshaft_hash_value_HashingStrategy_const_dcfb3(
            derived as *const OperationT<Simd128MoveLaneOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Simd128ReduceOp(this: *const Self, derived: *const Simd128ReduceOp) {
        let op_hash = OperationT::<Simd128ReduceOp>::turboshaft_hash_value_HashingStrategy_const_ea8f8(
            derived as *const OperationT<Simd128ReduceOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Simd128ReplaceLaneOp(this: *const Self, derived: *const Simd128ReplaceLaneOp) {
        let op_hash = OperationT::<Simd128ReplaceLaneOp>::turboshaft_hash_value_HashingStrategy_const_e6d9b(
            derived as *const OperationT<Simd128ReplaceLaneOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Simd128ShiftOp(this: *const Self, derived: *const Simd128ShiftOp) {
        let op_hash = OperationT::<Simd128ShiftOp>::turboshaft_hash_value_HashingStrategy_const_d9a18(
            derived as *const OperationT<Simd128ShiftOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Simd128ShuffleOp(this: *const Self, derived: *const Simd128ShuffleOp) {
        let op_hash = OperationT::<Simd128ShuffleOp>::turboshaft_hash_value_HashingStrategy_const_03f6b(
            derived as *const OperationT<Simd128ShuffleOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Simd128SplatOp(this: *const Self, derived: *const Simd128SplatOp) {
        let op_hash = OperationT::<Simd128SplatOp>::turboshaft_hash_value_HashingStrategy_const_1d3a4(
            derived as *const OperationT<Simd128SplatOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Simd128TernaryOp(this: *const Self, derived: *const Simd128TernaryOp) {
        let op_hash = OperationT::<Simd128TernaryOp>::turboshaft_hash_value_HashingStrategy_const_5fbfb(
            derived as *const OperationT<Simd128TernaryOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Simd128TestOp(this: *const Self, derived: *const Simd128TestOp) {
        let op_hash = OperationT::<Simd128TestOp>::turboshaft_hash_value_HashingStrategy_const_f8e94(
            derived as *const OperationT<Simd128TestOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Simd128UnaryOp(this: *const Self, derived: *const Simd128UnaryOp) {
        let op_hash = OperationT::<Simd128UnaryOp>::turboshaft_hash_value_HashingStrategy_const_bbbf4(
            derived as *const OperationT<Simd128UnaryOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Simd256BinopOp(this: *const Self, derived: *const Simd256BinopOp) {
        let op_hash = OperationT::<Simd256BinopOp>::turboshaft_hash_value_HashingStrategy_const_ceda6(
            derived as *const OperationT<Simd256BinopOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Simd256ConstantOp(this: *const Self, derived: *const Simd256ConstantOp) {
        let op_hash = OperationT::<Simd256ConstantOp>::turboshaft_hash_value_HashingStrategy_const_a9dfa(
            derived as *const OperationT<Simd256ConstantOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Simd256Extract128LaneOp(this: *const Self, derived: *const Simd256Extract128LaneOp) {
        let op_hash = OperationT::<Simd256Extract128LaneOp>::turboshaft_hash_value_HashingStrategy_const_37d14(
            derived as *const OperationT<Simd256Extract128LaneOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Simd256LoadTransformOp(this: *const Self, derived: *const Simd256LoadTransformOp) {
        let op_hash = OperationT::<Simd256LoadTransformOp>::turboshaft_hash_value_HashingStrategy_const_01d70(
            derived as *const OperationT<Simd256LoadTransformOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Simd256ShiftOp(this: *const Self, derived: *const Simd256ShiftOp) {
        let op_hash = OperationT::<Simd256ShiftOp>::turboshaft_hash_value_HashingStrategy_const_da2b8(
            derived as *const OperationT<Simd256ShiftOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Simd256ShufdOp(this: *const Self, derived: *const Simd256ShufdOp) {
        let op_hash = OperationT::<Simd256ShufdOp>::turboshaft_hash_value_HashingStrategy_const_a0be2(
            derived as *const OperationT<Simd256ShufdOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Simd256ShufpsOp(this: *const Self, derived: *const Simd256ShufpsOp) {
        let op_hash = OperationT::<Simd256ShufpsOp>::turboshaft_hash_value_HashingStrategy_const_ad468(
            derived as *const OperationT<Simd256ShufpsOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Simd256SplatOp(this: *const Self, derived: *const Simd256SplatOp) {
        let op_hash = OperationT::<Simd256SplatOp>::turboshaft_hash_value_HashingStrategy_const_6f7a1(
            derived as *const OperationT<Simd256SplatOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Simd256TernaryOp(this: *const Self, derived: *const Simd256TernaryOp) {
        let op_hash = OperationT::<Simd256TernaryOp>::turboshaft_hash_value_HashingStrategy_const_9c86f(
            derived as *const OperationT<Simd256TernaryOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Simd256UnaryOp(this: *const Self, derived: *const Simd256UnaryOp) {
        let op_hash = OperationT::<Simd256UnaryOp>::turboshaft_hash_value_HashingStrategy_const_06816(
            derived as *const OperationT<Simd256UnaryOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Simd256UnpackOp(this: *const Self, derived: *const Simd256UnpackOp) {
        let op_hash = OperationT::<Simd256UnpackOp>::turboshaft_hash_value_HashingStrategy_const_c00b0(
            derived as *const OperationT<Simd256UnpackOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_SimdPack128To256Op(this: *const Self, derived: *const SimdPack128To256Op) {
        let op_hash = OperationT::<SimdPack128To256Op>::turboshaft_hash_value_HashingStrategy_const_859b1(
            derived as *const OperationT<SimdPack128To256Op>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_StackPointerGreaterThanOp(this: *const Self, derived: *const StackPointerGreaterThanOp) {
        let op_hash = OperationT::<StackPointerGreaterThanOp>::turboshaft_hash_value_HashingStrategy_const_1860c(
            derived as *const OperationT<StackPointerGreaterThanOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_StackSlotOp(this: *const Self, derived: *const StackSlotOp) {
        let op_hash = OperationT::<StackSlotOp>::turboshaft_hash_value_HashingStrategy_const_71be4(
            derived as *const OperationT<StackSlotOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_StaticAssertOp(this: *const Self, derived: *const StaticAssertOp) {
        let op_hash = OperationT::<StaticAssertOp>::turboshaft_hash_value_HashingStrategy_const_7dc02(
            derived as *const OperationT<StaticAssertOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_StoreDataViewElementOp(this: *const Self, derived: *const StoreDataViewElementOp) {
        let op_hash = OperationT::<StoreDataViewElementOp>::turboshaft_hash_value_HashingStrategy_const_19f7f(
            derived as *const OperationT<StoreDataViewElementOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_StoreMessageOp(this: *const Self, derived: *const StoreMessageOp) {
        let op_hash = OperationT::<StoreMessageOp>::turboshaft_hash_value_HashingStrategy_const_f46ea(
            derived as *const OperationT<StoreMessageOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_StoreOp(this: *const Self, derived: *const StoreOp) {
        let op_hash = OperationT::<StoreOp>::turboshaft_hash_value_HashingStrategy_const_367da(
            derived as *const OperationT<StoreOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_StoreTypedElementOp(this: *const Self, derived: *const StoreTypedElementOp) {
        let op_hash = OperationT::<StoreTypedElementOp>::turboshaft_hash_value_HashingStrategy_const_868ee(
            derived as *const OperationT<StoreTypedElementOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_StringAsWtf16Op(this: *const Self, derived: *const StringAsWtf16Op) {
        let op_hash = OperationT::<StringAsWtf16Op>::turboshaft_hash_value_HashingStrategy_const_775bd(
            derived as *const OperationT<StringAsWtf16Op>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_StringAtOp(this: *const Self, derived: *const StringAtOp) {
        let op_hash = OperationT::<StringAtOp>::turboshaft_hash_value_HashingStrategy_const_1511e(
            derived as *const OperationT<StringAtOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_StringComparisonOp(this: *const Self, derived: *const StringComparisonOp) {
        let op_hash = OperationT::<StringComparisonOp>::turboshaft_hash_value_HashingStrategy_const_ffa78(
            derived as *const OperationT<StringComparisonOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_StringConcatOp(this: *const Self, derived: *const StringConcatOp) {
        let op_hash = OperationT::<StringConcatOp>::turboshaft_hash_value_HashingStrategy_const_ec00b(
            derived as *const OperationT<StringConcatOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_StringFromCodePointAtOp(this: *const Self, derived: *const StringFromCodePointAtOp) {
        let op_hash = OperationT::<StringFromCodePointAtOp>::turboshaft_hash_value_HashingStrategy_const_6bcb7(
            derived as *const OperationT<StringFromCodePointAtOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_StringIndexOfOp(this: *const Self, derived: *const StringIndexOfOp) {
        let op_hash = OperationT::<StringIndexOfOp>::turboshaft_hash_value_HashingStrategy_const_57cf4(
            derived as *const OperationT<StringIndexOfOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_StringLengthOp(this: *const Self, derived: *const StringLengthOp) {
        let op_hash = OperationT::<StringLengthOp>::turboshaft_hash_value_HashingStrategy_const_69f21(
            derived as *const OperationT<StringLengthOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_StringLocaleCompareIntlOp(this: *const Self, derived: *const StringLocaleCompareIntlOp) {
        let op_hash = OperationT::<StringLocaleCompareIntlOp>::turboshaft_hash_value_HashingStrategy_const_f82d8(
            derived as *const OperationT<StringLocaleCompareIntlOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_StringOrOddballStrictEqualOp(this: *const Self, derived: *const StringOrOddballStrictEqualOp) {
        let op_hash = OperationT::<StringOrOddballStrictEqualOp>::turboshaft_hash_value_HashingStrategy_const_46846(
            derived as *const OperationT<StringOrOddballStrictEqualOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_StringPrepareForGetCodeUnitOp(this: *const Self, derived: *const StringPrepareForGetCodeUnitOp) {
        let op_hash = OperationT::<StringPrepareForGetCodeUnitOp>::turboshaft_hash_value_HashingStrategy_const_5890a(
            derived as *const OperationT<StringPrepareForGetCodeUnitOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_StringSliceOp(this: *const Self, derived: *const StringSliceOp) {
        let op_hash = OperationT::<StringSliceOp>::turboshaft_hash_value_HashingStrategy_const_86ef0(
            derived as *const OperationT<StringSliceOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_StringSubstringOp(this: *const Self, derived: *const StringSubstringOp) {
        let op_hash = OperationT::<StringSubstringOp>::turboshaft_hash_value_HashingStrategy_const_91775(
            derived as *const OperationT<StringSubstringOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_StringToCaseIntlOp(this: *const Self, derived: *const StringToCaseIntlOp) {
        let op_hash = OperationT::<StringToCaseIntlOp>::turboshaft_hash_value_HashingStrategy_const_8a2d4(
            derived as *const OperationT<StringToCaseIntlOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_StructAtomicRMWOp(this: *const Self, derived: *const StructAtomicRMWOp) {
        let op_hash = OperationT::<StructAtomicRMWOp>::turboshaft_hash_value_HashingStrategy_const_64a74(
            derived as *const OperationT<StructAtomicRMWOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_StructGetOp(this: *const Self, derived: *const StructGetOp) {
        let op_hash = OperationT::<StructGetOp>::turboshaft_hash_value_HashingStrategy_const_165e0(
            derived as *const OperationT<StructGetOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_StructSetOp(this: *const Self, derived: *const StructSetOp) {
        let op_hash = OperationT::<StructSetOp>::turboshaft_hash_value_HashingStrategy_const_5d529(
            derived as *const OperationT<StructSetOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_SwitchOp(this: *const Self, derived: *const SwitchOp) {
        let op_hash = SwitchOp::hash_value(derived, hashing_strategy::kMakeSnapshotStable);
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_TaggedBitcastOp(this: *const Self, derived: *const TaggedBitcastOp) {
        let op_hash = OperationT::<TaggedBitcastOp>::turboshaft_hash_value_HashingStrategy_const_c97e0(
            derived as *const OperationT<TaggedBitcastOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_TailCallOp(this: *const Self, derived: *const TailCallOp) {
        let op_hash = OperationT::<TailCallOp>::turboshaft_hash_value_HashingStrategy_const_4dca9(
            derived as *const OperationT<TailCallOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_ToNumberOrNumericOp(this: *const Self, derived: *const ToNumberOrNumericOp) {
        let op_hash = OperationT::<ToNumberOrNumericOp>::turboshaft_hash_value_HashingStrategy_const_0d6f1(
            derived as *const OperationT<ToNumberOrNumericOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_TransitionAndStoreArrayElementOp(
        this: *const Self,
        derived: *const TransitionAndStoreArrayElementOp,
    ) {
        let op_hash = OperationT::<TransitionAndStoreArrayElementOp>::turboshaft_hash_value_HashingStrategy_const_78569(
            derived as *const OperationT<TransitionAndStoreArrayElementOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_TransitionElementsKindOp(this: *const Self, derived: *const TransitionElementsKindOp) {
        let op_hash = OperationT::<TransitionElementsKindOp>::turboshaft_hash_value_HashingStrategy_const_5e2ea(
            derived as *const OperationT<TransitionElementsKindOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_ea97(this: *const Self, derived: *const TransitionElementsKindOrCheckMapOp) {
        let op_hash =
            OperationT::<TransitionElementsKindOrCheckMapOp>::turboshaft_hash_value_HashingStrategy_const_5d407(
                derived as *const OperationT<TransitionElementsKindOrCheckMapOp>,
                hashing_strategy::kMakeSnapshotStable,
            );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_TrapIfOp(this: *const Self, derived: *const TrapIfOp) {
        let op_hash = OperationT::<TrapIfOp>::turboshaft_hash_value_HashingStrategy_const_4474d(
            derived as *const OperationT<TrapIfOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_TruncateJSPrimitiveToUntaggedOp(
        this: *const Self,
        derived: *const TruncateJSPrimitiveToUntaggedOp,
    ) {
        let op_hash = OperationT::<TruncateJSPrimitiveToUntaggedOp>::turboshaft_hash_value_HashingStrategy_const_d6158(
            derived as *const OperationT<TruncateJSPrimitiveToUntaggedOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_d0ab(this: *const Self, derived: *const TruncateJSPrimitiveToWord32OrDeoptOp) {
        let op_hash =
            OperationT::<TruncateJSPrimitiveToWord32OrDeoptOp>::turboshaft_hash_value_HashingStrategy_const_c671a(
                derived as *const OperationT<TruncateJSPrimitiveToWord32OrDeoptOp>,
                hashing_strategy::kMakeSnapshotStable,
            );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_TryChangeOp(this: *const Self, derived: *const TryChangeOp) {
        let op_hash = OperationT::<TryChangeOp>::turboshaft_hash_value_HashingStrategy_const_d91f0(
            derived as *const OperationT<TryChangeOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_TypedArrayLengthOp(this: *const Self, derived: *const TypedArrayLengthOp) {
        let op_hash = OperationT::<TypedArrayLengthOp>::turboshaft_hash_value_HashingStrategy_const_d9541(
            derived as *const OperationT<TypedArrayLengthOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_UnreachableOp(this: *const Self, derived: *const UnreachableOp) {
        let op_hash = OperationT::<UnreachableOp>::turboshaft_hash_value_HashingStrategy_const_2d43e(
            derived as *const OperationT<UnreachableOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_WasmAllocateArrayOp(this: *const Self, derived: *const WasmAllocateArrayOp) {
        let op_hash = OperationT::<WasmAllocateArrayOp>::turboshaft_hash_value_HashingStrategy_const_2eca9(
            derived as *const OperationT<WasmAllocateArrayOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_WasmAllocateStructOp(this: *const Self, derived: *const WasmAllocateStructOp) {
        let op_hash = OperationT::<WasmAllocateStructOp>::turboshaft_hash_value_HashingStrategy_const_d4939(
            derived as *const OperationT<WasmAllocateStructOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_WasmFXArgBufferOp(this: *const Self, derived: *const WasmFXArgBufferOp) {
        let op_hash = OperationT::<WasmFXArgBufferOp>::turboshaft_hash_value_HashingStrategy_const_b3187(
            derived as *const OperationT<WasmFXArgBufferOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_WasmIncCoverageCounterOp(this: *const Self, derived: *const WasmIncCoverageCounterOp) {
        let op_hash = OperationT::<WasmIncCoverageCounterOp>::turboshaft_hash_value_HashingStrategy_const_d298a(
            derived as *const OperationT<WasmIncCoverageCounterOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_WasmRefFuncOp(this: *const Self, derived: *const WasmRefFuncOp) {
        let op_hash = OperationT::<WasmRefFuncOp>::turboshaft_hash_value_HashingStrategy_const_f7f82(
            derived as *const OperationT<WasmRefFuncOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_WasmStackCheckOp(this: *const Self, derived: *const WasmStackCheckOp) {
        let op_hash = OperationT::<WasmStackCheckOp>::turboshaft_hash_value_HashingStrategy_const_e4418(
            derived as *const OperationT<WasmStackCheckOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_WasmTrapOp(this: *const Self, derived: *const WasmTrapOp) {
        let op_hash = OperationT::<WasmTrapOp>::turboshaft_hash_value_HashingStrategy_const_94999(
            derived as *const OperationT<WasmTrapOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_WasmTypeAnnotationOp(this: *const Self, derived: *const WasmTypeAnnotationOp) {
        let op_hash = OperationT::<WasmTypeAnnotationOp>::turboshaft_hash_value_HashingStrategy_const_e3320(
            derived as *const OperationT<WasmTypeAnnotationOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_WasmTypeCastOp(this: *const Self, derived: *const WasmTypeCastOp) {
        let op_hash = OperationT::<WasmTypeCastOp>::turboshaft_hash_value_HashingStrategy_const_022a7(
            derived as *const OperationT<WasmTypeCastOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_WasmTypeCheckOp(this: *const Self, derived: *const WasmTypeCheckOp) {
        let op_hash = OperationT::<WasmTypeCheckOp>::turboshaft_hash_value_HashingStrategy_const_3b97f(
            derived as *const OperationT<WasmTypeCheckOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_WeakCollectionGetOp(this: *const Self, derived: *const WeakCollectionGetOp) {
        let op_hash = OperationT::<WeakCollectionGetOp>::turboshaft_hash_value_HashingStrategy_const_f2a22(
            derived as *const OperationT<WeakCollectionGetOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Word32PairBinopOp(this: *const Self, derived: *const Word32PairBinopOp) {
        let op_hash = OperationT::<Word32PairBinopOp>::turboshaft_hash_value_HashingStrategy_const_17415(
            derived as *const OperationT<Word32PairBinopOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Word64Add3Op(this: *const Self, derived: *const Word64Add3Op) {
        let op_hash = OperationT::<Word64Add3Op>::turboshaft_hash_value_HashingStrategy_const_f6e8d(
            derived as *const OperationT<Word64Add3Op>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Word64AddSub128BinopOp(this: *const Self, derived: *const Word64AddSub128BinopOp) {
        let op_hash = OperationT::<Word64AddSub128BinopOp>::turboshaft_hash_value_HashingStrategy_const_d6b00(
            derived as *const OperationT<Word64AddSub128BinopOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_Word64MulWideOp(this: *const Self, derived: *const Word64MulWideOp) {
        let op_hash = OperationT::<Word64MulWideOp>::turboshaft_hash_value_HashingStrategy_const_08cb0(
            derived as *const OperationT<Word64MulWideOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_WordBinopDeoptOnOverflowOp(this: *const Self, derived: *const WordBinopDeoptOnOverflowOp) {
        let op_hash = OperationT::<WordBinopDeoptOnOverflowOp>::turboshaft_hash_value_HashingStrategy_const_12240(
            derived as *const OperationT<WordBinopDeoptOnOverflowOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_WordBinopOp(this: *const Self, derived: *const WordBinopOp) {
        let op_hash = OperationT::<WordBinopOp>::turboshaft_hash_value_HashingStrategy_const_a8622(
            derived as *const OperationT<WordBinopOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }

    #[inline]
    pub unsafe fn call_WordUnaryOp(this: *const Self, derived: *const WordUnaryOp) {
        let op_hash = OperationT::<WordUnaryOp>::turboshaft_hash_value_HashingStrategy_const_87caa(
            derived as *const OperationT<WordUnaryOp>,
            hashing_strategy::kMakeSnapshotStable,
        );
        *(*this).hash = fast_hash_combine_usize(*(*this).hash, op_hash);
        // Use for tracing while developing:
    }
}

/// Compute a hash of the given graph, in a way that should provide the same
/// result in multiple runs of mksnapshot, meaning the hash cannot depend on any
/// external pointer values or uncompressed heap constants. This hash can be used
/// to reject profiling data if the builtin's current code doesn't match the
/// version that was profiled. Hash collisions are not catastrophic; in the worst
/// case, we just defer some blocks that ideally shouldn't be deferred. The
/// result value is in the valid Smi range.
pub unsafe fn HashGraphForPGO_TFGraph_ptr(graph: *const TFGraph) -> i32 {
    rt::local!(local_zone, Zone);
    Zone::ctor(local_zone, Zone::allocator(TFGraph::zone(graph)), c"HashGraphForPGO".as_ptr());
    let _local_zone = rt::guard(local_zone);
    let kUnassigned: u32 = u32::MAX;
    let kUnvisited: u8 = 0;
    let kOnStack: u8 = 1;
    let kVisited: u8 = 2;
    // Do a depth-first post-order traversal of the graph. For every node, hash:
    //
    //   - the node's traversal number
    //   - the opcode
    //   - the number of inputs
    //   - each input node's traversal number
    //
    // What's a traversal number? We can't use node IDs because they're not stable
    // build-to-build, so we assign a new number for each node as it is visited.

    let mut state = ZoneVector::<u8>::new_usize_T_Zone_ptr(TFGraph::NodeCount(graph), kUnvisited, local_zone);
    let mut traversal_numbers =
        ZoneVector::<u32>::new_usize_T_Zone_ptr(TFGraph::NodeCount(graph), kUnassigned, local_zone);
    let mut stack = ZoneStack::<*mut Node>::new(local_zone);
    let _stack = rt::guard(&raw mut stack);
    let mut visited_count: u32 = 0;
    let mut hash: usize = 0;
    stack_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_T_fe67f::<64>(&raw mut stack.base, &mut TFGraph::end(graph));
    *ZoneVector::<u8>::op_index(&raw mut state, Node::id(TFGraph::end(graph)) as usize) = kOnStack;
    *ZoneVector::<u32>::op_index(&raw mut traversal_numbers, Node::id(TFGraph::end(graph)) as usize) = visited_count;
    visited_count = visited_count.wrapping_add(1);
    while !stack_Node_ptr_ZoneDeque_Node_ptr::__Cr_empty_const_c3bf3(&raw const stack.base) {
        let n = *stack_Node_ptr_ZoneDeque_Node_ptr::__Cr_top_ce181::<64>(&raw mut stack.base);
        let mut pop = true;
        let range_1 = Node::inputs(n);
        let mut begin_1 = range_1.begin();
        let end_1 = range_1.end();
        while begin_1.op_ne(end_1) {
            let i = begin_1.op_deref();
            if *ZoneVector::<u8>::op_index(&raw mut state, Node::id(i) as usize) == kUnvisited {
                *ZoneVector::<u8>::op_index(&raw mut state, Node::id(i) as usize) = kOnStack;
                *ZoneVector::<u32>::op_index(&raw mut traversal_numbers, Node::id(i) as usize) = visited_count;
                visited_count = visited_count.wrapping_add(1);
                stack_Node_ptr_ZoneDeque_Node_ptr::__Cr_push_T_a5aa7::<64>(&raw mut stack.base, &raw const i);
                pop = false;
                break;
            }
            Node_Inputs_const_iterator::op_inc(&raw mut begin_1);
        }
        if pop {
            *ZoneVector::<u8>::op_index(&raw mut state, Node::id(n) as usize) = kVisited;
            stack_Node_ptr_ZoneDeque_Node_ptr::__Cr_pop_ab3a7::<64>(&raw mut stack.base);
            hash = hash_combine_usize_u32_Value_i32(
                hash,
                ZoneVector::<u32>::op_index(&raw mut traversal_numbers, Node::id(n) as usize),
                &Node::opcode(n),
                &Node::InputCount(n),
            );
            let range_2 = Node::inputs(n);
            let mut begin_2 = range_2.begin();
            let end_2 = range_2.end();
            while begin_2.op_ne(end_2) {
                let i = begin_2.op_deref();
                hash = hash_combine_usize_u32(
                    hash,
                    ZoneVector::<u32>::op_index(&raw mut traversal_numbers, Node::id(i) as usize),
                );
                Node_Inputs_const_iterator::op_inc(&raw mut begin_2);
            }
        }
    }
    Tagged_Smi::new_usize(IntToSmi(hash as i32)).value()
}

pub unsafe fn ComputeInitialGraphHash_TFGraph(
    builtin: Builtin,
    profile_data: *const ProfileDataFromFile,
    graph: *const TFGraph,
) -> i32 {
    let mut initial_graph_hash: i32 = 0;
    if (*v8_flags.p()).turbo_profiling.to_bool()
        || !(*v8_flags.p()).dump_builtins_hashes_to_file.to_i8_ptr().is_null()
        || !profile_data.is_null()
    {
        initial_graph_hash = HashGraphForPGO_TFGraph_ptr(graph);
        if !(*v8_flags.p()).dump_builtins_hashes_to_file.to_i8_ptr().is_null() {
            rt::local!(out, ofstream);
            ofstream::ctor_i8_ptr(out, (*v8_flags.p()).dump_builtins_hashes_to_file.to_i8_ptr(), ios_base::app);
            let _out = rt::guard(out);
            ostream::__Cr_op_shl_fn_54236(
                ostream::__Cr_op_shl_fn_912af(
                    ostream::op_shl_i32(
                        ostream::__Cr_op_shl_fn_912af(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"Builtin: ".as_ptr()),
                                    Builtins::name(builtin),
                                ),
                                c", hash: 0x".as_ptr(),
                            ),
                            Some(hex),
                        ),
                        initial_graph_hash,
                    ),
                    Some(dec),
                ),
                Some(endl_i8_char_traits_i8),
            );
        }
    }
    initial_graph_hash
}

pub unsafe fn ComputeInitialGraphHash_Graph(
    builtin: Builtin,
    profile_data: *const ProfileDataFromFile,
    graph: *const Graph,
) -> i32 {
    let mut initial_graph_hash: i32 = 0;
    if (*v8_flags.p()).turbo_profiling.to_bool()
        || !(*v8_flags.p()).dump_builtins_hashes_to_file.to_i8_ptr().is_null()
        || !profile_data.is_null()
    {
        initial_graph_hash = HashGraphForPGO(graph);
        if !(*v8_flags.p()).dump_builtins_hashes_to_file.to_i8_ptr().is_null() {
            rt::local!(out, ofstream);
            ofstream::ctor_i8_ptr(out, (*v8_flags.p()).dump_builtins_hashes_to_file.to_i8_ptr(), ios_base::app);
            let _out = rt::guard(out);
            ostream::__Cr_op_shl_fn_54236(
                ostream::__Cr_op_shl_fn_912af(
                    ostream::op_shl_i32(
                        ostream::__Cr_op_shl_fn_912af(
                            op_shl_char_traits_i8_i8_ptr(
                                op_shl_char_traits_i8_i8_ptr(
                                    op_shl_char_traits_i8_i8_ptr(out as *mut ostream, c"Builtin: ".as_ptr()),
                                    Builtins::name(builtin),
                                ),
                                c", hash: 0x".as_ptr(),
                            ),
                            Some(hex),
                        ),
                        initial_graph_hash,
                    ),
                    Some(dec),
                ),
                Some(endl_i8_char_traits_i8),
            );
        }
    }
    initial_graph_hash
}

pub unsafe fn ValidateProfileData(
    profile_data: *const ProfileDataFromFile,
    initial_graph_hash: i32,
    debug_name: *const i8,
) -> *const ProfileDataFromFile {
    if !profile_data.is_null() && ProfileDataFromFile::hash(profile_data) != initial_graph_hash {
        if (*v8_flags.p()).reorder_builtins.to_bool() {
            BuiltinsCallGraph::set_all_hash_matched(BuiltinsCallGraph::Get(), false);
        }
        if (*v8_flags.p()).abort_on_bad_builtin_profile_data.to_bool()
            || (*v8_flags.p()).warn_about_builtin_profile_data.to_bool()
        {
            rt::local!(msg, __Cr_array_b7f31<i8, 256>);
            SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<256>(msg), c"Rejected profile data for %s due to function change. Please use tools/builtins-pgo/generate.py to refresh it, you can also try adding `'checkout_pgo_profiles': True` to your .gclient file and run `gclient sync` to download the latest PGO profiles.".as_ptr(), rt::va!(debug_name));
            if (*v8_flags.p()).abort_on_bad_builtin_profile_data.to_bool() {
                // mksnapshot might fail here because of the following reasons:
                // * builtins were changed since the builtins profile generation,
                // * current build options affect builtins code and they don't match
                //   the options used for building the profile (for example, it might
                //   be because of gn argument 'dcheck_always_on=true').
                // To fix the issue one must either update the builtins PGO profiles
                // (see tools/builtins-pgo/generate.py) or disable builtins PGO by
                // setting gn argument v8_builtins_profiling_log_file="".
                // One might also need to update the tools/builtins-pgo/generate.py if
                // the set of default release arguments has changed.
                V8_Fatal(c"%s".as_ptr(), rt::va!(__Cr_array_b7f31::<i8, 256>::data(msg)));
            } else {
                PrintF(c"%s\n".as_ptr(), rt::va!(__Cr_array_b7f31::<i8, 256>::data(msg)));
            }
        }
        return std::ptr::null::<ProfileDataFromFile>();
    }
    profile_data
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerCompilationJob_TFDataAndPipeline {
    pub data: TFPipelineData,
    pub pipeline: PipelineImpl,
}

impl CodeAssemblerCompilationJob_TFDataAndPipeline {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TFPipelineData::dtor(&raw mut (*this).data); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, job: *mut CodeAssemblerCompilationJob) {
        TFPipelineData::ctor_OptimizedCompilationInfo_ptr(
            &raw mut (*this).data,
            &raw mut (*job).zone_stats_,
            &raw mut (*job).compilation_info_,
            RawMachineAssembler::isolate(CodeAssemblerCompilationJob::raw_assembler(job)),
            Isolate::allocator(RawMachineAssembler::isolate(CodeAssemblerCompilationJob::raw_assembler(job))),
            RawMachineAssembler::graph(CodeAssemblerCompilationJob::raw_assembler(job)),
            CodeAssemblerCompilationJob::jsgraph(job),
            std::ptr::null_mut::<Schedule>(),
            RawMachineAssembler::source_positions(CodeAssemblerCompilationJob::raw_assembler(job)),
            __Cr_optional_695cf::<NodeOriginTable, __optional_move_base_NodeOriginTable_0>::__Cr_value_cbd4b(
                &raw mut (*job).node_origins_,
            ),
            (*job).jump_opt_.get(),
            &raw const (*job).assembler_options_,
            (*job).profile_data_,
        );
        (*this).pipeline = PipelineImpl::new(&raw mut (*this).data);
        TFPipelineData::set_verify_graph(&raw mut (*this).data, FlagValues::verify_csa.to_bool());
    }
}

impl CodeAssemblerCompilationJob {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        builtin: Builtin,
        generator: *mut __Cr_function_703b7<*const __policy_storage, *mut CodeAssemblerState>,
        installer: *mut __Cr_function_fn_101aa,
        assembler_options: *const AssemblerOptions,
        get_call_descriptor: *mut __Cr_function_8eaa9<*mut Zone, *mut CallDescriptor>,
        code_kind: CodeKind,
        name: *const i8,
        profile_data: *const ProfileDataFromFile,
        finalize_order: i32,
    ) {
        *(this as *mut *const rt::Table) = &raw const CodeAssemblerCompilationJob_VTABLE.0.0.slots as *const rt::Table;
        TurbofanCompilationJob::ctor(
            this as *mut TurbofanCompilationJob,
            isolate,
            &raw mut (*this).compilation_info_,
            compilation_job_state::kReadyToPrepare,
        );
        *(this as *mut *const rt::Table) = &raw const CodeAssemblerCompilationJob_VTABLE.0.0.slots as *const rt::Table;
        (*this).generator_ =
            __Cr_function_703b7::<*const __policy_storage, *mut CodeAssemblerState>::__Cr_new_function_fn_ref_8ca9c(
                generator,
            );
        (*this).installer_ = __Cr_function_fn_101aa::__Cr_new_function_fn_ref_bbfc4(installer);
        (*this).profile_data_ = profile_data;
        (*this).initial_graph_hash_ = 0;
        Zone::ctor(&raw mut (*this).zone_, Isolate::allocator(isolate), c"CodeAssemblerCompilationJob".as_ptr());
        ZoneStats::ctor(&raw mut (*this).zone_stats_, Isolate::allocator(isolate));
        CodeAssemblerState::ctor(
            &raw mut (*this).code_assembler_state_,
            isolate,
            &raw mut (*this).zone_,
            __Cr_function_8eaa9::<*mut Zone, *mut CallDescriptor>::__Cr_call_T_const_a7ced(
                get_call_descriptor,
                &raw mut (*this).zone_,
            ),
            code_kind,
            name,
            builtin,
        );
        (*this).assembler_options_ = *assembler_options;
        OptimizedCompilationInfo::ctor(
            &raw mut (*this).compilation_info_,
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(name),
            &raw mut (*this).zone_,
            code_kind,
            builtin::NoBuiltinId,
        );
        (*this).node_origins_ =
            __Cr_optional_695cf::<NodeOriginTable, __optional_move_base_NodeOriginTable_0>::__Cr_new_5e35f();
        (*this).jump_opt_ = unique_ptr_JumpOptimizationInfo::new_165(if Self::ShouldOptimizeJumps(isolate) {
            let p_1 = rt::operator_new(size_of::<JumpOptimizationInfo>()) as *mut JumpOptimizationInfo;
            *p_1 = rt::zeroed!(JumpOptimizationInfo);
            JumpOptimizationInfo::ctor(p_1);
            p_1
        } else {
            std::ptr::null_mut::<JumpOptimizationInfo>()
        });
        (*this).pipeline_statistics_ = unique_ptr_TurbofanPipelineStatistics::new_157();
        (*this).finalize_order_ = finalize_order;
        if FlagValues::torque_dwarf.to_bool() {
            OptimizedCompilationInfo::set_source_positions(&raw mut (*this).compilation_info_);
        }
        OptimizedCompilationInfo::set_builtin(&raw mut (*this).compilation_info_, builtin);
    }

    pub unsafe fn ShouldOptimizeJumps(isolate: *mut Isolate) -> bool {
        Isolate::serializer_enabled(isolate)
            && (*v8_flags.p()).turbo_rewrite_far_jumps.to_bool()
            && !(*v8_flags.p()).turbo_profiling.to_bool()
            && (*v8_flags.p()).dump_builtins_hashes_to_file.to_i8_ptr().is_null()
    }

    pub unsafe fn PrepareJobImpl(this: *mut Self, isolate: *mut Isolate) -> CompilationJob_Status {
        {
            // Work around that the PersistentHandlesScope inside CompilationHandleScope
            // requires there to be at least one handle.
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new(Isolate::heap(isolate)).empty_string().base.base.base,
                ),
                isolate,
            );
            rt::local!(compilation_scope, CompilationHandleScope);
            CompilationHandleScope::ctor(compilation_scope, isolate, &raw mut (*this).compilation_info_);
            let _compilation_scope = rt::guard(compilation_scope);
            __Cr_function_703b7::<*const __policy_storage, *mut CodeAssemblerState>::__Cr_call_T_const_fdabb(
                &raw const (*this).generator_,
                &raw mut (*this).code_assembler_state_,
            );
        }
        __Cr_optional_695cf::<NodeOriginTable, __optional_move_base_NodeOriginTable_0>::emplace_TFGraph_ptr_0(
            &raw mut (*this).node_origins_,
            &mut RawMachineAssembler::ExportForOptimization(Self::raw_assembler(this)),
        );
        let pipeline: *mut PipelineImpl = CodeAssemblerTurboshaftCompilationJob::EmplacePipeline(
            this as *mut CodeAssemblerTurboshaftCompilationJob,
            isolate,
        );
        let data = (*pipeline).data();
        let _pipeline_scope = rt::scoped(PipelineJobScope::new_TFPipelineData_ptr(
            data,
            Counters::runtime_call_stats(Isolate::counters(isolate)),
        ));
        if (*v8_flags.p()).turbo_stats.to_bool() || (*v8_flags.p()).turbo_stats_nvp.to_bool() {
            let p_1 = Malloced::op_new(size_of::<TurbofanPipelineStatistics>()) as *mut TurbofanPipelineStatistics;
            TurbofanPipelineStatistics::ctor(
                p_1,
                &raw mut (*this).compilation_info_,
                Isolate::GetTurboStatistics(isolate),
                &raw mut (*this).zone_stats_,
            );
            unique_ptr_TurbofanPipelineStatistics::reset_TurbofanPipelineStatistics_ptr(
                &raw mut (*this).pipeline_statistics_,
                p_1,
            );
        }
        let debug_name = (*this).code_assembler_state_.name_;
        if OptimizedCompilationInfo::trace_turbo_json(&raw const (*this).compilation_info_)
            || OptimizedCompilationInfo::trace_turbo_graph(&raw const (*this).compilation_info_)
        {
            rt::local!(tracing_scope, CodeTracer_StreamScope);
            CodeTracer_StreamScope::ctor(tracing_scope, TFPipelineData::GetCodeTracer(data));
            let _tracing_scope = rt::guard(tracing_scope);
            ostream::__Cr_op_shl_fn_54236(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                CodeTracer_StreamScope::stream(tracing_scope),
                                c"---------------------------------------------------\n".as_ptr(),
                            ),
                            c"Begin compiling ".as_ptr(),
                        ),
                        debug_name,
                    ),
                    c" using TurboFan".as_ptr(),
                ),
                Some(endl_i8_char_traits_i8),
            );
            if OptimizedCompilationInfo::trace_turbo_json(&raw const (*this).compilation_info_) {
                rt::local!(json_of, TurboJsonFile);
                TurboJsonFile::ctor(json_of, &raw mut (*this).compilation_info_, ios_base::trunc);
                let _json_of = rt::guard(json_of);
                op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c"{\"function\" : ".as_ptr());
                JsonPrintFunctionSource(
                    json_of as *mut ostream,
                    -1,
                    OptimizedCompilationInfo::GetDebugName(&raw const (*this).compilation_info_),
                    DirectHandle::<Script>::new(),
                    isolate,
                    DirectHandle::<SharedFunctionInfo>::new(),
                    false,
                );
                op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c",\n\"phases\":[".as_ptr());
            }
            if !PipelineImpl::Run_PrintGraphPhase_i8_array_ref(
                pipeline,
                c"V8.TFMachineCode".as_ptr() as *const [i8; 17],
            ) {
                return CompilationJob::FAILED;
            }
        }
        // Validate pgo profile.
        (*this).initial_graph_hash_ = ComputeInitialGraphHash_TFGraph(
            OptimizedCompilationInfo::builtin(&raw const (*this).compilation_info_),
            (*this).profile_data_,
            TFPipelineData::graph(data),
        );
        (*this).profile_data_ = ValidateProfileData(
            (*this).profile_data_,
            (*this).initial_graph_hash_,
            (*this).code_assembler_state_.name_,
        );
        TFPipelineData::set_profile_data(data, (*this).profile_data_);
        CompilationJob::SUCCEEDED
    }

    /// ExecuteJobImpl is implemented in subclasses, as pipelines differ between
    /// using Turbofan and Turboshaft.
    pub unsafe fn FinalizeJobImpl(this: *mut Self, isolate: *mut Isolate) -> CompilationJob_Status {
        let mut scope = HandleScope::new(isolate);
        let _scope = rt::guard(&raw mut scope);
        let code: Handle<Code> = CodeAssemblerTurboshaftCompilationJob::FinalizeCode(
            this as *mut CodeAssemblerTurboshaftCompilationJob,
            isolate,
        );
        (*this).code_assembler_state_.code_generated_ = true;
        __Cr_function_fn_101aa::__Cr_call_T_T_const_a418d(
            &raw const (*this).installer_,
            OptimizedCompilationInfo::builtin(&raw const (*this).compilation_info_),
            HandleScope::internal_CloseAndEscape_T_254_d0f9d::<Code>(&raw mut scope, code),
        );
        CompilationJob::SUCCEEDED
    }
}

pub static kBuiltinCompilationZoneName: rt::Const<[i8; 25]> = rt::Const::new(rt::chars(b"builtin-compilation-zone"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftAssemblerBuiltinCompilationJob {
    pub base: TurbofanCompilationJob,
    pub generator_: __Cr_function_fn_a4d7b,
    pub installer_: __Cr_function_fn_101aa,
    pub call_descriptor_builder_: __Cr_function_8eaa9<*mut Zone, *mut CallDescriptor>,
    pub bytecode_handler_data_: BytecodeHandlerData,
    pub name_: *const i8,
    pub zone_stats_: ZoneStats,
    pub zone_: ZoneWithName,
    pub compilation_info_: OptimizedCompilationInfo,
    pub data_: PipelineData,
    pub assembler_options_: AssemblerOptions,
    pub profile_data_: *const ProfileDataFromFile,
    pub initial_graph_hash_: i32,
    /// Conditionally allocated, depending on flags.
    pub jump_opt_: unique_ptr_JumpOptimizationInfo,
    pub pipeline_statistics_: unique_ptr_TurbofanPipelineStatistics,
    /// Used to deterministically order finalization.
    pub finalize_order_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftAssemblerBuiltinCompilationJob_vtable {
    pub destroy: unsafe fn(*mut TurboshaftAssemblerBuiltinCompilationJob),
    pub delete: unsafe fn(*mut TurboshaftAssemblerBuiltinCompilationJob),
    pub PrepareJobImpl: unsafe fn(*mut TurboshaftAssemblerBuiltinCompilationJob, *mut Isolate) -> CompilationJob_Status,
    pub ExecuteJobImpl: unsafe fn(
        *mut TurboshaftAssemblerBuiltinCompilationJob,
        *mut RuntimeCallStats,
        *mut LocalIsolate,
    ) -> CompilationJob_Status,
    pub FinalizeJobImpl:
        unsafe fn(*mut TurboshaftAssemblerBuiltinCompilationJob, *mut Isolate) -> CompilationJob_Status,
    pub FinalizeOrder: unsafe fn(*const TurboshaftAssemblerBuiltinCompilationJob) -> i32,
}

pub static TurboshaftAssemblerBuiltinCompilationJob_VTABLE: rt::Const<(
    rt::VTable<TurboshaftAssemblerBuiltinCompilationJob_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftAssemblerBuiltinCompilationJob_vtable {
        destroy: TurboshaftAssemblerBuiltinCompilationJob::dtor,
        delete: |p0| unsafe {
            TurboshaftAssemblerBuiltinCompilationJob::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        PrepareJobImpl: TurboshaftAssemblerBuiltinCompilationJob::PrepareJobImpl,
        ExecuteJobImpl: TurboshaftAssemblerBuiltinCompilationJob::ExecuteJobImpl,
        FinalizeJobImpl: TurboshaftAssemblerBuiltinCompilationJob::FinalizeJobImpl,
        FinalizeOrder: TurboshaftAssemblerBuiltinCompilationJob::FinalizeOrder,
    },
},));

impl TurboshaftAssemblerBuiltinCompilationJob {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_TurbofanPipelineStatistics::__Cr_dtor_cffd1(&raw mut (*this).pipeline_statistics_);
        unique_ptr_JumpOptimizationInfo::__Cr_dtor_1222d(&raw mut (*this).jump_opt_);
        PipelineData::dtor(&raw mut (*this).data_);
        OptimizedCompilationInfo::dtor(&raw mut (*this).compilation_info_);
        ZoneWithName::dtor(&raw mut (*this).zone_);
        ZoneStats::dtor(&raw mut (*this).zone_stats_);
        __Cr_function_8eaa9::<*mut Zone, *mut CallDescriptor>::__Cr_dtor_a0b5a(
            &raw mut (*this).call_descriptor_builder_,
        );
        __Cr_function_fn_101aa::__Cr_dtor_49a6a(&raw mut (*this).installer_);
        __Cr_function_fn_a4d7b::__Cr_dtor_78010(&raw mut (*this).generator_);
        TurbofanCompilationJob::dtor(this as *mut TurbofanCompilationJob);
    }

    #[inline]
    pub unsafe fn FinalizeOrder(this: *const Self) -> i32 { (*this).finalize_order_ }

    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        builtin: Builtin,
        generator: *mut __Cr_function_fn_a4d7b,
        installer: *mut __Cr_function_fn_101aa,
        assembler_options: *const AssemblerOptions,
        call_descriptor_builder: *mut __Cr_function_8eaa9<*mut Zone, *mut CallDescriptor>,
        code_kind: CodeKind,
        name: *const i8,
        bytecode_handler_data: BytecodeHandlerData,
        profile_data: *const ProfileDataFromFile,
        finalize_order: i32,
    ) {
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftAssemblerBuiltinCompilationJob_VTABLE.0.0.slots as *const rt::Table;
        TurbofanCompilationJob::ctor(
            this as *mut TurbofanCompilationJob,
            isolate,
            &raw mut (*this).compilation_info_,
            compilation_job_state::kReadyToPrepare,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftAssemblerBuiltinCompilationJob_VTABLE.0.0.slots as *const rt::Table;
        (*this).generator_ = __Cr_function_fn_a4d7b::__Cr_new_function_fn_ref_98821(generator);
        (*this).installer_ = __Cr_function_fn_101aa::__Cr_new_function_fn_ref_bbfc4(installer);
        (*this).call_descriptor_builder_ =
            __Cr_function_8eaa9::<*mut Zone, *mut CallDescriptor>::__Cr_new_function_fn_ref_ed6b6(
                call_descriptor_builder,
            );
        (*this).bytecode_handler_data_ = bytecode_handler_data;
        (*this).name_ = name;
        ZoneStats::ctor(&raw mut (*this).zone_stats_, Isolate::allocator(isolate));
        (*this).zone_ =
            ZoneWithName::new(&raw mut (*this).zone_stats_, kBuiltinCompilationZoneName.p() as *const i8, false);
        OptimizedCompilationInfo::ctor(
            &raw mut (*this).compilation_info_,
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(name),
            ZoneWithName::to_Zone_ptr(&raw mut (*this).zone_),
            code_kind,
            builtin::NoBuiltinId,
        );
        PipelineData::ctor(
            &raw mut (*this).data_,
            &raw mut (*this).zone_stats_,
            turboshaft_pipeline_kind::kTSABuiltin,
            isolate,
            &raw mut (*this).compilation_info_,
            assembler_options,
            kNoSourcePosition,
        );
        (*this).assembler_options_ = AssemblerOptions::new();
        (*this).profile_data_ = std::ptr::null::<ProfileDataFromFile>();
        (*this).initial_graph_hash_ = 0;
        (*this).jump_opt_ = unique_ptr_JumpOptimizationInfo::new_165(if Self::ShouldOptimizeJumps(this, isolate) {
            let p_1 = rt::operator_new(size_of::<JumpOptimizationInfo>()) as *mut JumpOptimizationInfo;
            *p_1 = rt::zeroed!(JumpOptimizationInfo);
            JumpOptimizationInfo::ctor(p_1);
            p_1
        } else {
            std::ptr::null_mut::<JumpOptimizationInfo>()
        });
        (*this).pipeline_statistics_ = unique_ptr_TurbofanPipelineStatistics::new_157();
        (*this).finalize_order_ = finalize_order;
        OptimizedCompilationInfo::set_builtin(&raw mut (*this).compilation_info_, builtin);
    }

    pub unsafe fn PrepareJobImpl(this: *mut Self, isolate: *mut Isolate) -> CompilationJob_Status {
        let call_descriptor = __Cr_function_8eaa9::<*mut Zone, *mut CallDescriptor>::__Cr_call_T_const_a7ced(
            &raw const (*this).call_descriptor_builder_,
            ZoneWithName::to_Zone_ptr(&raw mut (*this).zone_),
        );
        let linkage = Linkage::new(call_descriptor);
        {
            // Work around that the PersistentHandlesScope inside CompilationHandleScope
            // requires there to be at least one handle.
            let _handle_scope = rt::scoped(HandleScope::new(isolate));
            DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new(Isolate::heap(isolate)).empty_string().base.base.base,
                ),
                isolate,
            );
            rt::local!(compilation_scope, CompilationHandleScope);
            CompilationHandleScope::ctor(compilation_scope, isolate, &raw mut (*this).compilation_info_);
            let _compilation_scope = rt::guard(compilation_scope);
            PipelineData::InitializeBuiltinComponent(
                &raw mut (*this).data_,
                call_descriptor,
                __Cr_optional_15d95::<BytecodeHandlerData>::__Cr_new_T_389_124fd((*this).bytecode_handler_data_),
            );
            PipelineData::InitializeGraphComponent(
                &raw mut (*this).data_,
                std::ptr::null_mut::<SourcePositionTable>(),
                graph_origin::kPureTurboshaft,
            );
            let mut temp_zone = ZoneWithName::new(&raw mut (*this).zone_stats_, kTempZoneName.p() as *const i8, false);
            let _temp_zone = rt::guard(&raw mut temp_zone);
            __Cr_function_fn_a4d7b::call(
                &raw const (*this).generator_,
                &raw mut (*this).data_,
                isolate,
                PipelineData::graph(&raw const (*this).data_),
                ZoneWithName::to_Zone_ptr(&raw mut temp_zone),
            );
        }
        let _pipeline_scope = rt::scoped(PipelineJobScope::new(
            &raw mut (*this).data_,
            Counters::runtime_call_stats(Isolate::counters(isolate)),
        ));
        if (*v8_flags.p()).turbo_stats.to_bool() || (*v8_flags.p()).turbo_stats_nvp.to_bool() {
            let p_1 = Malloced::op_new(size_of::<TurbofanPipelineStatistics>()) as *mut TurbofanPipelineStatistics;
            TurbofanPipelineStatistics::ctor(
                p_1,
                &raw mut (*this).compilation_info_,
                Isolate::GetTurboStatistics(isolate),
                &raw mut (*this).zone_stats_,
            );
            unique_ptr_TurbofanPipelineStatistics::reset_TurbofanPipelineStatistics_ptr(
                &raw mut (*this).pipeline_statistics_,
                p_1,
            );
        }
        let mut turboshaft_pipeline = BuiltinPipeline::new(&raw mut (*this).data_, &raw const linkage);
        let _turboshaft_pipeline = rt::guard(&raw mut turboshaft_pipeline);
        if OptimizedCompilationInfo::trace_turbo_graph(&raw const (*this).compilation_info_)
            || OptimizedCompilationInfo::trace_turbo_json(&raw const (*this).compilation_info_)
        {
            rt::local!(tracing_scope, CodeTracer_StreamScope);
            CodeTracer_StreamScope::ctor(tracing_scope, PipelineData::GetCodeTracer(&raw const (*this).data_));
            let _tracing_scope = rt::guard(tracing_scope);
            ostream::__Cr_op_shl_fn_54236(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                CodeTracer_StreamScope::stream(tracing_scope),
                                c"---------------------------------------------------\n".as_ptr(),
                            ),
                            c"Begin compiling method ".as_ptr(),
                        ),
                        (*this).name_,
                    ),
                    c" using TurboFan".as_ptr(),
                ),
                Some(endl_i8_char_traits_i8),
            );
            if OptimizedCompilationInfo::trace_turbo_json(&raw const (*this).compilation_info_) {
                rt::local!(json_of, TurboJsonFile);
                TurboJsonFile::ctor(json_of, &raw mut (*this).compilation_info_, ios_base::trunc);
                let _json_of = rt::guard(json_of);
                op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c"{\"function\" : ".as_ptr());
                JsonPrintFunctionSource(
                    json_of as *mut ostream,
                    -1,
                    OptimizedCompilationInfo::GetDebugName(&raw const (*this).compilation_info_),
                    DirectHandle::<Script>::new(),
                    isolate,
                    DirectHandle::<SharedFunctionInfo>::new(),
                    false,
                );
                op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c",\n\"phases\":[".as_ptr());
            }
            rt::local!(name_buffer, string);
            string::ctor_0(name_buffer, c"TSA: ".as_ptr(), rt::zeroed!(allocator<i8>));
            let _name_buffer = rt::guard(name_buffer);
            string::op_add_assign_i8_ptr(name_buffer, (*this).name_);
            crate::src::compiler::turboshaft::pipelines::Pipeline::PrintGraph(
                &raw mut turboshaft_pipeline.base,
                string::__Cr_c_str_const_e0295(name_buffer),
            );
        }
        // Validate pgo profile.
        (*this).initial_graph_hash_ = ComputeInitialGraphHash_Graph(
            OptimizedCompilationInfo::builtin(&raw const (*this).compilation_info_),
            (*this).profile_data_,
            PipelineData::graph(&raw const (*this).data_),
        );
        (*this).profile_data_ = ValidateProfileData((*this).profile_data_, (*this).initial_graph_hash_, (*this).name_);
        CompilationJob::SUCCEEDED
    }

    pub unsafe fn ExecuteJobImpl(
        this: *mut Self,
        stats: *mut RuntimeCallStats,
        local_isolate: *mut LocalIsolate,
    ) -> CompilationJob_Status {
        // TODO(nicohartmann): Get rid of const_cast<> once CallDescriptors apply
        // proper const-correctness.
        let call_descriptor = PipelineData::builtin_call_descriptor(&raw const (*this).data_);
        let mut linkage = Linkage::new(call_descriptor as *mut CallDescriptor);
        let mut pipeline = BuiltinPipeline::new(&raw mut (*this).data_, &raw const linkage);
        let _pipeline = rt::guard(&raw mut pipeline);
        BuiltinPipeline::OptimizeBuiltin(&raw mut pipeline);
        rt::check!(
            crate::src::compiler::turboshaft::pipelines::Pipeline::GenerateCode_Linkage_ptr(
                &raw mut pipeline.base,
                &raw mut linkage,
                shared_ptr::<OsrHelper, *mut OsrHelper>::__Cr_new_mutrtcvoid_870db(std::ptr::null_mut::<rt::c_void>()),
                (*this).jump_opt_.get(),
                (*this).profile_data_,
                (*this).initial_graph_hash_
            ),
            V8_Fatal,
            c"pipeline.GenerateCode(&linkage, nullptr, jump_opt_.get(), profile_data_, initial_graph_hash_)"
        );
        CompilationJob::SUCCEEDED
    }

    pub unsafe fn FinalizeJobImpl(this: *mut Self, isolate: *mut Isolate) -> CompilationJob_Status {
        let mut scope = HandleScope::new(isolate);
        let _scope = rt::guard(&raw mut scope);
        let code = Self::FinalizeCode(this, isolate);
        __Cr_function_fn_101aa::__Cr_call_T_T_const_a418d(
            &raw const (*this).installer_,
            OptimizedCompilationInfo::builtin(&raw const (*this).compilation_info_),
            HandleScope::internal_CloseAndEscape_T_254_d0f9d::<Code>(&raw mut scope, code),
        );
        CompilationJob::SUCCEEDED
    }

    pub unsafe fn ShouldOptimizeJumps(this: *mut Self, isolate: *mut Isolate) -> bool {
        Isolate::serializer_enabled(isolate)
            && (*v8_flags.p()).turbo_rewrite_far_jumps.to_bool()
            && !(*v8_flags.p()).turbo_profiling.to_bool()
            && (*v8_flags.p()).dump_builtins_hashes_to_file.to_i8_ptr().is_null()
    }

    pub unsafe fn FinalizeCode(this: *mut Self, isolate: *mut Isolate) -> Handle<Code> {
        let _scope = rt::scoped(PipelineJobScope::new(
            &raw mut (*this).data_,
            Counters::runtime_call_stats(Isolate::counters(isolate)),
        ));
        let mut turboshaft_pipeline =
            crate::src::compiler::turboshaft::pipelines::Pipeline::new(&raw mut (*this).data_, kNoLinkage);
        let _turboshaft_pipeline = rt::guard(&raw mut turboshaft_pipeline);
        rt::local!(tracing_scope, ContextualVariable_Scope<Tracing, Tracing>);
        ContextualVariable_Scope::<Tracing, Tracing>::ctor_OptimizedCompilationInfo_ptr(
            tracing_scope,
            &raw mut (*this).compilation_info_,
        );
        let _tracing_scope = rt::guard(tracing_scope);
        crate::src::compiler::turboshaft::pipelines::Pipeline::FinalizeCode(&raw mut turboshaft_pipeline, true)
            .ToHandleChecked()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTurboshaftCompilationJob {
    pub base: CodeAssemblerCompilationJob,
    /// Initialized after CSA generates the graph in PrepareJobImpl.
    pub pipeline_:
        __Cr_optional_695cf<CodeAssemblerCompilationJob_TFDataAndPipeline, __optional_move_base_TFDataAndPipeline_0>,
    pub turboshaft_data_: __Cr_optional_695cf<PipelineData, __optional_move_base_PipelineData_0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeAssemblerTurboshaftCompilationJob_vtable {
    pub destroy: unsafe fn(*mut CodeAssemblerTurboshaftCompilationJob),
    pub delete: unsafe fn(*mut CodeAssemblerTurboshaftCompilationJob),
    pub PrepareJobImpl: unsafe fn(*mut CodeAssemblerTurboshaftCompilationJob, *mut Isolate) -> CompilationJob_Status,
    pub ExecuteJobImpl: unsafe fn(
        *mut CodeAssemblerTurboshaftCompilationJob,
        *mut RuntimeCallStats,
        *mut LocalIsolate,
    ) -> CompilationJob_Status,
    pub FinalizeJobImpl: unsafe fn(*mut CodeAssemblerTurboshaftCompilationJob, *mut Isolate) -> CompilationJob_Status,
    pub FinalizeOrder: unsafe fn(*const CodeAssemblerTurboshaftCompilationJob) -> i32,
    pub EmplacePipeline: unsafe fn(*mut CodeAssemblerTurboshaftCompilationJob, *mut Isolate) -> *mut PipelineImpl,
    pub FinalizeCode: unsafe fn(*mut CodeAssemblerTurboshaftCompilationJob, *mut Isolate) -> Handle<Code>,
}

pub static CodeAssemblerTurboshaftCompilationJob_VTABLE: rt::Const<(
    rt::VTable<CodeAssemblerTurboshaftCompilationJob_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeAssemblerTurboshaftCompilationJob_vtable {
        destroy: CodeAssemblerTurboshaftCompilationJob::dtor,
        delete: |p0| unsafe {
            CodeAssemblerTurboshaftCompilationJob::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        PrepareJobImpl: |p0, p1| unsafe {
            CodeAssemblerCompilationJob::PrepareJobImpl(p0 as *mut CodeAssemblerCompilationJob, p1)
        },
        ExecuteJobImpl: CodeAssemblerTurboshaftCompilationJob::ExecuteJobImpl,
        FinalizeJobImpl: |p0, p1| unsafe {
            CodeAssemblerCompilationJob::FinalizeJobImpl(p0 as *mut CodeAssemblerCompilationJob, p1)
        },
        FinalizeOrder: |p0| unsafe {
            CodeAssemblerCompilationJob::FinalizeOrder(p0 as *const CodeAssemblerCompilationJob)
        },
        EmplacePipeline: CodeAssemblerTurboshaftCompilationJob::EmplacePipeline,
        FinalizeCode: CodeAssemblerTurboshaftCompilationJob::FinalizeCode,
    },
},));

impl CodeAssemblerTurboshaftCompilationJob {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        p1: *mut Isolate,
        p2: Builtin,
        p3: *mut __Cr_function_703b7<*const __policy_storage, *mut CodeAssemblerState>,
        p4: *mut __Cr_function_fn_101aa,
        p5: *const AssemblerOptions,
        p6: *mut __Cr_function_8eaa9<*mut Zone, *mut CallDescriptor>,
        p7: CodeKind,
        p8: *const i8,
        p9: *const ProfileDataFromFile,
        p10: i32,
    ) {
        CodeAssemblerCompilationJob::ctor(
            this as *mut CodeAssemblerCompilationJob,
            p1,
            p2,
            p3,
            p4,
            p5,
            p6,
            p7,
            p8,
            p9,
            p10,
        );
        *(this as *mut *const rt::Table) =
            &raw const CodeAssemblerTurboshaftCompilationJob_VTABLE.0.0.slots as *const rt::Table;
        __Cr_optional_695cf::<CodeAssemblerCompilationJob_TFDataAndPipeline, __optional_move_base_TFDataAndPipeline_0>::ctor(&raw mut (*this).pipeline_);
        __Cr_optional_695cf::<PipelineData, __optional_move_base_PipelineData_0>::ctor(
            &raw mut (*this).turboshaft_data_,
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_695cf::<PipelineData, __optional_move_base_PipelineData_0>::__Cr_dtor_ff6c3(
            &raw mut (*this).turboshaft_data_,
        );
        __Cr_optional_695cf::<CodeAssemblerCompilationJob_TFDataAndPipeline, __optional_move_base_TFDataAndPipeline_0>::__Cr_dtor_e6a1d(&raw mut (*this).pipeline_);
        CodeAssemblerCompilationJob::dtor(this as *mut CodeAssemblerCompilationJob);
    }

    pub unsafe fn EmplacePipeline(this: *mut Self, mut isolate: *mut Isolate) -> *mut PipelineImpl {
        __Cr_optional_695cf::<CodeAssemblerCompilationJob_TFDataAndPipeline, __optional_move_base_TFDataAndPipeline_0>::emplace_6150(&raw mut (*this).pipeline_, &mut { this });
        __Cr_optional_695cf::<PipelineData, __optional_move_base_PipelineData_0>::emplace_ZoneStats_ptr_4c2c(
            &raw mut (*this).turboshaft_data_,
            &mut TFPipelineData::zone_stats(
                &raw const (*__Cr_optional_695cf::<
                    CodeAssemblerCompilationJob_TFDataAndPipeline,
                    __optional_move_base_TFDataAndPipeline_0,
                >::__Cr_op_arrow_f3827(&raw mut (*this).pipeline_))
                .data,
            ),
            &mut turboshaft_pipeline_kind::kCSA,
            &raw mut isolate,
            &mut TFPipelineData::info(
                &raw const (*__Cr_optional_695cf::<
                    CodeAssemblerCompilationJob_TFDataAndPipeline,
                    __optional_move_base_TFDataAndPipeline_0,
                >::__Cr_op_arrow_f3827(&raw mut (*this).pipeline_))
                .data,
            ),
            &raw mut (*this).base.assembler_options_,
            &mut TFPipelineData::start_source_position(
                &raw const (*__Cr_optional_695cf::<
                    CodeAssemblerCompilationJob_TFDataAndPipeline,
                    __optional_move_base_TFDataAndPipeline_0,
                >::__Cr_op_arrow_f3827(&raw mut (*this).pipeline_))
                .data,
            ),
        );
        &raw mut (*__Cr_optional_695cf::<
            CodeAssemblerCompilationJob_TFDataAndPipeline,
            __optional_move_base_TFDataAndPipeline_0,
        >::__Cr_op_arrow_f3827(&raw mut (*this).pipeline_))
        .pipeline
    }

    pub unsafe fn ExecuteJobImpl(
        this: *mut Self,
        stats: *mut RuntimeCallStats,
        local_isolate: *mut LocalIsolate,
    ) -> CompilationJob_Status {
        if !PipelineImpl::ComputeScheduledGraph(
            &raw mut (*__Cr_optional_695cf::<
                CodeAssemblerCompilationJob_TFDataAndPipeline,
                __optional_move_base_TFDataAndPipeline_0,
            >::__Cr_op_arrow_f3827(&raw mut (*this).pipeline_))
            .pipeline,
        ) {
            return CompilationJob::FAILED;
        }
        let call_descriptor = RawMachineAssembler::call_descriptor(CodeAssemblerCompilationJob::raw_assembler(
            this as *mut CodeAssemblerCompilationJob,
        ));
        let mut linkage = Linkage::new(call_descriptor);
        let mut turboshaft_pipeline = BuiltinPipeline::new(
            __Cr_optional_695cf::<PipelineData, __optional_move_base_PipelineData_0>::__Cr_value_cbd4b(
                &raw mut (*this).turboshaft_data_,
            ),
            &raw const linkage,
        );
        let _turboshaft_pipeline = rt::guard(&raw mut turboshaft_pipeline);
        rt::check!(
            crate::src::compiler::turboshaft::pipelines::Pipeline::CreateGraphFromTurbofan(
                &raw mut turboshaft_pipeline.base,
                &raw mut (*__Cr_optional_695cf::<
                    CodeAssemblerCompilationJob_TFDataAndPipeline,
                    __optional_move_base_TFDataAndPipeline_0,
                >::__Cr_op_arrow_f3827(&raw mut (*this).pipeline_))
                .data,
                &raw mut linkage
            ),
            V8_Fatal,
            c"turboshaft_pipeline.CreateGraphFromTurbofan(&pipeline_->data, &linkage)"
        );
        BuiltinPipeline::OptimizeBuiltin(&raw mut turboshaft_pipeline);
        rt::check!(
            __Cr_op_eq_T_mutrtcvoid_1005_5d793::<OsrHelper>(
                rt::scoped(TFPipelineData::osr_helper_ptr(
                    &raw const (*__Cr_optional_695cf::<
                        CodeAssemblerCompilationJob_TFDataAndPipeline,
                        __optional_move_base_TFDataAndPipeline_0,
                    >::__Cr_op_arrow_f3827(&raw mut (*this).pipeline_))
                    .data
                ))
                .0,
                std::ptr::null_mut::<rt::c_void>()
            ),
            V8_Fatal,
            c"(pipeline_->data.osr_helper_ptr()) == nullptr"
        );
        rt::check!(crate::src::compiler::turboshaft::pipelines::Pipeline::GenerateCode_Linkage_ptr(&raw mut turboshaft_pipeline.base, &raw mut linkage, TFPipelineData::osr_helper_ptr(&raw const (*__Cr_optional_695cf::<CodeAssemblerCompilationJob_TFDataAndPipeline, __optional_move_base_TFDataAndPipeline_0>::__Cr_op_arrow_f3827(&raw mut (*this).pipeline_)).data), (*this).base.jump_opt_.get(), (*this).base.profile_data_, (*this).base.initial_graph_hash_), V8_Fatal, c"turboshaft_pipeline.GenerateCode( &linkage, pipeline_->data.osr_helper_ptr(), jump_opt_.get(), profile_data_, initial_graph_hash_)");
        CompilationJob::SUCCEEDED
    }

    pub unsafe fn FinalizeCode(this: *mut Self, isolate: *mut Isolate) -> Handle<Code> {
        let _scope = rt::scoped(PipelineJobScope::new_TFPipelineData_ptr(
            &raw mut (*__Cr_optional_695cf::<
                CodeAssemblerCompilationJob_TFDataAndPipeline,
                __optional_move_base_TFDataAndPipeline_0,
            >::__Cr_op_arrow_f3827(&raw mut (*this).pipeline_))
            .data,
            Counters::runtime_call_stats(Isolate::counters(isolate)),
        ));
        let mut turboshaft_pipeline = crate::src::compiler::turboshaft::pipelines::Pipeline::new(
            __Cr_optional_695cf::<PipelineData, __optional_move_base_PipelineData_0>::__Cr_value_cbd4b(
                &raw mut (*this).turboshaft_data_,
            ),
            kNoLinkage,
        );
        let _turboshaft_pipeline = rt::guard(&raw mut turboshaft_pipeline);
        rt::local!(tracing_scope, ContextualVariable_Scope<Tracing, Tracing>);
        ContextualVariable_Scope::<Tracing, Tracing>::ctor_OptimizedCompilationInfo_ptr(
            tracing_scope,
            TFPipelineData::info(
                &raw const (*__Cr_optional_695cf::<
                    CodeAssemblerCompilationJob_TFDataAndPipeline,
                    __optional_move_base_TFDataAndPipeline_0,
                >::__Cr_op_arrow_f3827(&raw mut (*this).pipeline_))
                .data,
            ),
        );
        let _tracing_scope = rt::guard(tracing_scope);
        crate::src::compiler::turboshaft::pipelines::Pipeline::FinalizeCode(&raw mut turboshaft_pipeline, true)
            .ToHandleChecked()
    }
}

impl Pipeline {
    pub unsafe fn NewCSLinkageCodeStubBuiltinCompilationJob(
        isolate: *mut Isolate,
        builtin: Builtin,
        generator: *mut __Cr_function_703b7<*const __policy_storage, *mut CodeAssemblerState>,
        installer: *mut __Cr_function_fn_101aa,
        assembler_options: *const AssemblerOptions,
        interface_descriptor: CallDescriptors_Key,
        mut name: *const i8,
        mut profile_data: *const ProfileDataFromFile,
        mut finalize_order: i32,
    ) -> unique_ptr_TurbofanCompilationJob {
        let mut get_call_descriptor =
            Pipeline_NewCSLinkageCodeStubBuiltinCompilationJob_Lambda { interface_descriptor };
        unique_ptr_TurbofanCompilationJob::__Cr_new_T_192_5224d::<CodeAssemblerTurboshaftCompilationJob>(
            &mut rt::scoped(make_unique_77d7(
                isolate,
                builtin,
                generator,
                installer,
                assembler_options,
                &raw mut get_call_descriptor,
                &mut code_kind::BUILTIN,
                &raw mut name,
                &raw mut profile_data,
                &raw mut finalize_order,
            ))
            .0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pipeline_NewCSLinkageCodeStubBuiltinCompilationJob_Lambda {
    pub interface_descriptor: CallDescriptors_Key,
}

impl Pipeline_NewCSLinkageCodeStubBuiltinCompilationJob_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, zone: *mut Zone) -> *mut CallDescriptor {
        let descriptor = CallInterfaceDescriptor::new((*this).interface_descriptor);
        // Ensure descriptor is already initialized.
        Linkage::GetStubCallDescriptor(
            zone,
            &raw const descriptor,
            descriptor.GetStackParameterCount(),
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
            stub_call_mode::kCallCodeObject,
        )
    }
}

impl Pipeline {
    pub unsafe fn NewJSLinkageCodeStubBuiltinCompilationJob(
        isolate: *mut Isolate,
        builtin: Builtin,
        generator: *mut __Cr_function_703b7<*const __policy_storage, *mut CodeAssemblerState>,
        installer: *mut __Cr_function_fn_101aa,
        assembler_options: *const AssemblerOptions,
        argc: i32,
        mut name: *const i8,
        mut profile_data: *const ProfileDataFromFile,
        mut finalize_order: i32,
    ) -> unique_ptr_TurbofanCompilationJob {
        let mut get_call_descriptor = Pipeline_NewJSLinkageCodeStubBuiltinCompilationJob_Lambda { argc };
        unique_ptr_TurbofanCompilationJob::__Cr_new_T_192_5224d::<CodeAssemblerTurboshaftCompilationJob>(
            &mut rt::scoped(make_unique_ba0c(
                isolate,
                builtin,
                generator,
                installer,
                assembler_options,
                &raw mut get_call_descriptor,
                &mut code_kind::BUILTIN,
                &raw mut name,
                &raw mut profile_data,
                &raw mut finalize_order,
            ))
            .0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pipeline_NewJSLinkageCodeStubBuiltinCompilationJob_Lambda {
    pub argc: i32,
}

impl Pipeline_NewJSLinkageCodeStubBuiltinCompilationJob_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, zone: *mut Zone) -> *mut CallDescriptor {
        Linkage::GetJSCallDescriptor(
            zone,
            false,
            (*this).argc,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
        )
    }
}

impl Pipeline {
    pub unsafe fn NewBytecodeHandlerCompilationJob(
        isolate: *mut Isolate,
        builtin: Builtin,
        generator: *mut __Cr_function_703b7<*const __policy_storage, *mut CodeAssemblerState>,
        installer: *mut __Cr_function_fn_101aa,
        assembler_options: *const AssemblerOptions,
        mut name: *const i8,
        mut profile_data: *const ProfileDataFromFile,
        mut finalize_order: i32,
    ) -> unique_ptr_TurbofanCompilationJob {
        let mut get_call_descriptor = Pipeline_NewBytecodeHandlerCompilationJob_Lambda { _empty: 0 };
        unique_ptr_TurbofanCompilationJob::__Cr_new_T_192_5224d::<CodeAssemblerTurboshaftCompilationJob>(
            &mut rt::scoped(make_unique_9fc2(
                isolate,
                builtin,
                generator,
                installer,
                assembler_options,
                &raw mut get_call_descriptor,
                &mut code_kind::BYTECODE_HANDLER,
                &raw mut name,
                &raw mut profile_data,
                &raw mut finalize_order,
            ))
            .0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pipeline_NewBytecodeHandlerCompilationJob_Lambda {
    pub _empty: u8,
}

impl Pipeline_NewBytecodeHandlerCompilationJob_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, zone: *mut Zone) -> *mut CallDescriptor {
        let descriptor = InterpreterDispatchDescriptor::new();
        Linkage::GetStubCallDescriptor(
            zone,
            &raw const descriptor.base.base,
            StaticCallInterfaceDescriptor::<InterpreterDispatchDescriptor>::internal_GetStackParameterCount_7f5a3(),
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
            stub_call_mode::kCallCodeObject,
        )
    }
}

impl Pipeline {
    pub unsafe fn NewBytecodeHandlerCompilationJobTSA(
        isolate: *mut Isolate,
        builtin: Builtin,
        generator: *mut __Cr_function_fn_a4d7b,
        installer: *mut __Cr_function_fn_101aa,
        assembler_options: *const AssemblerOptions,
        mut name: *const i8,
        mut bytecode_handler_data: BytecodeHandlerData,
        mut profile_data: *const ProfileDataFromFile,
        mut finalize_order: i32,
    ) -> unique_ptr_TurbofanCompilationJob {
        let mut get_call_descriptor = Pipeline_NewBytecodeHandlerCompilationJobTSA_Lambda { _empty: 0 };
        unique_ptr_TurbofanCompilationJob::__Cr_new_T_192_5224d::<TurboshaftAssemblerBuiltinCompilationJob>(
            &mut rt::scoped(make_unique_16fa(
                isolate,
                builtin,
                generator,
                installer,
                assembler_options,
                &raw mut get_call_descriptor,
                &mut code_kind::BYTECODE_HANDLER,
                &raw mut name,
                &raw mut bytecode_handler_data,
                &raw mut profile_data,
                &raw mut finalize_order,
            ))
            .0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pipeline_NewBytecodeHandlerCompilationJobTSA_Lambda {
    pub _empty: u8,
}

impl Pipeline_NewBytecodeHandlerCompilationJobTSA_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, zone: *mut Zone) -> *mut CallDescriptor {
        let descriptor = InterpreterDispatchDescriptor::new();
        Linkage::GetStubCallDescriptor(
            zone,
            &raw const descriptor.base.base,
            StaticCallInterfaceDescriptor::<InterpreterDispatchDescriptor>::internal_GetStackParameterCount_7f5a3(),
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
            stub_call_mode::kCallCodeObject,
        )
    }
}

impl CodeAssemblerCompilationJob {
    pub unsafe fn NewJobForTesting(
        isolate: *mut Isolate,
        builtin: Builtin,
        generator: *mut __Cr_function_703b7<*const __policy_storage, *mut CodeAssemblerState>,
        installer: *mut __Cr_function_fn_101aa,
        get_call_descriptor: *mut __Cr_function_8eaa9<*mut Zone, *mut CallDescriptor>,
        mut code_kind: CodeKind,
        mut name: *const i8,
    ) -> unique_ptr_CodeAssemblerCompilationJob {
        let mut assembler_options = AssemblerOptions::Default_(isolate);
        unique_ptr_CodeAssemblerCompilationJob::__Cr_new_T_192_5224d::<CodeAssemblerTurboshaftCompilationJob>(
            &mut rt::scoped(make_unique_1c52(
                isolate,
                builtin,
                generator,
                installer,
                &raw mut assembler_options,
                get_call_descriptor,
                &raw mut code_kind,
                &raw mut name,
                &mut std::ptr::null_mut::<rt::c_void>(),
                &mut -1,
            ))
            .0,
        )
    }
}

impl Pipeline {
    pub unsafe fn GenerateCodeForTurboshaftBuiltin(
        turboshaft_data: *mut PipelineData,
        call_descriptor: *mut CallDescriptor,
        builtin: Builtin,
        debug_name: *const i8,
        mut profile_data: *const ProfileDataFromFile,
    ) -> MaybeHandle<Code> {
        let isolate = PipelineData::isolate(turboshaft_data);
        let mut linkage = Linkage::new(call_descriptor);
        // Initialize JumpOptimizationInfo if required.
        rt::local!(jump_opt, JumpOptimizationInfo);
        JumpOptimizationInfo::ctor(jump_opt);
        let _jump_opt = rt::guard(jump_opt);
        let should_optimize_jumps = Isolate::serializer_enabled(isolate)
            && (*v8_flags.p()).turbo_rewrite_far_jumps.to_bool()
            && !(*v8_flags.p()).turbo_profiling.to_bool()
            && (*v8_flags.p()).dump_builtins_hashes_to_file.to_i8_ptr().is_null();
        let jump_optimization_info: *mut JumpOptimizationInfo =
            if should_optimize_jumps { jump_opt } else { std::ptr::null_mut::<JumpOptimizationInfo>() };
        let _scope = rt::scoped(PipelineJobScope::new(
            turboshaft_data,
            Counters::runtime_call_stats(Isolate::counters(isolate)),
        ));
        let _pipeline_statistics =
            rt::scoped(unique_ptr_TurbofanPipelineStatistics::new_165(CreatePipelineStatistics(
                DirectHandle::<Script>::internal_new_T_674_f08ef(Handle::<Script>::null()),
                PipelineData::info(turboshaft_data),
                isolate,
                PipelineData::zone_stats(turboshaft_data),
            )));
        let mut turboshaft_pipeline = BuiltinPipeline::new(turboshaft_data, &raw const linkage);
        let _turboshaft_pipeline = rt::guard(&raw mut turboshaft_pipeline);
        let info = PipelineData::info(turboshaft_data);
        if OptimizedCompilationInfo::trace_turbo_graph(info) || OptimizedCompilationInfo::trace_turbo_json(info) {
            rt::local!(name_buffer, string);
            string::ctor_0(name_buffer, c"TSA: ".as_ptr(), rt::zeroed!(allocator<i8>));
            let _name_buffer = rt::guard(name_buffer);
            string::op_add_assign_i8_ptr(name_buffer, debug_name);
            crate::src::compiler::turboshaft::pipelines::Pipeline::PrintGraph(
                &raw mut turboshaft_pipeline.base,
                string::__Cr_c_str_const_e0295(name_buffer),
            );
        }
        // Validate pgo profile.
        let initial_graph_hash =
            ComputeInitialGraphHash_Graph(builtin, profile_data, PipelineData::graph(turboshaft_data));
        profile_data = ValidateProfileData(profile_data, initial_graph_hash, debug_name);
        BuiltinPipeline::OptimizeBuiltin(&raw mut turboshaft_pipeline);
        rt::check!(
            crate::src::compiler::turboshaft::pipelines::Pipeline::GenerateCode_Linkage_ptr(
                &raw mut turboshaft_pipeline.base,
                &raw mut linkage,
                shared_ptr::<OsrHelper, *mut OsrHelper>::__Cr_new_2f63b(),
                jump_optimization_info,
                profile_data,
                initial_graph_hash
            ),
            V8_Fatal,
            c"turboshaft_pipeline.GenerateCode(&linkage, {}, jump_optimization_info, profile_data, initial_graph_hash)"
        );
        crate::src::compiler::turboshaft::pipelines::Pipeline::FinalizeCode(&raw mut turboshaft_pipeline.base, true)
    }

    pub unsafe fn GenerateCodeForTesting_PipelineData_ptr(
        turboshaft_data: *mut PipelineData,
        call_descriptor: *mut CallDescriptor,
        debug_name: *const i8,
    ) -> MaybeHandle<Code> {
        let isolate = PipelineData::isolate(turboshaft_data);
        let mut linkage = Linkage::new(call_descriptor);
        let _scope = rt::scoped(PipelineJobScope::new(
            turboshaft_data,
            Counters::runtime_call_stats(Isolate::counters(isolate)),
        ));
        let _pipeline_statistics =
            rt::scoped(unique_ptr_TurbofanPipelineStatistics::new_165(CreatePipelineStatistics(
                DirectHandle::<Script>::internal_new_T_674_f08ef(Handle::<Script>::null()),
                PipelineData::info(turboshaft_data),
                isolate,
                PipelineData::zone_stats(turboshaft_data),
            )));
        let mut turboshaft_pipeline = BuiltinPipeline::new(turboshaft_data, &raw const linkage);
        let _turboshaft_pipeline = rt::guard(&raw mut turboshaft_pipeline);
        let info = PipelineData::info(turboshaft_data);
        if OptimizedCompilationInfo::trace_turbo_graph(info) || OptimizedCompilationInfo::trace_turbo_json(info) {
            rt::local!(name_buffer, string);
            string::ctor_0(name_buffer, c"Testing: ".as_ptr(), rt::zeroed!(allocator<i8>));
            let _name_buffer = rt::guard(name_buffer);
            string::op_add_assign_i8_ptr(name_buffer, debug_name);
            crate::src::compiler::turboshaft::pipelines::Pipeline::PrintGraph(
                &raw mut turboshaft_pipeline.base,
                string::__Cr_c_str_const_e0295(name_buffer),
            );
        }
        BuiltinPipeline::OptimizeBuiltin(&raw mut turboshaft_pipeline);
        rt::check!(
            crate::src::compiler::turboshaft::pipelines::Pipeline::GenerateCode_Linkage_ptr(
                &raw mut turboshaft_pipeline.base,
                &raw mut linkage,
                shared_ptr::<OsrHelper, *mut OsrHelper>::__Cr_new_2f63b(),
                std::ptr::null_mut::<JumpOptimizationInfo>(),
                std::ptr::null::<ProfileDataFromFile>(),
                0
            ),
            V8_Fatal,
            c"turboshaft_pipeline.GenerateCode(&linkage, {}, nullptr, nullptr, 0)"
        );
        crate::src::compiler::turboshaft::pipelines::Pipeline::FinalizeCode(&raw mut turboshaft_pipeline.base, true)
    }
}

pub unsafe fn WrapperCompilationResult(
    ret: *mut WasmCompilationResult,
    code_generator: *mut CodeGenerator,
    call_descriptor: *mut CallDescriptor,
    kind: CodeKind,
) {
    WasmCompilationResult::ctor(ret);
    let _result = rt::guard(ret);
    Assembler::GetCode_LocalIsolate_ptr_CodeDesc_ptr_SafepointTableBui(
        CodeGenerator::masm(code_generator) as *mut Assembler,
        std::ptr::null_mut::<LocalIsolate>(),
        &raw mut (*ret).code_desc,
        CodeGenerator::safepoint_table_builder(code_generator) as *mut SafepointTableBuilderBase,
        CodeGenerator::handler_table_offset(code_generator) as i32,
    );
    unique_ptr_AssemblerBuffer::op_assign_unique_ptr_AssemblerBuffer_ref(
        &raw mut (*ret).instr_buffer,
        &mut rt::scoped(AssemblerBase::ReleaseBuffer(CodeGenerator::masm(code_generator) as *mut AssemblerBase)).0,
    );
    {
        rt::temp!(t_1, UniqueArray<u8, *mut u8>);
        CodeGenerator::GetSourcePositionTable(t_1.p(), code_generator);
        UniqueArray::<u8, *mut u8>::base_op_assign_T_85_a9415(&raw mut (*ret).source_positions, t_1.live());
    }
    {
        rt::temp!(t_2, UniqueArray<u8, *mut u8>);
        CodeGenerator::GetTrappingInstructionsData(t_2.p(), code_generator);
        UniqueArray::<u8, *mut u8>::base_op_assign_T_85_a9415(&raw mut (*ret).trapping_instructions_data, t_2.live());
    }
    (*ret).frame_slot_count = Frame::GetTotalFrameSlotCount(CodeGenerator::frame(code_generator)) as u32;
    (*ret).tagged_parameter_slots = CallDescriptor::GetTaggedParameterSlots(call_descriptor);
    (*ret).result_tier = execution_tier::kTurbofan;
    if kind == code_kind::WASM_TO_JS_FUNCTION {
        (*ret).kind = WasmCompilationResult::kWasmToJsWrapper;
    } else if kind == code_kind::WASM_STACK_ENTRY {
        (*ret).kind = WasmCompilationResult::kStackEntryWrapper;
    }
    core::mem::forget(_result);
}

pub unsafe fn TraceFinishWrapperCompilation(
    info: *mut OptimizedCompilationInfo,
    code_tracer: *mut CodeTracer,
    result: *const WasmCompilationResult,
    code_generator: *mut CodeGenerator,
) {
    if OptimizedCompilationInfo::trace_turbo_json(info) {
        rt::local!(json_of, TurboJsonFile);
        TurboJsonFile::ctor(json_of, info, ios_base::app);
        let _json_of = rt::guard(json_of);
        op_shl_char_traits_i8_i8_ptr(
            crate::src::compiler::phase::op_shl(
                op_shl_char_traits_i8_i8_ptr(
                    json_of as *mut ostream,
                    c"{\"name\":\"disassembly\",\"type\":\"disassembly\"".as_ptr(),
                ),
                BlockStartsAsJSON { block_starts: CodeGenerator::block_starts(code_generator) },
            ),
            c"\"data\":\"".as_ptr(),
        );
        op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c"\"}\n]".as_ptr());
        op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c"\n}".as_ptr());
    }
    if OptimizedCompilationInfo::trace_turbo_json(info) || OptimizedCompilationInfo::trace_turbo_graph(info) {
        rt::local!(tracing_scope, CodeTracer_StreamScope);
        CodeTracer_StreamScope::ctor(tracing_scope, code_tracer);
        let _tracing_scope = rt::guard(tracing_scope);
        ostream::__Cr_op_shl_fn_54236(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            CodeTracer_StreamScope::stream(tracing_scope),
                            c"---------------------------------------------------\n".as_ptr(),
                        ),
                        c"Finished compiling method ".as_ptr(),
                    ),
                    rt::scoped(OptimizedCompilationInfo::GetDebugName(info)).0.get(),
                ),
                c" using TurboFan".as_ptr(),
            ),
            Some(endl_i8_char_traits_i8),
        );
    }
}

impl Pipeline {
    pub unsafe fn GenerateCodeForWasmNativeStubFromTurboshaft(
        ret: *mut WasmCompilationResult,
        sig: *const CanonicalSig,
        wrapper_info: WrapperCompilationInfo,
        debug_name: *const i8,
        options: *const AssemblerOptions,
        callable: DirectHandle<JSReceiver>,
    ) {
        let wasm_engine = GetWasmEngine();
        rt::local!(zone, Zone);
        Zone::ctor(zone, WasmEngine::allocator(wasm_engine), c"GenerateCodeForWasmNativeStubFromTurboshaft".as_ptr());
        let _zone = rt::guard(zone);
        let call_kind: WasmCallKind = match wrapper_info.code_kind {
            code_kind::WASM_TO_JS_FUNCTION => kWasmImportWrapper,
            code_kind::WASM_TO_CAPI_FUNCTION => kWasmCapiFunction,
            code_kind::WASM_STACK_ENTRY => kWasmContinuation,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        };
        let mut call_descriptor = GetWasmCallDescriptor_CanonicalValueType(
            zone,
            sig as *const Signature<CanonicalValueType>,
            call_kind,
            false,
        );
        if !Is64() {
            call_descriptor = GetI32WasmCallDescriptor(zone, call_descriptor);
        }
        let mut linkage = Linkage::new(call_descriptor);
        rt::local!(info, OptimizedCompilationInfo);
        OptimizedCompilationInfo::ctor(
            info,
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(debug_name),
            zone,
            wrapper_info.code_kind,
            builtin::NoBuiltinId,
        );
        let _info = rt::guard(info);
        rt::local!(zone_stats, ZoneStats);
        ZoneStats::ctor(zone_stats, WasmEngine::allocator(wasm_engine));
        let _zone_stats = rt::guard(zone_stats);
        rt::local!(data, TFPipelineData);
        TFPipelineData::ctor_OptimizedCompilationInfo_ptr(
            data,
            zone_stats,
            info,
            std::ptr::null_mut::<Isolate>(),
            WasmEngine::allocator(GetWasmEngine()),
            std::ptr::null_mut::<TFGraph>(),
            std::ptr::null_mut::<JSGraph>(),
            std::ptr::null_mut::<Schedule>(),
            std::ptr::null_mut::<SourcePositionTable>(),
            std::ptr::null_mut::<NodeOriginTable>(),
            std::ptr::null_mut::<JumpOptimizationInfo>(),
            options,
            std::ptr::null::<ProfileDataFromFile>(),
        );
        let _data = rt::guard(data);
        let mut pipeline_statistics = unique_ptr_TurbofanPipelineStatistics::new_157();
        let _pipeline_statistics = rt::guard(&raw mut pipeline_statistics);
        if (*v8_flags.p()).turbo_stats.to_bool() || (*v8_flags.p()).turbo_stats_nvp.to_bool() {
            let p_1 = Malloced::op_new(size_of::<TurbofanPipelineStatistics>()) as *mut TurbofanPipelineStatistics;
            TurbofanPipelineStatistics::ctor(
                p_1,
                info,
                WasmEngine::GetOrCreateTurboStatistics(wasm_engine),
                zone_stats,
            );
            unique_ptr_TurbofanPipelineStatistics::reset_TurbofanPipelineStatistics_ptr(
                &raw mut pipeline_statistics,
                p_1,
            );
            TurbofanPipelineStatistics::BeginPhaseKind(pipeline_statistics.op_arrow(), c"V8.WasmStubCodegen".as_ptr());
        }
        TraceWrapperCompilation_i8_ptr(c"Turboshaft".as_ptr(), info, data);
        let mut pipeline = PipelineImpl::new(data);
        {
            rt::local!(turboshaft_data, PipelineData);
            PipelineData::ctor(
                turboshaft_data,
                zone_stats,
                turboshaft_pipeline_kind::kWasm,
                std::ptr::null_mut::<Isolate>(),
                info,
                options,
                kNoSourcePosition,
            );
            let _turboshaft_data = rt::guard(turboshaft_data);
            PipelineData::SetIsWasmWrapper(turboshaft_data, sig);
            PipelineData::InitializeGraphComponent(
                turboshaft_data,
                std::ptr::null_mut::<SourcePositionTable>(),
                graph_origin::kPureTurboshaft,
            );
            BuildWasmWrapper(turboshaft_data, PipelineData::graph(turboshaft_data), sig, wrapper_info, callable);
            let mut code_tracer: *mut CodeTracer = std::ptr::null_mut::<CodeTracer>();
            if OptimizedCompilationInfo::trace_turbo_json(info) || OptimizedCompilationInfo::trace_turbo_graph(info) {
                // NOTE: We must not call `GetCodeTracer` if tracing is not enabled,
                // because it may not yet be initialized then and doing so from the
                // background thread is not threadsafe.
                code_tracer = TFPipelineData::GetCodeTracer(data);
            }
            PrintTurboshaftGraph(turboshaft_data, code_tracer, c"Graph generation".as_ptr());
            // Skip the LoopUnrolling, WasmGCOptimize and WasmLowering phases for
            // wrappers.
            // TODO(14108): Do we need value numbering if wasm_opt is turned off?
            let mut turboshaft_pipeline = crate::src::compiler::turboshaft::pipelines::Pipeline::new_Linkage_ptr(
                turboshaft_data,
                &raw const linkage,
            );
            let _turboshaft_pipeline = rt::guard(&raw mut turboshaft_pipeline);
            if FlagValues::wasm_opt.to_bool() {
                rt::check!(
                    crate::src::compiler::turboshaft::pipelines::Pipeline::Run_WasmOptimizePhase(
                        &raw mut turboshaft_pipeline
                    ),
                    V8_Fatal,
                    c"turboshaft_pipeline.Run<turboshaft::WasmOptimizePhase>()"
                );
            }
            if !Is64() {
                rt::check!(
                    crate::src::compiler::turboshaft::pipelines::Pipeline::Run_Int64LoweringPhase(
                        &raw mut turboshaft_pipeline
                    ),
                    V8_Fatal,
                    c"turboshaft_pipeline.Run<turboshaft::Int64LoweringPhase>()"
                );
            }
            rt::check!(
                crate::src::compiler::turboshaft::pipelines::Pipeline::Run_WasmDeadCodeEliminationPhase(
                    &raw mut turboshaft_pipeline
                ),
                V8_Fatal,
                c"turboshaft_pipeline.Run<turboshaft::WasmDeadCodeEliminationPhase>()"
            );
            if (*v8_flags.p()).turboshaft_enable_debug_features.to_bool() {
                // This phase has to run very late to allow all previous phases to use
                // debug features.
                rt::check!(
                    crate::src::compiler::turboshaft::pipelines::Pipeline::Run_DebugFeatureLoweringPhase(
                        &raw mut turboshaft_pipeline
                    ),
                    V8_Fatal,
                    c"turboshaft_pipeline.Run<turboshaft::DebugFeatureLoweringPhase>()"
                );
            }
            TFPipelineData::BeginPhaseKind(data, c"V8.InstructionSelection".as_ptr());
            let success = GenerateCodeFromTurboshaftGraph(
                &raw mut linkage,
                &raw mut turboshaft_pipeline,
                &raw mut pipeline,
                TFPipelineData::osr_helper_ptr(data),
            );
            rt::check!(success, V8_Fatal, c"success");
            WrapperCompilationResult(
                ret,
                PipelineData::code_generator(turboshaft_data),
                call_descriptor,
                wrapper_info.code_kind,
            );
            let _result = rt::guard(ret);
            TraceFinishWrapperCompilation(info, code_tracer, ret, PipelineData::code_generator(turboshaft_data));
            core::mem::forget(_result);
        }
    }
}

pub unsafe fn SerializeInliningPositions(
    ret: *mut UniqueArray<u8, *mut u8>,
    positions: *const ZoneVector<WasmInliningPosition>,
) {
    let entry_size: usize = size_of::<i32>() + size_of::<bool>() + size_of::<SourcePosition>();
    UniqueArray::<u8, *mut u8>::base_New_usize_ecb4d(
        ret,
        ZoneVector::<WasmInliningPosition>::size(positions).wrapping_mul(entry_size),
    );
    let _result = rt::guard(ret);
    let mut iter = UniqueArray::<u8, *mut u8>::begin(ret);
    for at_1 in rt::each(
        ZoneVector::<WasmInliningPosition>::begin_const(positions),
        ZoneVector::<WasmInliningPosition>::end_const(positions),
    ) {
        let parts = at_1;
        let index_size: usize = size_of::<i32>();
        rt::memcpy(iter as *mut rt::c_void, &raw const (*parts).inlinee_func_index as *const rt::c_void, index_size);
        iter = iter.add(index_size);
        let was_tail_call_size: usize = size_of::<bool>();
        rt::memcpy(iter as *mut rt::c_void, &raw const (*parts).was_tail_call as *const rt::c_void, was_tail_call_size);
        iter = iter.add(was_tail_call_size);
        let pos_size: usize = size_of::<SourcePosition>();
        rt::memcpy(iter as *mut rt::c_void, &raw const (*parts).caller_pos as *const rt::c_void, pos_size);
        iter = iter.add(pos_size);
    }
    core::mem::forget(_result);
}

impl Pipeline {
    pub unsafe fn GenerateWasmCode(
        ret: *mut WasmCompilationResult,
        env: *mut CompilationEnv,
        compilation_data: *mut WasmCompilationData,
        detected: *mut WasmDetectedFeatures,
        counter_updates: *mut DelayedCounterUpdates,
    ) {
        let wasm_engine = GetWasmEngine();
        let module = (*env).module;
        let mut start_time = TimeTicks::new();
        if (*v8_flags.p()).trace_wasm_compilation_times.to_bool() {
            start_time = TimeTicks::Now();
        }
        rt::local!(zone_stats, ZoneStats);
        ZoneStats::ctor(zone_stats, WasmEngine::allocator(wasm_engine));
        let _zone_stats = rt::guard(zone_stats);
        rt::local!(graph_zone, Zone);
        Zone::ctor(graph_zone, WasmEngine::allocator(wasm_engine), c"GenerateWasmCode".as_ptr());
        let _graph_zone = rt::guard(graph_zone);
        rt::local!(info, OptimizedCompilationInfo);
        OptimizedCompilationInfo::ctor(
            info,
            GetDebugName(
                graph_zone,
                (*env).module,
                (*compilation_data).wire_bytes_storage,
                (*compilation_data).func_index,
            ),
            graph_zone,
            code_kind::WASM_FUNCTION,
            builtin::NoBuiltinId,
        );
        let _info = rt::guard(info);
        if OptimizedCompilationInfo::trace_turbo_json(info) {
            rt::local!(tcf, TurboCfgFile);
            TurboCfgFile::ctor(tcf, std::ptr::null_mut::<Isolate>());
            let _tcf = rt::guard(tcf);
            op_shl_AsC1VCompilation_ref(tcf as *mut ostream, &AsC1VCompilation::new(info));
        }
        // TODO(nicohartmann): We should not allocate TurboFan graph(s) here but
        // instead use only Turboshaft.
        let mcgraph = Zone::New_MachineGraph(
            graph_zone,
            Zone::New_TFGraph(graph_zone, graph_zone),
            Zone::New_CommonOperatorBuilder(graph_zone, graph_zone),
            Zone::New_MachineOperatorBuilder(
                graph_zone,
                graph_zone,
                MachineType::PointerRepresentation(),
                InstructionSelector::SupportedMachineOperatorFlags(),
                InstructionSelector::AlignmentRequirements(),
            ),
        );
        if OptimizedCompilationInfo::trace_turbo_json(info) {
            (*compilation_data).node_origins =
                Zone::New_NodeOriginTable_TFGraph_ptr(graph_zone, MachineGraph::graph(mcgraph));
        }
        (*compilation_data).source_positions =
            Zone::New_SourcePositionTable(MachineGraph::zone(mcgraph), MachineGraph::graph(mcgraph));
        let mut call_descriptor =
            GetWasmCallDescriptor_ValueType(graph_zone, (*(*compilation_data).func_body).sig, kWasmFunction, false);
        let mut pipeline_statistics = unique_ptr_TurbofanPipelineStatistics::new_165(
            CreatePipelineStatistics_WasmCompilationData_ref(compilation_data, module, info, zone_stats),
        );
        let _pipeline_statistics = rt::guard(&raw mut pipeline_statistics);
        let options = WasmAssemblerOptions();
        rt::local!(data, TFPipelineData);
        TFPipelineData::ctor_WasmEngine_ptr(
            data,
            zone_stats,
            wasm_engine,
            info,
            mcgraph,
            pipeline_statistics.get(),
            (*compilation_data).source_positions,
            (*compilation_data).node_origins,
            &raw const options,
        );
        let _data = rt::guard(data);
        let mut pipeline = PipelineImpl::new(data);
        if OptimizedCompilationInfo::trace_turbo_json(TFPipelineData::info(data))
            || OptimizedCompilationInfo::trace_turbo_graph(TFPipelineData::info(data))
        {
            rt::local!(tracing_scope, CodeTracer_StreamScope);
            CodeTracer_StreamScope::ctor(tracing_scope, TFPipelineData::GetCodeTracer(data));
            let _tracing_scope = rt::guard(tracing_scope);
            ostream::__Cr_op_shl_fn_54236(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                CodeTracer_StreamScope::stream(tracing_scope),
                                c"---------------------------------------------------\n".as_ptr(),
                            ),
                            c"Begin compiling method ".as_ptr(),
                        ),
                        rt::scoped(OptimizedCompilationInfo::GetDebugName(TFPipelineData::info(data))).0.get(),
                    ),
                    c" using Turboshaft".as_ptr(),
                ),
                Some(endl_i8_char_traits_i8),
            );
        }
        if MachineOperatorBuilder::Is32(MachineGraph::machine(mcgraph)) {
            call_descriptor = GetI32WasmCallDescriptor(MachineGraph::zone(mcgraph), call_descriptor);
        }
        let mut linkage = Linkage::new(call_descriptor);
        rt::local!(inlining_positions_zone, Zone);
        Zone::ctor(inlining_positions_zone, WasmEngine::allocator(wasm_engine), c"GenerateWasmCode".as_ptr());
        let _inlining_positions_zone = rt::guard(inlining_positions_zone);
        let mut inlining_positions = ZoneVector::<WasmInliningPosition>::new(inlining_positions_zone);
        let mut function_coverage_data: *mut WasmFunctionCoverageData =
            std::ptr::null_mut::<WasmFunctionCoverageData>();
        if (*v8_flags.p()).wasm_code_coverage.to_bool() {
            let declared_function_index =
                crate::src::wasm::wasm_module::declared_function_index((*env).module, (*compilation_data).func_index);
            function_coverage_data = WasmModuleCoverageData::GetFunctionCoverageData(
                (*env).module_coverage_data.op_arrow(),
                declared_function_index as usize,
            );
            if function_coverage_data.is_null() {
                // There can be a race here, if another thread finds that
                // GetFunctionCoverageData() returns nullptr, but in that case we would
                // just waste some time calling ComputeBasicBlocks().
                let func_body_size =
                    rt::ptr_diff((*(*compilation_data).func_body).end, (*(*compilation_data).func_body).start) as usize;
                let mut basic_block_calculator = BasicBlockCalculator::new(
                    graph_zone,
                    base_Vector_d161b::<u8>::new_T_usize((*(*compilation_data).func_body).start, func_body_size),
                );
                BasicBlockCalculator::ComputeBasicBlocks(&raw mut basic_block_calculator);
                function_coverage_data = WasmModuleCoverageData::InstallCoverageData(
                    (*env).module_coverage_data.op_arrow(),
                    declared_function_index,
                    BasicBlockCalculator::GetCodeRanges(&raw const basic_block_calculator),
                );
            }
        }
        rt::local!(turboshaft_data, PipelineData);
        PipelineData::ctor(
            turboshaft_data,
            zone_stats,
            turboshaft_pipeline_kind::kWasm,
            std::ptr::null_mut::<Isolate>(),
            info,
            &raw const options,
            kNoSourcePosition,
        );
        let _turboshaft_data = rt::guard(turboshaft_data);
        PipelineData::set_pipeline_statistics(turboshaft_data, pipeline_statistics.get());
        let sig = (*(*compilation_data).func_body).sig;
        PipelineData::SetIsWasmFunction(turboshaft_data, (*env).module, sig);
        // TODO(nicohartmann): This only works here because source positions are not
        // actually allocated inside the graph zone of TFPipelineData. We should
        // properly allocate source positions inside Turboshaft's graph zone right
        // from the beginning.
        PipelineData::InitializeGraphComponent(
            turboshaft_data,
            TFPipelineData::source_positions(data),
            graph_origin::kPureTurboshaft,
        );
        BuildTSGraph(
            turboshaft_data,
            env,
            detected,
            PipelineData::graph(turboshaft_data),
            (*compilation_data).func_body,
            (*compilation_data).wire_bytes_storage,
            (*compilation_data).validate_callees,
            &raw mut (*compilation_data).assumptions,
            &raw mut inlining_positions,
            (*compilation_data).func_index,
            function_coverage_data,
            counter_updates,
        );
        let mut code_tracer: *mut CodeTracer = std::ptr::null_mut::<CodeTracer>();
        if OptimizedCompilationInfo::trace_turbo_graph(PipelineData::info(turboshaft_data)) {
            // NOTE: We must not call `GetCodeTracer` if tracing is not enabled,
            // because it may not yet be initialized then and doing so from the
            // background thread is not threadsafe.
            code_tracer = TFPipelineData::GetCodeTracer(data);
        }
        PrintTurboshaftGraph(turboshaft_data, code_tracer, c"Graph generation".as_ptr());
        TFPipelineData::BeginPhaseKind(data, c"V8.WasmOptimization".as_ptr());
        let mut turboshaft_pipeline =
            crate::src::compiler::turboshaft::pipelines::Pipeline::new_Linkage_ptr(turboshaft_data, &raw const linkage);
        let _turboshaft_pipeline = rt::guard(&raw mut turboshaft_pipeline);
        if (*v8_flags.p()).wasm_revectorize.to_bool() {
            let cpu_feature_support = CpuFeatures::IsSupported(AVX) && CpuFeatures::IsSupported(AVX2);
            if cpu_feature_support && (*detected).has_simd() {
                if (*v8_flags.p()).trace_wasm_revectorize.to_bool() {
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(cout.p(), c"Begin revec function ".as_ptr()),
                            rt::scoped(OptimizedCompilationInfo::GetDebugName(TFPipelineData::info(data))).0.get(),
                        ),
                        Some(endl_i8_char_traits_i8),
                    );
                }
                rt::check!(
                    crate::src::compiler::turboshaft::pipelines::Pipeline::Run_WasmRevecPhase(
                        &raw mut turboshaft_pipeline
                    ),
                    V8_Fatal,
                    c"turboshaft_pipeline.Run<turboshaft::WasmRevecPhase>()"
                );
                if (*v8_flags.p()).trace_wasm_revectorize.to_bool() {
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(cout.p(), c"Finished revec function ".as_ptr()),
                            rt::scoped(OptimizedCompilationInfo::GetDebugName(TFPipelineData::info(data))).0.get(),
                        ),
                        Some(endl_i8_char_traits_i8),
                    );
                }
                // Report the percentage of this function's SIMD128 operations that were
                // combined into SIMD256. Recorded via {counter_updates} because
                // compilation may run on a background thread with no current isolate.
                DelayedCounterUpdates::AddSample(
                    counter_updates,
                    rt::MemberFn::new(
                        Counters::wasm_revec_conversion_percent as unsafe fn(*mut Counters) -> *mut Histogram,
                    ),
                    PipelineData::wasm_revec_percent(turboshaft_data),
                );
            }
        }
        if (*v8_flags.p()).wasm_random_rescheduling.to_bool() {
            rt::check!(
                crate::src::compiler::turboshaft::pipelines::Pipeline::Run_RandomReschedulingPhase(
                    &raw mut turboshaft_pipeline
                ),
                V8_Fatal,
                c"turboshaft_pipeline.Run<turboshaft::RandomReschedulingPhase>()"
            );
        }
        let uses_wasm_gc_features = (*detected).has_gc()
            || (*detected).has_typed_funcref()
            || (*detected).has_stringref()
            || (*detected).has_imported_strings()
            || (*detected).has_imported_strings_utf8();
        if (*v8_flags.p()).wasm_loop_peeling.to_bool() && uses_wasm_gc_features {
            rt::check!(
                crate::src::compiler::turboshaft::pipelines::Pipeline::Run_LoopPeelingPhase(
                    &raw mut turboshaft_pipeline
                ),
                V8_Fatal,
                c"turboshaft_pipeline.Run<turboshaft::LoopPeelingPhase>()"
            );
        }
        if (*v8_flags.p()).wasm_loop_unrolling.to_bool() {
            // TODO(384870251): Note that if we don't run this, subsequent analyses and
            // optimizations (DCE, decompression optimization) can run much slower.
            rt::check!(
                crate::src::compiler::turboshaft::pipelines::Pipeline::Run_LoopUnrollingPhase(
                    &raw mut turboshaft_pipeline
                ),
                V8_Fatal,
                c"turboshaft_pipeline.Run<turboshaft::LoopUnrollingPhase>()"
            );
        }
        if FlagValues::wasm_opt.to_bool() && uses_wasm_gc_features {
            rt::check!(
                crate::src::compiler::turboshaft::pipelines::Pipeline::Run_WasmGCOptimizePhase(
                    &raw mut turboshaft_pipeline
                ),
                V8_Fatal,
                c"turboshaft_pipeline.Run<turboshaft::WasmGCOptimizePhase>()"
            );
        }
        // TODO(mliedtke): This phase could be merged with the WasmGCOptimizePhase
        // if wasm_opt is enabled to improve compile time. Consider potential code
        // size increase.
        // TODO(384870251,dmercardier): Run a CopyingPhase with LoopFinder to
        // improve block ordering, independent of loop unrolling.
        rt::check!(
            crate::src::compiler::turboshaft::pipelines::Pipeline::Run_WasmLoweringPhase(&raw mut turboshaft_pipeline),
            V8_Fatal,
            c"turboshaft_pipeline.Run<turboshaft::WasmLoweringPhase>()"
        );
        // TODO(14108): Do we need value numbering if wasm_opt is turned off?
        if FlagValues::wasm_opt.to_bool() {
            rt::check!(
                crate::src::compiler::turboshaft::pipelines::Pipeline::Run_WasmOptimizePhase(
                    &raw mut turboshaft_pipeline
                ),
                V8_Fatal,
                c"turboshaft_pipeline.Run<turboshaft::WasmOptimizePhase>()"
            );
        }
        if MachineOperatorBuilder::Is32(MachineGraph::machine(mcgraph)) {
            rt::check!(
                crate::src::compiler::turboshaft::pipelines::Pipeline::Run_Int64LoweringPhase(
                    &raw mut turboshaft_pipeline
                ),
                V8_Fatal,
                c"turboshaft_pipeline.Run<turboshaft::Int64LoweringPhase>()"
            );
        }
        rt::check!(
            crate::src::compiler::turboshaft::pipelines::Pipeline::Run_WasmDeadCodeEliminationPhase(
                &raw mut turboshaft_pipeline
            ),
            V8_Fatal,
            c"turboshaft_pipeline.Run<turboshaft::WasmDeadCodeEliminationPhase>()"
        );
        if (*v8_flags.p()).turboshaft_enable_debug_features.to_bool() {
            // This phase has to run very late to allow all previous phases to use
            // debug features.
            rt::check!(
                crate::src::compiler::turboshaft::pipelines::Pipeline::Run_DebugFeatureLoweringPhase(
                    &raw mut turboshaft_pipeline
                ),
                V8_Fatal,
                c"turboshaft_pipeline.Run<turboshaft::DebugFeatureLoweringPhase>()"
            );
        }
        TFPipelineData::BeginPhaseKind(data, c"V8.InstructionSelection".as_ptr());
        // Instruction selection for JavaScript may fail, but for Wasm we should
        // always succeed (e.g., by enforcing limits in earlier phases).
        rt::check!(
            GenerateCodeFromTurboshaftGraph(
                &raw mut linkage,
                &raw mut turboshaft_pipeline,
                &raw mut pipeline,
                TFPipelineData::osr_helper_ptr(data)
            ),
            V8_Fatal,
            c"GenerateCodeFromTurboshaftGraph(&linkage, turboshaft_pipeline, &pipeline, data.osr_helper_ptr())"
        );
        let code_generator = PipelineData::code_generator(turboshaft_data);
        let _cmp = base_CmpEQImpl_T_T_424_870b5(CodeGenerator::result(code_generator), CodeGenerator::kSuccess);
        rt::check!(_cmp, V8_Fatal, c"code_generator->result() == CodeGenerator::kSuccess");
        WasmCompilationResult::ctor(ret);
        let _result = rt::guard(ret);
        Assembler::GetCode_LocalIsolate_ptr_CodeDesc_ptr_SafepointTableBui(
            CodeGenerator::masm(code_generator) as *mut Assembler,
            std::ptr::null_mut::<LocalIsolate>(),
            &raw mut (*ret).code_desc,
            CodeGenerator::safepoint_table_builder(code_generator) as *mut SafepointTableBuilderBase,
            CodeGenerator::handler_table_offset(code_generator) as i32,
        );
        unique_ptr_AssemblerBuffer::op_assign_unique_ptr_AssemblerBuffer_ref(
            &raw mut (*ret).instr_buffer,
            &mut rt::scoped(AssemblerBase::ReleaseBuffer(CodeGenerator::masm(code_generator) as *mut AssemblerBase)).0,
        );
        (*ret).frame_slot_count = Frame::GetTotalFrameSlotCount(CodeGenerator::frame(code_generator)) as u32;
        (*ret).tagged_parameter_slots = CallDescriptor::GetTaggedParameterSlots(call_descriptor);
        {
            rt::temp!(t_1, UniqueArray<u8, *mut u8>);
            CodeGenerator::GetSourcePositionTable(t_1.p(), code_generator);
            UniqueArray::<u8, *mut u8>::base_op_assign_T_85_a9415(&raw mut (*ret).source_positions, t_1.live());
        }
        {
            rt::temp!(t_2, UniqueArray<u8, *mut u8>);
            SerializeInliningPositions(t_2.p(), &raw const inlining_positions);
            UniqueArray::<u8, *mut u8>::base_op_assign_T_85_a9415(&raw mut (*ret).inlining_positions, t_2.live());
        }
        {
            rt::temp!(t_3, UniqueArray<u8, *mut u8>);
            CodeGenerator::GetTrappingInstructionsData(t_3.p(), code_generator);
            UniqueArray::<u8, *mut u8>::base_op_assign_T_85_a9415(
                &raw mut (*ret).trapping_instructions_data,
                t_3.live(),
            );
        }
        {
            rt::temp!(t_4, UniqueArray<u8, *mut u8>);
            CodeGenerator::GenerateWasmDeoptimizationData(t_4.p(), code_generator);
            UniqueArray::<u8, *mut u8>::base_op_assign_T_85_a9415(&raw mut (*ret).deopt_data, t_4.live());
        }
        (*ret).result_tier = execution_tier::kTurbofan;
        {
            rt::temp!(t_5, UniqueArray<u8, *mut u8>);
            CodeGenerator::GenerateWasmEffectHandlers(t_5.p(), code_generator);
            UniqueArray::<u8, *mut u8>::base_op_assign_T_85_a9415(&raw mut (*ret).effect_handlers, t_5.live());
        }
        if OptimizedCompilationInfo::trace_turbo_json(TFPipelineData::info(data)) {
            rt::local!(json_of, TurboJsonFile);
            TurboJsonFile::ctor(json_of, TFPipelineData::info(data), ios_base::app);
            let _json_of = rt::guard(json_of);
            op_shl_char_traits_i8_i8_ptr(
                crate::src::compiler::phase::op_shl(
                    op_shl_char_traits_i8_i8_ptr(
                        json_of as *mut ostream,
                        c"{\"name\":\"disassembly\",\"type\":\"disassembly\"".as_ptr(),
                    ),
                    BlockStartsAsJSON { block_starts: CodeGenerator::block_starts(code_generator) },
                ),
                c"\"data\":\"".as_ptr(),
            );
            op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c"\"}\n],\n".as_ptr());
            JsonPrintAllSourceWithPositionsWasm(
                json_of as *mut ostream,
                module,
                (*compilation_data).wire_bytes_storage,
                base_VectorOf_T_256_de741::<WasmInliningPosition>(&raw mut inlining_positions),
            );
            op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c"}".as_ptr());
            op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c"\n}".as_ptr());
        }
        if OptimizedCompilationInfo::trace_turbo_json(TFPipelineData::info(data))
            || OptimizedCompilationInfo::trace_turbo_graph(TFPipelineData::info(data))
        {
            rt::local!(tracing_scope, CodeTracer_StreamScope);
            CodeTracer_StreamScope::ctor(tracing_scope, TFPipelineData::GetCodeTracer(data));
            let _tracing_scope_2 = rt::guard(tracing_scope);
            ostream::__Cr_op_shl_fn_54236(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(
                                CodeTracer_StreamScope::stream(tracing_scope),
                                c"---------------------------------------------------\n".as_ptr(),
                            ),
                            c"Finished compiling method ".as_ptr(),
                        ),
                        rt::scoped(OptimizedCompilationInfo::GetDebugName(TFPipelineData::info(data))).0.get(),
                    ),
                    c" using Turboshaft".as_ptr(),
                ),
                Some(endl_i8_char_traits_i8),
            );
        }
        if (*v8_flags.p()).trace_wasm_compilation_times.to_bool() {
            let time = TimeTicks::Now().base.op_sub_TimeTicks(start_time);
            let codesize = CodeDesc::body_size(&raw const (*ret).code_desc);
            {
                rt::temp!(t_6, StdoutStream);
                rt::temp!(t_7, unique_ptr_i8_array);
                StdoutStream::ctor(t_6.p());
                ostream::__Cr_op_shl_fn_54236(
                    op_shl_StdoutStream_i8_ptr_0(
                        op_shl_i8_array_ref::<StdoutStream, 7>(
                            op_shl_StdoutStream_i32_0(
                                op_shl_i8_array_ref::<StdoutStream, 11>(
                                    op_shl_StdoutStream_usize_0(
                                        op_shl_i8_array_ref::<StdoutStream, 28>(
                                            op_shl_StdoutStream_usize_0(
                                                op_shl_i8_array_ref::<StdoutStream, 4>(
                                                    op_shl_StdoutStream_usize_0(
                                                        op_shl_i8_array_ref::<StdoutStream, 10>(
                                                            op_shl_StdoutStream_isize_0(
                                                                op_shl_i8_array_ref::<StdoutStream, 23>(
                                                                    op_shl_StdoutStream_i32_0(
                                                                        op_shl_i8_array_ref::<StdoutStream, 2>(
                                                                            op_shl_StdoutStream_const_void_ptr_0(
                                                                                op_shl_i8_array_ref::<StdoutStream, 19>(
                                                                                    t_6.live(),
                                                                                    c"Compiled function ".as_ptr()
                                                                                        as *const [i8; 19],
                                                                                ),
                                                                                module as *const rt::c_void,
                                                                            ),
                                                                            c"#".as_ptr() as *const [i8; 2],
                                                                        ),
                                                                        (*compilation_data).func_index,
                                                                    ),
                                                                    c" using TurboFan, took ".as_ptr()
                                                                        as *const [i8; 23],
                                                                ),
                                                                TimeDelta::InMicroseconds(&raw const time),
                                                            ),
                                                            c" μs and ".as_ptr() as *const [i8; 10],
                                                        ),
                                                        ZoneStats::GetMaxAllocatedBytes(zone_stats),
                                                    ),
                                                    c" / ".as_ptr() as *const [i8; 4],
                                                ),
                                                ZoneStats::GetTotalAllocatedBytes(zone_stats),
                                            ),
                                            c" max/total bytes; bodysize ".as_ptr() as *const [i8; 28],
                                        ),
                                        WasmCompilationData::body_size(compilation_data),
                                    ),
                                    c" codesize ".as_ptr() as *const [i8; 11],
                                ),
                                codesize,
                            ),
                            c" name ".as_ptr() as *const [i8; 7],
                        ),
                        (*{
                            *t_7.p() = OptimizedCompilationInfo::GetDebugName(TFPipelineData::info(data));
                            t_7.live()
                        })
                        .get(),
                    ) as *mut ostream,
                    Some(endl_i8_char_traits_i8),
                );
            }
        }
        if WasmCompilationData::body_size(compilation_data) >= (100 * KB) as usize {
            let zone_bytes = ZoneStats::GetMaxAllocatedBytes(zone_stats);
            DelayedCounterUpdates::AddSample(
                counter_updates,
                rt::MemberFn::new(
                    Counters::wasm_compile_huge_function_peak_memory_bytes
                        as unsafe fn(*mut Counters) -> *mut Histogram,
                ),
                (kMaxInt as usize).min(zone_bytes) as i32,
            );
        }
        // Add a "0 deopts" sample for the first tier-up of a function that contains
        // any deopt data. This indicates a baseline of how many functions can
        // potentially deopt, so that the statistics of having x functions that
        // deopted at least once becomes more meaningful.
        if !UniqueArray::<u8, *mut u8>::empty(&raw const (*ret).deopt_data) {
            let is_first_tierup: bool = {
                let feedback = &raw const (*(module as *mut WasmModule)).type_feedback;
                let _mutex_guard =
                    rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(feedback as *mut TypeFeedbackStorage)).mutex));
                !unordered_map_u32_u32::contains(
                    &raw const (*feedback).deopt_count_for_function,
                    &((*compilation_data).func_index as u32),
                )
            };
            if is_first_tierup {
                DelayedCounterUpdates::AddSample(
                    counter_updates,
                    rt::MemberFn::new(Counters::wasm_deopts_per_function as unsafe fn(*mut Counters) -> *mut Histogram),
                    0,
                );
            }
        }
        core::mem::forget(_result);
    }

    pub unsafe fn GenerateCodeForTesting(
        info: *mut OptimizedCompilationInfo,
        isolate: *mut Isolate,
    ) -> MaybeHandle<Code> {
        rt::local!(zone_stats, ZoneStats);
        ZoneStats::ctor(zone_stats, Isolate::allocator(isolate));
        let _zone_stats = rt::guard(zone_stats);
        let mut pipeline_statistics = unique_ptr_TurbofanPipelineStatistics::new_165(CreatePipelineStatistics(
            DirectHandle::<Script>::internal_new_T_674_f08ef(Handle::<Script>::null()),
            info,
            isolate,
            zone_stats,
        ));
        let _pipeline_statistics = rt::guard(&raw mut pipeline_statistics);
        rt::local!(data, TFPipelineData);
        TFPipelineData::ctor(data, zone_stats, isolate, info, pipeline_statistics.get());
        let _data = rt::guard(data);
        let mut linkage = Linkage::new(Linkage::ComputeIncoming(TFPipelineData::instruction_zone(data), info));
        rt::local!(turboshaft_data, PipelineData);
        PipelineData::ctor(
            turboshaft_data,
            zone_stats,
            turboshaft_pipeline_kind::kJS,
            isolate,
            info,
            &AssemblerOptions::Default_(isolate),
            kNoSourcePosition,
        );
        let _turboshaft_data = rt::guard(turboshaft_data);
        PipelineData::set_pipeline_statistics(turboshaft_data, pipeline_statistics.get());
        let _scope = rt::scoped(PipelineJobScope::new_TFPipelineData_ptr(
            data,
            Counters::runtime_call_stats(Isolate::counters(isolate)),
        ));
        let mut pipeline = PipelineImpl::new(data);
        let mut turboshaft_pipeline =
            crate::src::compiler::turboshaft::pipelines::Pipeline::new_Linkage_ptr(turboshaft_data, &raw const linkage);
        let _turboshaft_pipeline = rt::guard(&raw mut turboshaft_pipeline);
        {
            rt::local!(compilation_scope, CompilationHandleScope);
            CompilationHandleScope::ctor(compilation_scope, isolate, info);
            let _compilation_scope = rt::guard(compilation_scope);
            OptimizedCompilationInfo::ReopenAndCanonicalizeHandlesInNewScope(info, isolate);
            if !PipelineImpl::InitializeHeapBroker(&raw mut pipeline) {
                return MaybeHandle::<Code>::new();
            }
        }
        {
            let _local_isolate_scope = rt::scoped(LocalIsolateScope::new(
                TFPipelineData::broker(data),
                info,
                Isolate::main_thread_local_isolate(isolate),
            ));
            PipelineData::InitializeBrokerAndDependencies(
                turboshaft_data,
                TFPipelineData::broker_ptr(data),
                TFPipelineData::dependencies(data),
            );
            if (*v8_flags.p()).turbolev.to_bool() {
                if !crate::src::compiler::turboshaft::pipelines::Pipeline::CreateGraphWithMaglev(
                    &raw mut turboshaft_pipeline,
                    &raw mut linkage,
                ) {
                    return MaybeHandle::<Code>::new();
                }
            } else {
                if !PipelineImpl::CreateGraph(&raw mut pipeline, &raw mut linkage) {
                    return MaybeHandle::<Code>::new();
                }
                // We selectively Unpark inside OptimizeTurbofanGraph.
                if !PipelineImpl::OptimizeTurbofanGraph(&raw mut pipeline, &raw mut linkage) {
                    return MaybeHandle::<Code>::new();
                }
                // We convert the turbofan graph to turboshaft.
                if !crate::src::compiler::turboshaft::pipelines::Pipeline::CreateGraphFromTurbofan(
                    &raw mut turboshaft_pipeline,
                    data,
                    &raw mut linkage,
                ) {
                    TFPipelineData::EndPhaseKind(data);
                    return MaybeHandle::<Code>::new();
                }
            }
            if !crate::src::compiler::turboshaft::pipelines::Pipeline::OptimizeTurboshaftGraph(
                &raw mut turboshaft_pipeline,
                &raw mut linkage,
            ) {
                return MaybeHandle::<Code>::new();
            }
            let success = GenerateCodeFromTurboshaftGraph(
                &raw mut linkage,
                &raw mut turboshaft_pipeline,
                &raw mut pipeline,
                TFPipelineData::osr_helper_ptr(data),
            );
            if !success {
                return MaybeHandle::<Code>::new();
            }
            let mut code = Handle::<Code>::new();
            if crate::src::compiler::turboshaft::pipelines::Pipeline::FinalizeCode(&raw mut turboshaft_pipeline, true)
                .internal_ToHandle_T_const_64_1503d(&raw mut code)
                && crate::src::compiler::turboshaft::pipelines::Pipeline::CommitDependencies(
                    &raw mut turboshaft_pipeline,
                    code,
                )
            {
                return MaybeHandle::<Code>::new_T_39::<Code>(code);
            }
            MaybeHandle::<Code>::new()
        }
    }
}

pub unsafe fn local_GenerateCodeForTestingHelper_Lambda_OptimizedCompilationInfo_ptr_Isolate_ptr_CallDe_25939(
    info: *mut OptimizedCompilationInfo,
    isolate: *mut Isolate,
    call_descriptor: *mut CallDescriptor,
    graph: *mut TFGraph,
    options: *const AssemblerOptions,
    schedule: *mut Schedule,
    finalize: *mut Pipeline_GenerateCodeForTesting_Lambda,
) -> MaybeHandle<Code> {
    // Construct a pipeline for scheduling and code generation.
    let mut linkage = Linkage::new(call_descriptor);
    rt::local!(zone_stats, ZoneStats);
    ZoneStats::ctor(zone_stats, Isolate::allocator(isolate));
    let _zone_stats = rt::guard(zone_stats);
    let node_positions = Zone::New_NodeOriginTable_TFGraph_ptr(OptimizedCompilationInfo::zone(info), graph);
    rt::local!(data, TFPipelineData);
    TFPipelineData::ctor_OptimizedCompilationInfo_ptr(
        data,
        zone_stats,
        info,
        isolate,
        Isolate::allocator(isolate),
        graph,
        std::ptr::null_mut::<JSGraph>(),
        schedule,
        std::ptr::null_mut::<SourcePositionTable>(),
        node_positions,
        std::ptr::null_mut::<JumpOptimizationInfo>(),
        options,
        std::ptr::null::<ProfileDataFromFile>(),
    );
    let _data = rt::guard(data);
    let pipeline_kind: TurboshaftPipelineKind =
        if (*options).is_wasm { turboshaft_pipeline_kind::kWasm } else { turboshaft_pipeline_kind::kCSA };
    rt::local!(turboshaft_data, PipelineData);
    PipelineData::ctor(turboshaft_data, zone_stats, pipeline_kind, isolate, info, options, kNoSourcePosition);
    let _turboshaft_data = rt::guard(turboshaft_data);
    let _scope = rt::scoped(PipelineJobScope::new_TFPipelineData_ptr(
        data,
        Counters::runtime_call_stats(Isolate::counters(isolate)),
    ));
    let mut pipeline_statistics = unique_ptr_TurbofanPipelineStatistics::new_157();
    let _pipeline_statistics = rt::guard(&raw mut pipeline_statistics);
    if (*v8_flags.p()).turbo_stats.to_bool() || (*v8_flags.p()).turbo_stats_nvp.to_bool() {
        let p_1 = Malloced::op_new(size_of::<TurbofanPipelineStatistics>()) as *mut TurbofanPipelineStatistics;
        TurbofanPipelineStatistics::ctor(p_1, info, Isolate::GetTurboStatistics(isolate), zone_stats);
        unique_ptr_TurbofanPipelineStatistics::reset_TurbofanPipelineStatistics_ptr(&raw mut pipeline_statistics, p_1);
        TurbofanPipelineStatistics::BeginPhaseKind(pipeline_statistics.op_arrow(), c"V8.TFTestCodegen".as_ptr());
    }
    let mut pipeline = PipelineImpl::new(data);
    let mut turboshaft_pipeline =
        crate::src::compiler::turboshaft::pipelines::Pipeline::new_Linkage_ptr(turboshaft_data, &raw const linkage);
    let _turboshaft_pipeline = rt::guard(&raw mut turboshaft_pipeline);
    if OptimizedCompilationInfo::trace_turbo_json(info) {
        rt::local!(json_of, TurboJsonFile);
        TurboJsonFile::ctor(json_of, info, ios_base::trunc);
        let _json_of = rt::guard(json_of);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c"{\"function\":\"".as_ptr()),
                rt::scoped(OptimizedCompilationInfo::GetDebugName(info)).0.get(),
            ),
            c"\", \"source\":\"\",\n\"phases\":[".as_ptr(),
        );
    }
    // TODO(rossberg): Should this really be untyped?
    PipelineImpl::RunPrintAndVerify(&raw mut pipeline, c"V8.TFMachineCode".as_ptr(), true);
    // Ensure we have a schedule.
    if TFPipelineData::schedule(data).is_null() {
        rt::check!(
            PipelineImpl::ComputeScheduledGraph(&raw mut pipeline),
            V8_Fatal,
            c"pipeline.ComputeScheduledGraph()"
        );
    }
    // We convert the turbofan graph to turboshaft.
    if !crate::src::compiler::turboshaft::pipelines::Pipeline::CreateGraphFromTurbofan(
        &raw mut turboshaft_pipeline,
        data,
        &raw mut linkage,
    ) {
        return MaybeHandle::<Code>::new();
    }
    // We need to run simplification to normalize some patterns for instruction
    // selection (e.g. loads and stores).
    if !crate::src::compiler::turboshaft::pipelines::Pipeline::RunSimplificationAndNormalizationPhase(
        &raw mut turboshaft_pipeline,
    ) {
        return MaybeHandle::<Code>::new();
    }
    if !GenerateCodeFromTurboshaftGraph(
        &raw mut linkage,
        &raw mut turboshaft_pipeline,
        std::ptr::null_mut::<PipelineImpl>(),
        TFPipelineData::osr_helper_ptr(data),
    ) {
        return MaybeHandle::<Code>::new();
    }
    Pipeline_GenerateCodeForTesting_Lambda::call(finalize, &raw mut turboshaft_pipeline, turboshaft_data)
}

pub unsafe fn local_GenerateCodeForTestingHelper_Lambda_OptimizedCompilationInfo_ptr_Isolate_ptr_CallDe_18b78(
    ret: *mut WasmCompilationResult,
    info: *mut OptimizedCompilationInfo,
    isolate: *mut Isolate,
    call_descriptor: *mut CallDescriptor,
    graph: *mut TFGraph,
    options: *const AssemblerOptions,
    schedule: *mut Schedule,
    finalize: *mut Pipeline_GenerateWasmCodeForTesting_Lambda,
) {
    // Construct a pipeline for scheduling and code generation.
    let mut linkage = Linkage::new(call_descriptor);
    rt::local!(zone_stats, ZoneStats);
    ZoneStats::ctor(zone_stats, Isolate::allocator(isolate));
    let _zone_stats = rt::guard(zone_stats);
    let node_positions = Zone::New_NodeOriginTable_TFGraph_ptr(OptimizedCompilationInfo::zone(info), graph);
    rt::local!(data, TFPipelineData);
    TFPipelineData::ctor_OptimizedCompilationInfo_ptr(
        data,
        zone_stats,
        info,
        isolate,
        Isolate::allocator(isolate),
        graph,
        std::ptr::null_mut::<JSGraph>(),
        schedule,
        std::ptr::null_mut::<SourcePositionTable>(),
        node_positions,
        std::ptr::null_mut::<JumpOptimizationInfo>(),
        options,
        std::ptr::null::<ProfileDataFromFile>(),
    );
    let _data = rt::guard(data);
    let pipeline_kind: TurboshaftPipelineKind =
        if (*options).is_wasm { turboshaft_pipeline_kind::kWasm } else { turboshaft_pipeline_kind::kCSA };
    rt::local!(turboshaft_data, PipelineData);
    PipelineData::ctor(turboshaft_data, zone_stats, pipeline_kind, isolate, info, options, kNoSourcePosition);
    let _turboshaft_data = rt::guard(turboshaft_data);
    let _scope = rt::scoped(PipelineJobScope::new_TFPipelineData_ptr(
        data,
        Counters::runtime_call_stats(Isolate::counters(isolate)),
    ));
    let mut pipeline_statistics = unique_ptr_TurbofanPipelineStatistics::new_157();
    let _pipeline_statistics = rt::guard(&raw mut pipeline_statistics);
    if (*v8_flags.p()).turbo_stats.to_bool() || (*v8_flags.p()).turbo_stats_nvp.to_bool() {
        let p_1 = Malloced::op_new(size_of::<TurbofanPipelineStatistics>()) as *mut TurbofanPipelineStatistics;
        TurbofanPipelineStatistics::ctor(p_1, info, Isolate::GetTurboStatistics(isolate), zone_stats);
        unique_ptr_TurbofanPipelineStatistics::reset_TurbofanPipelineStatistics_ptr(&raw mut pipeline_statistics, p_1);
        TurbofanPipelineStatistics::BeginPhaseKind(pipeline_statistics.op_arrow(), c"V8.TFTestCodegen".as_ptr());
    }
    let mut pipeline = PipelineImpl::new(data);
    let mut turboshaft_pipeline =
        crate::src::compiler::turboshaft::pipelines::Pipeline::new_Linkage_ptr(turboshaft_data, &raw const linkage);
    let _turboshaft_pipeline = rt::guard(&raw mut turboshaft_pipeline);
    if OptimizedCompilationInfo::trace_turbo_json(info) {
        rt::local!(json_of, TurboJsonFile);
        TurboJsonFile::ctor(json_of, info, ios_base::trunc);
        let _json_of = rt::guard(json_of);
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c"{\"function\":\"".as_ptr()),
                rt::scoped(OptimizedCompilationInfo::GetDebugName(info)).0.get(),
            ),
            c"\", \"source\":\"\",\n\"phases\":[".as_ptr(),
        );
    }
    // TODO(rossberg): Should this really be untyped?
    PipelineImpl::RunPrintAndVerify(&raw mut pipeline, c"V8.TFMachineCode".as_ptr(), true);
    // Ensure we have a schedule.
    if TFPipelineData::schedule(data).is_null() {
        rt::check!(
            PipelineImpl::ComputeScheduledGraph(&raw mut pipeline),
            V8_Fatal,
            c"pipeline.ComputeScheduledGraph()"
        );
    }
    // We convert the turbofan graph to turboshaft.
    if !crate::src::compiler::turboshaft::pipelines::Pipeline::CreateGraphFromTurbofan(
        &raw mut turboshaft_pipeline,
        data,
        &raw mut linkage,
    ) {
        WasmCompilationResult::ctor(ret);
        return;
    }
    // We need to run simplification to normalize some patterns for instruction
    // selection (e.g. loads and stores).
    if !crate::src::compiler::turboshaft::pipelines::Pipeline::RunSimplificationAndNormalizationPhase(
        &raw mut turboshaft_pipeline,
    ) {
        WasmCompilationResult::ctor(ret);
        return;
    }
    if !GenerateCodeFromTurboshaftGraph(
        &raw mut linkage,
        &raw mut turboshaft_pipeline,
        std::ptr::null_mut::<PipelineImpl>(),
        TFPipelineData::osr_helper_ptr(data),
    ) {
        WasmCompilationResult::ctor(ret);
        return;
    }
    Pipeline_GenerateWasmCodeForTesting_Lambda::call(ret, finalize, &raw mut turboshaft_pipeline, turboshaft_data);
}

impl Pipeline {
    pub unsafe fn GenerateCodeForTesting_CallDescriptor_ptr(
        info: *mut OptimizedCompilationInfo,
        isolate: *mut Isolate,
        call_descriptor: *mut CallDescriptor,
        graph: *mut TFGraph,
        options: *const AssemblerOptions,
        schedule: *mut Schedule,
    ) -> MaybeHandle<Code> {
        local_GenerateCodeForTestingHelper_Lambda_OptimizedCompilationInfo_ptr_Isolate_ptr_CallDe_25939(
            info,
            isolate,
            call_descriptor,
            graph,
            options,
            schedule,
            &mut Pipeline_GenerateCodeForTesting_Lambda { _empty: 0 },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pipeline_GenerateCodeForTesting_Lambda {
    pub _empty: u8,
}

impl Pipeline_GenerateCodeForTesting_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        turboshaft_pipeline: *mut crate::src::compiler::turboshaft::pipelines::Pipeline,
        p2: *mut PipelineData,
    ) -> MaybeHandle<Code> {
        crate::src::compiler::turboshaft::pipelines::Pipeline::FinalizeCode(turboshaft_pipeline, true)
    }
}

impl Pipeline {
    pub unsafe fn GenerateWasmCodeForTesting(
        ret: *mut WasmCompilationResult,
        info: *mut OptimizedCompilationInfo,
        isolate: *mut Isolate,
        call_descriptor: *mut CallDescriptor,
        graph: *mut TFGraph,
        mut options: AssemblerOptions,
        schedule: *mut Schedule,
    ) {
        options.is_wasm = true;
        local_GenerateCodeForTestingHelper_Lambda_OptimizedCompilationInfo_ptr_Isolate_ptr_CallDe_18b78(
            ret,
            info,
            isolate,
            call_descriptor,
            graph,
            &raw const options,
            schedule,
            &mut Pipeline_GenerateWasmCodeForTesting_Lambda { call_descriptor },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pipeline_GenerateWasmCodeForTesting_Lambda {
    pub call_descriptor: *mut CallDescriptor,
}

impl Pipeline_GenerateWasmCodeForTesting_Lambda {
    #[inline]
    pub unsafe fn call(
        ret: *mut WasmCompilationResult,
        this: *const Self,
        p1: *mut crate::src::compiler::turboshaft::pipelines::Pipeline,
        turboshaft_data: *mut PipelineData,
    ) {
        let code_generator = PipelineData::code_generator(turboshaft_data);
        WasmCompilationResult::ctor(ret);
        let _result = rt::guard(ret);
        Assembler::GetCode_LocalIsolate_ptr_CodeDesc_ptr_SafepointTableBui(
            CodeGenerator::masm(code_generator) as *mut Assembler,
            std::ptr::null_mut::<LocalIsolate>(),
            &raw mut (*ret).code_desc,
            CodeGenerator::safepoint_table_builder(code_generator) as *mut SafepointTableBuilderBase,
            CodeGenerator::handler_table_offset(code_generator) as i32,
        );
        unique_ptr_AssemblerBuffer::op_assign_unique_ptr_AssemblerBuffer_ref(
            &raw mut (*ret).instr_buffer,
            &mut rt::scoped(AssemblerBase::ReleaseBuffer(CodeGenerator::masm(code_generator) as *mut AssemblerBase)).0,
        );
        (*ret).frame_slot_count = Frame::GetTotalFrameSlotCount(CodeGenerator::frame(code_generator)) as u32;
        (*ret).tagged_parameter_slots = CallDescriptor::GetTaggedParameterSlots((*this).call_descriptor);
        {
            rt::temp!(t_1, UniqueArray<u8, *mut u8>);
            CodeGenerator::GetSourcePositionTable(t_1.p(), code_generator);
            UniqueArray::<u8, *mut u8>::base_op_assign_T_85_a9415(&raw mut (*ret).source_positions, t_1.live());
        }
        {
            rt::temp!(t_2, UniqueArray<u8, *mut u8>);
            CodeGenerator::GetTrappingInstructionsData(t_2.p(), code_generator);
            UniqueArray::<u8, *mut u8>::base_op_assign_T_85_a9415(
                &raw mut (*ret).trapping_instructions_data,
                t_2.live(),
            );
        }
        {
            rt::temp!(t_3, UniqueArray<u8, *mut u8>);
            CodeGenerator::GenerateWasmDeoptimizationData(t_3.p(), code_generator);
            UniqueArray::<u8, *mut u8>::base_op_assign_T_85_a9415(&raw mut (*ret).deopt_data, t_3.live());
        }
        (*ret).result_tier = execution_tier::kTurbofan;
        {
            rt::temp!(t_4, UniqueArray<u8, *mut u8>);
            CodeGenerator::GenerateWasmEffectHandlers(t_4.p(), code_generator);
            UniqueArray::<u8, *mut u8>::base_op_assign_T_85_a9415(&raw mut (*ret).effect_handlers, t_4.live());
        }
        core::mem::forget(_result);
    }
}

impl Pipeline {
    pub unsafe fn GenerateTurboshaftCodeForTesting(
        call_descriptor: *mut CallDescriptor,
        data: *mut PipelineData,
    ) -> MaybeHandle<Code> {
        let isolate = PipelineData::isolate(data);
        let info = PipelineData::info(data);
        let _scope = rt::scoped(PipelineJobScope::new(data, Counters::runtime_call_stats(Isolate::counters(isolate))));
        let mut pipeline_statistics = unique_ptr_TurbofanPipelineStatistics::new_157();
        let _pipeline_statistics = rt::guard(&raw mut pipeline_statistics);
        if (*v8_flags.p()).turbo_stats.to_bool() || (*v8_flags.p()).turbo_stats_nvp.to_bool() {
            let p_1 = Malloced::op_new(size_of::<TurbofanPipelineStatistics>()) as *mut TurbofanPipelineStatistics;
            TurbofanPipelineStatistics::ctor(
                p_1,
                info,
                Isolate::GetTurboStatistics(isolate),
                PipelineData::zone_stats(data),
            );
            unique_ptr_TurbofanPipelineStatistics::reset_TurbofanPipelineStatistics_ptr(
                &raw mut pipeline_statistics,
                p_1,
            );
            TurbofanPipelineStatistics::BeginPhaseKind(pipeline_statistics.op_arrow(), c"V8.TFTestCodegen".as_ptr());
        }
        let linkage = Linkage::new(call_descriptor);
        let mut pipeline =
            crate::src::compiler::turboshaft::pipelines::Pipeline::new_Linkage_ptr(data, &raw const linkage);
        let _pipeline = rt::guard(&raw mut pipeline);
        if OptimizedCompilationInfo::trace_turbo_json(info) {
            {
                rt::local!(json_of, TurboJsonFile);
                TurboJsonFile::ctor(json_of, info, ios_base::trunc);
                let _json_of = rt::guard(json_of);
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c"{\"function\":\"".as_ptr()),
                        rt::scoped(OptimizedCompilationInfo::GetDebugName(info)).0.get(),
                    ),
                    c"\", \"source\":\"\",\n\"phases\":[".as_ptr(),
                );
            }
            {
                rt::local!(unparked_scope, UnparkedScopeIfNeeded);
                UnparkedScopeIfNeeded::ctor(unparked_scope, PipelineData::broker(data), true);
                let _unparked_scope = rt::guard(unparked_scope);
                rt::local!(json_of, TurboJsonFile);
                TurboJsonFile::ctor(json_of, PipelineData::info(data), ios_base::app);
                let _json_of_2 = rt::guard(json_of);
                PrintTurboshaftGraphForTurbolizer(
                    json_of as *mut ofstream,
                    PipelineData::graph(data),
                    c"V8.TSMachineCode".as_ptr(),
                    PipelineData::node_origins(data),
                    ZoneWithName::to_Zone_ptr(PipelineData::graph_zone(data)),
                );
            }
        }
        TickCounter::TickAndMaybeEnterSafepoint(OptimizedCompilationInfo::tick_counter(info));
        PipelineData::InitializeCodegenComponent(
            data,
            shared_ptr::<OsrHelper, *mut OsrHelper>::__Cr_new_mutrtcvoid_870db(std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<JumpOptimizationInfo>(),
        );
        let mut code = Handle::<Code>::new();
        if crate::src::compiler::turboshaft::pipelines::Pipeline::GenerateCode(&raw mut pipeline, call_descriptor)
            .internal_ToHandle_T_const_64_1503d(&raw mut code)
            && crate::src::compiler::turboshaft::pipelines::Pipeline::CommitDependencies(&raw mut pipeline, code)
        {
            return MaybeHandle::<Code>::new_T_39::<Code>(code);
        }
        MaybeHandle::<Code>::new()
    }

    /// Returns a new compilation job for the given JavaScript function.
    pub unsafe fn NewCompilationJob(
        isolate: *mut Isolate,
        function: Handle<JSFunction>,
        code_kind: CodeKind,
        has_script: bool,
        osr_offset: BytecodeOffset,
    ) -> unique_ptr_TurbofanCompilationJob {
        let shared = Handle::<SharedFunctionInfo>::internal_new_T_Isolate_ptr_8d6f3(
            JSFunction::shared(function.internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
        unique_ptr_TurbofanCompilationJob::__Cr_new_T_192_5224d::<PipelineCompilationJob>(
            &mut rt::scoped(make_unique_PipelineCompilationJob_0(isolate, shared, function, osr_offset, code_kind)).0,
        )
    }
}

impl PipelineImpl {
    /// Substep B.1. Produce a scheduled graph.
    pub unsafe fn ComputeScheduledGraph(this: *mut Self) -> bool {
        let data = (*this).data_;
        // We should only schedule the graph if it is not scheduled yet.
        if !Self::Run_ComputeSchedulePhase(this) {
            return false;
        }
        TraceScheduleAndVerify(TFPipelineData::info(data), data, TFPipelineData::schedule(data), c"schedule".as_ptr());
        true
    }

    pub unsafe fn info(this: *const Self) -> *mut OptimizedCompilationInfo { TFPipelineData::info((*this).data_) }

    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { TFPipelineData::isolate((*this).data_) }

    pub unsafe fn code_generator(this: *const Self) -> *mut CodeGenerator {
        TFPipelineData::code_generator((*this).data_)
    }

    pub unsafe fn observe_node_manager(this: *const Self) -> *mut ObserveNodeManager {
        TFPipelineData::observe_node_manager((*this).data_)
    }
}

pub unsafe fn op_shl(out: *mut ostream, s: *const InstructionRangesAsJSON) -> *mut ostream {
    let max = InstructionSequence::LastInstructionIndex((*s).sequence);
    op_shl_char_traits_i8_i8_ptr(out, c", \"nodeIdToInstructionRange\": {".as_ptr());
    let mut need_comma = false;
    let mut i: usize = 0;
    while i < ZoneVector_pair_i32_i32::size((*s).instr_origins) {
        'next: {
            let offset = *ZoneVector_pair_i32_i32::op_index_const((*s).instr_origins, i);
            if offset.first == -1 {
                break 'next;
            }
            let first = max.wrapping_sub(offset.first).wrapping_add(1);
            let second = max.wrapping_sub(offset.second).wrapping_add(1);
            if need_comma {
                op_shl_char_traits_i8_i8_ptr(out, c", ".as_ptr());
            }
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(
                                ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(out, c"\"".as_ptr()), i),
                                c"\": [".as_ptr(),
                            ),
                            first,
                        ),
                        c", ".as_ptr(),
                    ),
                    second,
                ),
                c"]".as_ptr(),
            );
            need_comma = true;
        }
        i = i.wrapping_add(1);
    }
    op_shl_char_traits_i8_i8_ptr(out, c"}".as_ptr());
    op_shl_char_traits_i8_i8_ptr(out, c", \"blockIdToInstructionRange\": {".as_ptr());
    need_comma = false;
    let range_1 = InstructionSequence::instruction_blocks((*s).sequence);
    for block in rt::values(
        ZoneVector::<*mut InstructionBlock>::begin_const(range_1),
        ZoneVector::<*mut InstructionBlock>::end_const(range_1),
    ) {
        if need_comma {
            op_shl_char_traits_i8_i8_ptr(out, c", ".as_ptr());
        }
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_RpoNumber_ref(
                                op_shl_char_traits_i8_i8_ptr(out, c"\"".as_ptr()),
                                &InstructionBlock::rpo_number(block),
                            ),
                            c"\": [".as_ptr(),
                        ),
                        InstructionBlock::code_start(block),
                    ),
                    c", ".as_ptr(),
                ),
                InstructionBlock::code_end(block),
            ),
            c"]".as_ptr(),
        );
        need_comma = true;
    }
    op_shl_char_traits_i8_i8_ptr(out, c"}".as_ptr());
    out
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionRangesAsJSON {
    pub sequence: *const InstructionSequence,
    pub instr_origins: *const ZoneVector_pair_i32_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pipeline {
    pub _empty: u8,
}
