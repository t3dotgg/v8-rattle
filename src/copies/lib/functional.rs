// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/function.h, third_party/libc++/src/include/__functional/hash.h, third_party/libc++/src/include/__functional/operations.h, third_party/libc++/src/include/__functional/ranges_operations.h, third_party/libc++/src/include/__functional/reference_wrapper.h

use crate::builtin_definitions::builtin;
use crate::include::v8_callbacks::CrashKeySize;
use crate::include::v8_platform::{JobDelegate, TraceStateObserver};
use crate::include::v8_snapshot::StartupData;
use crate::include::v8_wasm::{CompiledWasmModule, ModuleCachingInterface};
use crate::lib::{functional, variant};
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::functional::{
    EqualToVoid, HashPtr, LessVoid, RangesLess, __hash_impl, __hash_impl_2, __is_null_fn, __is_null_fn_2, __policy,
    __policy_func, __policy_func_100, __policy_func_105, __policy_func_117, __policy_func_118, __policy_func_120,
    __policy_func_19, __policy_func_4, __policy_func_6, __policy_func_72, __policy_func_73, __policy_func_81,
    __policy_func_82, __policy_func_83, __policy_func_85, __policy_func_97, __policy_storage,
    __throw_bad_function_call_2, equal_to, function_28, function_3, function_41, function_5, function_6, function_8,
    function_9, greater, hash, less,
};
use crate::lib::memory::{allocator, shared_ptr};
use crate::lib::ostream::ostream;
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, cmp, string};
use crate::lib::string_view::{string_view, u16string_view};
use crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar;
use crate::lib::third_party::icu::source::i18n::unicode::coll::Collator;
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::FormattedValue;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OwnedRelativeTo::OwnedRelativeTo;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::TemporalError;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{ResultDuration,
ResultInstant, ResultParsedDate, ResultParsedDateTime, ResultParsedZonedDateTime, ResultPlainTime, result};
use crate::lib::type_traits::{
    __invoke_r, __invoke_r_2, __invoke_r_4, __invoke_r_6, __invoke_r_move, __invoke_r_ref_t_node,
    __invoke_r_ref_void_2, __invoke_r_void, __invoke_r_void_4, __invoke_r_void_5, false_type,
};
use crate::lib::typeinfo::type_info;
use crate::lib::utility::pair;
use crate::lib::variant::{VariantWasmModuleObject, monostate};
use crate::lib::vector::vector;
use crate::src::base::once::CallOnceClosure;
use crate::src::base::template_meta_programming::list::List1MachineLoweringReducer;
use crate::src::base::thread_id::ThreadId;
use crate::src::baseline::baseline_compiler::{
    TryEmitInlineSmiCompareClosure, TryEmitInlineSmiCompareClosure_2, VisitLogicalNotClosure, VisitTestNullClosure,
    VisitTestReferenceEqualClosure, VisitTestUndefinedClosure, VisitToBooleanLogicalNotClosure,
};
use crate::src::builtins::builtins::{Builtin, lt};
use crate::src::codegen::external_reference::{ExternalReference, eq};
use crate::src::codegen::label::{Label, LabelDistance};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::{TNode, UintPtrT, Word32T};
use crate::src::common::globals::{
    BranchHint, ConvertReceiverMode, CreateArgumentsType, IsStaticFlag, SilenceNanMode, VariableMode, WasmCodePointer,
};
use crate::src::common::operation::Operation;
use crate::src::compiler::{
    common_operator, feedback_source, heap_refs, js_operator, machine_operator, turbofan_types, use_info,
    wasm_compiler_definitions,
};
use crate::src::compiler::access_info::{
    ComputeAccessorDescriptorAccessInfoClosure, ComputeDictionaryProtoAccessInfoClosure,
};
use crate::src::compiler::backend::instruction::RpoNumber;
use crate::src::compiler::backend::register_allocator::{
    LinearScanAllocatorComputeStateFromManyPredecessorsClosure,
    LinearScanAllocatorComputeStateFromManyPredecessorsClosure_2, LinearScanAllocatorUpdateDeferredFixedRangesClosure,
    LinearScanAllocatorUpdateDeferredFixedRangesClosure_2, LiveRange, TopLevelLiveRange,
};
use crate::src::compiler::code_assembler::CodeAssemblerState;
use crate::src::compiler::common_operator::{
    AssertParameters, BranchParameters, DeoptimizeParameters, ExitMachineGraphParameters, IfValueParameters,
    LoadTrustedPointerParameters, ObjectStateInfo, ParameterInfo, RegionObservability, RelocatablePtrConstantInfo,
    SLVerifierHintParameters, SelectParameters, SparseInputMask, TypedObjectStateInfo, TypedStateValueInfo,
    eq_assert_parameters, eq_deoptimize_parameters, eq_exit_machine_graph_parameters, eq_if_value_parameters,
    eq_parameter_info, eq_relocatable_ptr_constant_info, eq_select_parameters, eq_sl_verifier_hint_parameters,
    eq_sparse_input_mask, eq_typed_state_value_info,
};
use crate::src::compiler::escape_analysis::{EffectGraphReducerReduction, EscapeAnalysisClosure, Variable};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::{FrameStateInfo, eq_frame_state_info};
use crate::src::compiler::globals::{CheckForMinusZeroMode, StackCheckKind};
use crate::src::compiler::graph_assembler::{
    ArrayBufferViewAccessBuilderBuildByteLengthClosure, ArrayBufferViewAccessBuilderBuildByteLengthClosure_10,
    ArrayBufferViewAccessBuilderBuildByteLengthClosure_11, ArrayBufferViewAccessBuilderBuildByteLengthClosure_12,
    ArrayBufferViewAccessBuilderBuildByteLengthClosure_2, ArrayBufferViewAccessBuilderBuildByteLengthClosure_3,
    ArrayBufferViewAccessBuilderBuildByteLengthClosure_4, ArrayBufferViewAccessBuilderBuildByteLengthClosure_5,
    ArrayBufferViewAccessBuilderBuildByteLengthClosure_6, ArrayBufferViewAccessBuilderBuildByteLengthClosure_7,
    ArrayBufferViewAccessBuilderBuildByteLengthClosure_8, ArrayBufferViewAccessBuilderBuildByteLengthClosure_9,
    ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure,
    ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_2,
    ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_3,
    ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_4,
    ArrayBufferViewAccessBuilderBuildLengthClosure, ArrayBufferViewAccessBuilderBuildLengthClosure_10,
    ArrayBufferViewAccessBuilderBuildLengthClosure_11, ArrayBufferViewAccessBuilderBuildLengthClosure_12,
    ArrayBufferViewAccessBuilderBuildLengthClosure_2, ArrayBufferViewAccessBuilderBuildLengthClosure_3,
    ArrayBufferViewAccessBuilderBuildLengthClosure_4, ArrayBufferViewAccessBuilderBuildLengthClosure_5,
    ArrayBufferViewAccessBuilderBuildLengthClosure_6, ArrayBufferViewAccessBuilderBuildLengthClosure_7,
    ArrayBufferViewAccessBuilderBuildLengthClosure_8, ArrayBufferViewAccessBuilderBuildLengthClosure_9,
    JSCallRuntime1Closure, JSCallRuntime2Closure,
};
use crate::src::compiler::heap_refs::{
    HeapObjectRef, InstanceSizeWithMinSlackClosure, MapRef, ScopeInfoRef, SharedFunctionInfoRef, eq_object_ref,
};
use crate::src::compiler::js_call_reducer::{
    CallPromiseExecutorClosure, CallPromiseRejectClosure, CopyNodeClosure, ForeverClosure,
    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure,
    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_2,
    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_3,
    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure,
    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure_2,
    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure,
    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2,
    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3,
    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4,
    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_5,
    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_6,
    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure,
    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_2,
    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_3, JSCall2Closure, JSCall3Closure,
    JSCall4Closure, JSCallReducerAssemblerClosure, JSCallReducerAssemblerFor1ZeroUntilClosure,
    JSCallReducerAssemblerFor1ZeroUntilClosure_2, JSCallReducerAssemblerForZeroUntilClosure,
    JSCallReducerAssemblerForZeroUntilClosure_2, JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure,
    JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure_2,
    JSCallReducerAssemblerReduceStringPrototypeCharAtClosure,
    JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_2,
    JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_3,
    JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_4,
    JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure,
    JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_2,
    JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_3,
    JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_4,
    JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure,
    JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_2,
    JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_3,
    JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_4,
    JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_5,
    JSCallReducerAssemblerReduceStringPrototypeSliceClosure,
    JSCallReducerAssemblerReduceStringPrototypeSliceClosure_10,
    JSCallReducerAssemblerReduceStringPrototypeSliceClosure_2,
    JSCallReducerAssemblerReduceStringPrototypeSliceClosure_3,
    JSCallReducerAssemblerReduceStringPrototypeSliceClosure_4,
    JSCallReducerAssemblerReduceStringPrototypeSliceClosure_5,
    JSCallReducerAssemblerReduceStringPrototypeSliceClosure_6,
    JSCallReducerAssemblerReduceStringPrototypeSliceClosure_7,
    JSCallReducerAssemblerReduceStringPrototypeSliceClosure_8,
    JSCallReducerAssemblerReduceStringPrototypeSliceClosure_9,
    JSCallReducerAssemblerReduceStringPrototypeSubstringClosure,
    JSCallReducerAssemblerReduceStringPrototypeSubstringClosure_2,
    JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure,
    JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure_2, JSCallReducerReduceTypedArrayPrototypeLengthClosure,
    JSCallReducerReduceTypedArrayPrototypeLengthClosure_2,
    PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure,
    PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_2,
    PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_3, ReduceArrayPrototypeEverySomeClosure,
    ReduceArrayPrototypeFilterClosure, ReduceArrayPrototypeFindClosure, ReduceArrayPrototypeForEachClosure,
    ReduceArrayPrototypeMapClosure, ReduceStringPrototypeStartsWithClosure, ThrowIfNotCallableClosure,
};
use crate::src::compiler::js_native_context_specialization::{
    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure,
    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2,
    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3,
    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4,
    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_5,
    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_6,
};
use crate::src::compiler::js_operator::{
    CallForwardVarargsParameters, CallRuntimeParameters, CloneObjectParameters, ConstructForwardVarargsParameters,
    ConstructParameters, ContextAccess, CreateArrayIteratorParameters, CreateArrayParameters,
    CreateBoundFunctionParameters, CreateCollectionIteratorParameters, CreateFunctionContextParameters,
    CreateGeneratorObjectParameters, CreateLiteralParameters, DefineNamedOwnPropertyParameters, EmbeddedHintParameter,
    FeedbackParameter, ForInParameters, ForOfNextParameters, GetIteratorParameters, GetTemplateObjectParameters,
    JSWasmCallParameters, LoadGlobalParameters, NamedAccess, PropertyAccess, SetPrototypePropertiesParameters,
    StoreGlobalParameters, ToObjectMode, eq_call_runtime_parameters, eq_clone_object_parameters, eq_context_access,
    eq_create_array_iterator_parameters, eq_create_array_parameters, eq_create_bound_function_parameters,
    eq_create_collection_iterator_parameters, eq_create_function_context_parameters,
    eq_create_generator_object_parameters, eq_create_literal_parameters, eq_define_named_own_property_parameters,
    eq_embedded_hint_parameter, eq_feedback_parameter, eq_for_in_parameters, eq_for_of_next_parameters,
    eq_get_iterator_parameters, eq_get_template_object_parameters, eq_js_wasm_call_parameters,
    eq_load_global_parameters, eq_named_access, eq_property_access, eq_scope_info_ref,
    eq_set_prototype_properties_parameters, eq_store_global_parameters,
};
use crate::src::compiler::js_typed_lowering::{
    JSTypedLoweringReduceJSLoadContextClosure, JSTypedLoweringReduceJSLoadContextClosure_2,
    JSTypedLoweringReduceJSLoadContextClosure_3, JSTypedLoweringReduceJSLoadContextClosure_4,
    JSTypedLoweringReduceJSLoadContextClosure_5, JSTypedLoweringReduceJSLoadContextClosure_6,
    JSTypedLoweringReduceJSLoadContextClosure_7, JSTypedLoweringReduceJSLoadContextClosure_8,
    JSTypedLoweringReduceJSStoreContextClosure, JSTypedLoweringReduceJSStoreContextClosure_2,
    JSTypedLoweringReduceJSStoreContextClosure_3, JSTypedLoweringReduceJSStoreContextClosure_4,
};
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::machine_operator::{
    AtomicLoadParameters, AtomicOpParameters, AtomicStoreParameters, LoadLaneParameters, LoadTransformParameters,
    S128ImmediateParameter, ShiftKind, StackSlotRepresentation, StoreLaneParameters, StorePairRepresentation,
    StoreRepresentation, TruncateKind, eq_atomic_load_parameters, eq_atomic_op_parameters, eq_atomic_store_parameters,
    eq_load_lane_parameters, eq_load_transform_parameters, eq_stack_slot_representation, eq_store_lane_parameters,
};
use crate::src::compiler::map_inference::{AnyOfInstanceTypesAreClosure, MapInferenceAllOfInstanceTypesAreClosure};
use crate::src::compiler::node::Node;
use crate::src::compiler::pipeline::{
    NewBytecodeHandlerCompilationJobClosure, NewBytecodeHandlerCompilationJobTSAClosure,
    NewCSLinkageCodeStubBuiltinCompilationJobClosure, NewJSLinkageCodeStubBuiltinCompilationJobClosure,
};
use crate::src::compiler::simplified_operator::{
    AllocateParameters, AssertNotNullParameters, BigIntOperationHint, BigIntOperationParameters, CheckBoundsParameters,
    CheckFloat64HoleParameters, CheckHomomorphicParameters, CheckIfParameters, CheckMapsParameters,
    CheckMinusZeroParameters, CheckParameters, CheckTaggedInputParameters, ElementAccess, ElementsTransition,
    ElementsTransitionWithMultipleSources, FastApiCallParameters, FieldAccess, GrowFastElementsParameters,
    LoadDictionaryFieldParameters, NewArgumentsElementsParameters, NumberOperationHint, NumberOperationParameters,
    ObjectAccess, SpeculativeBigIntAsNParameters, TransitionAndStoreElementParameters,
    TransitionAndStoreNonNumberElementParameters, TransitionAndStoreNumberElementParameters, WasmElementInfo,
    WasmFieldInfo, eq_allocate_parameters, eq_assert_not_null_parameters, eq_bigint_operation_parameters,
    eq_check_bounds_parameters, eq_check_float64_hole_parameters, eq_check_homomorphic_parameters,
    eq_check_if_parameters, eq_check_maps_parameters, eq_check_minus_zero_parameters, eq_check_parameters,
    eq_check_tagged_input_parameters, eq_element_access, eq_elements_transition,
    eq_elements_transition_with_multiple_sources, eq_fast_api_call_parameters, eq_field_access,
    eq_grow_fast_elements_parameters, eq_load_dictionary_field_parameters, eq_new_arguments_elements_parameters,
    eq_number_operation_parameters, eq_object_access, eq_speculative_bigint_as_n_parameters,
    eq_transition_and_store_element_parameters, eq_transition_and_store_non_number_element_parameters,
    eq_transition_and_store_number_element_parameters, eq_wasm_element_info, eq_wasm_field_info,
};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterfaceAssertTypesReducer, AssemblerOpInterfaceTypedOptimizationsReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::fast_api_call_lowering_reducer::FastApiCallLoweringReducer;
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex, V, Word32};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::MemoryAddress;
use crate::src::compiler::turboshaft::machine_lowering_reducer::{
    MachineLoweringReducerCreateSubstringClosure, MachineLoweringReducerCreateSubstringClosure_2,
    ReduceDoubleArrayMinMaxClosure, ReduceNewArrayClosure, ReduceStringLocaleCompareIntlClosure,
};
use crate::src::compiler::turboshaft::phase::{
    PrintTurboshaftGraphForTurbolizerClosure, PrintTurboshaftGraphForTurbolizerClosure_2,
    PrintTurboshaftGraphForTurbolizerClosure_3, PrintTurboshaftGraphForTurbolizerClosure_4,
};
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::type_inference_analysis::{
    TypeInferenceAnalysisRefineTypesAfterBranchClosure, TypeInferenceAnalysisRefineTypesAfterBranchClosure_2,
};
use crate::src::compiler::turboshaft::type_inference_reducer::{
    AnalyzeClosure, TypeInferenceReducerRefineTypesAfterBranchClosure,
    TypeInferenceReducerRefineTypesAfterBranchClosure_2,
};
use crate::src::compiler::turboshaft::typer::{
    AddClosure, DivideClosure, MaxClosure, MinClosure, MultiplyClosure, PowerClosure, SubtractClosure,
};
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducerMachineOptimizationReducerSelectLoweringReducer;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmMemoryAddress;
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::compiler::use_info::UseInfo;
use crate::src::compiler::wasm_compiler_definitions::WasmTypeCheckConfig;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::ScheduleIdleTaskFromAnyThreadClosure;
use crate::src::copies::base::once;
use crate::src::copies::base::once::CallOnceClosureCodeRange;
use crate::src::copies::lib::type_traits;
use crate::src::copies::lib::tuple::{TupleValueNode, cmp_value_node, eq_i32};
use crate::src::copies::lib::type_traits::__invoke_r_bool;
use crate::src::copies::lib::utility::{eq_store_representation, eq_u32_i32, eq_u32_machine_type};
use crate::src::debug::debug::{
    ClearAllBreakPointsClosure, ClearAllDebuggerHintsClosure, OnExceptionClosure, RemoveAllCoverageInfosClosure,
};
use crate::src::debug::debug_interface::{
    GetPrivateMembersClosure, GetPrivateMembersClosure_2, GetPrivateMembersClosure_3, GetPrivateMembersClosure_4,
};
use crate::src::debug::debug_scopes::{
    DeclaresLocalsClosure, GetVariableInfoClosure, ScopeIteratorScopeType, ScopeObjectClosure,
};
use crate::src::execution::isolate::{Isolate, PromiseHandler};
use crate::src::handles::global_handles::PostGarbageCollectionProcessingClosure;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::finalization_registry_cleanup_task::RunInternalClosure;
use crate::src::heap::heap::Heap;
use crate::src::heap::mark_compact::{
    ClearFlushedJsFunctionsClosure, FlushSFIClosure, MarkCompactCollectorClearNonLiveReferencesClosure,
    MarkCompactCollectorClearNonLiveReferencesClosure_10, MarkCompactCollectorClearNonLiveReferencesClosure_11,
    MarkCompactCollectorClearNonLiveReferencesClosure_12, MarkCompactCollectorClearNonLiveReferencesClosure_13,
    MarkCompactCollectorClearNonLiveReferencesClosure_14, MarkCompactCollectorClearNonLiveReferencesClosure_15,
    MarkCompactCollectorClearNonLiveReferencesClosure_16, MarkCompactCollectorClearNonLiveReferencesClosure_17,
    MarkCompactCollectorClearNonLiveReferencesClosure_2, MarkCompactCollectorClearNonLiveReferencesClosure_3,
    MarkCompactCollectorClearNonLiveReferencesClosure_4, MarkCompactCollectorClearNonLiveReferencesClosure_5,
    MarkCompactCollectorClearNonLiveReferencesClosure_6, MarkCompactCollectorClearNonLiveReferencesClosure_7,
    MarkCompactCollectorClearNonLiveReferencesClosure_8, MarkCompactCollectorClearNonLiveReferencesClosure_9,
    MarkCompactCollectorFlushBytecodeFromSFIClosure, MarkCompactCollectorFlushBytecodeFromSFIClosure_2, ParallelItem,
    ProcessJSWeakRefsClosure,
};
use crate::src::heap::memory_measurement::{ScheduleGCTaskClosure, ScheduleReportingTaskClosure};
use crate::src::heap::scavenger::{ProcessWeakCellsClosure, ScavengerCollectorCollectGarbageClosure};
use crate::src::ic::ic::UpdateStoreElementClosure;
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::v8_console::{ProfileClosure, ProfileEndClosure};
use crate::src::inspector::v8_console_message::{AddMessageClosure, ClearClosure};
use crate::src::inspector::v8_debugger::{
    CaptureStackTraceClosure, DisableClosure, IsFunctionBlackboxedClosure,
    QuitMessageLoopIfAgentsFinishedInstrumentationClosure, ScriptCompiledClosure, ShouldBeSkippedClosure,
    ShouldEnterFunctionClosure, V8DebuggerBreakOnInstrumentationClosure, V8DebuggerBreakOnInstrumentationClosure_2,
    V8DebuggerBreakOnInstrumentationClosure_3, V8DebuggerHandleProgramBreakClosure,
    V8DebuggerHandleProgramBreakClosure_2, V8DebuggerHandleProgramBreakClosure_3,
    V8DebuggerHandleProgramBreakClosure_4,
};
use crate::src::inspector::v8_inspector_impl::{
    ContextCollectedClosure, ContextCreatedClosure, V8InspectorImplResetContextGroupClosure,
};
use crate::src::inspector::v8_inspector_session_impl::{
    DiscardInjectedScriptsClosure, ReleaseObjectGroupClosure, ReportAllContextsClosure,
    SetCustomObjectFormatterEnabledClosure, V8InspectorSessionImpl,
};
use crate::src::inspector::v8_runtime_agent_impl::{
    AddBindingClosure, BindingCallbackClosure, ResetClosure, RestoreClosure,
};
use crate::src::interpreter::bytecode_operands::OperandScale;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::interpreter::interpreter::InitializeClosure;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_graph_builder::{AllOfInstanceTypesAreClosure, VisitJumpLoopClosure};
use crate::src::maglev::maglev_ir::PropertyKey;
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
use crate::src::objects::backing_store::AllocateClosure;
use crate::src::objects::code::Code;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::deoptimization_data::DeoptimizationLiteralReadClosure;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::intl_objects::{
    AvailableCollationsClosure, AvailableNumberingSystemsClosure, AvailableNumberingSystemsClosure_2,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_locale::GetKeywordValuesFromLocaleClosure;
use crate::src::objects::js_temporal_objects::{
    GetTemporalRelativeToOptionHandleUndefinedClosure, GetTemporalRelativeToOptionHandleUndefinedClosure_2,
    ToTemporalDateClosure, ToTemporalDateClosure_2, ToTemporalDateTimeClosure, ToTemporalDateTimeClosure_2,
    ToTemporalDurationRustClosure, ToTemporalDurationRustClosure_2, ToTemporalInstantClosure,
    ToTemporalInstantClosure_2, ToTemporalMonthDayClosure, ToTemporalMonthDayClosure_2, ToTemporalTimeClosure,
    ToTemporalTimeClosure_2, ToTemporalYearMonthClosure, ToTemporalYearMonthClosure_2, ToTemporalZonedDateTimeClosure,
    ToTemporalZonedDateTimeClosure_2,
};
use crate::src::objects::map::{ComputeMinObjectSlackClosure, Map};
use crate::src::objects::map_updater::{
    MapUpdaterCompleteInobjectSlackTrackingClosure, MapUpdaterCompleteInobjectSlackTrackingClosure_2,
};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Boolean;
use crate::src::objects::shared_function_info::SharedFunctionInfoClosure;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::struct_::AccessorPair;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi};
use crate::src::objects::type_hints::{BinaryOperationHint, CompareOperationHint};
use crate::src::objects::union::Number;
use crate::src::profiler::heap_snapshot_generator::CollectTemporaryNativeContextTagsClosure;
use crate::src::regexp::regexp_bytecodes;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::wasm::module_compiler::{BigUnit, NonblockingPriorityUnit};
use crate::src::wasm::turboshaft_graph_interface::{
    ArrayFillImplClosure, TurboshaftGraphBuildingInterfaceArrayCopyClosure,
    TurboshaftGraphBuildingInterfaceArrayCopyClosure_2,
};
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_js::{
    ImplSetMoreFunctionsCanBeSerializedCallbackClosure, WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure,
};
use crate::src::wasm::wasm_stack_wrapper_cache::StackEntryWrapperCacheKey;
use crate::src::zone::zone::Zone;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::function_4;

pub unsafe fn __is_null(__ptr: Option<unsafe fn(*mut Heap, usize, usize, bool)>) -> bool { __ptr.is_none() }

pub static CREATE_POLICY_CREATE_SUBSTRING_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_create_substring_closure_3),
    __destroy: Some(__policy::__large_destroy_c_create_substring_closure_4),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_ON_EXCEPTION_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_on_exception_closure),
    __destroy: Some(__policy::__large_destroy_c_on_exception_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_JS_CALL3_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_js_call3_closure),
    __destroy: Some(__policy::__large_destroy_c_js_call3_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_JS_CALL2_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_js_call2_closure),
    __destroy: Some(__policy::__large_destroy_c_js_call2_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_NEW_ARRAY_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_new_array_closure),
    __destroy: Some(__policy::__large_destroy_c_reduce_new_array_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_ARRAY_PROTOTYPE_FILTER_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_array_prototype_filter_closure),
    __destroy: Some(__policy::__large_destroy_c_reduce_array_prototype_filter_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_DOUBLE_ARRAY_MIN_MAX_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_double_array_min_max_closure),
    __destroy: Some(__policy::__large_destroy_c_reduce_double_array_min_max_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_CALL_PROMISE_EXECUTOR_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_call_promise_executor_closure),
    __destroy: Some(__policy::__large_destroy_c_call_promise_executor_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_BINDING_CALLBACK_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_binding_callback_closure),
    __destroy: Some(__policy::__large_destroy_c_binding_callback_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_ARRAY_PROTOTYPE_EVERY_SOME_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_array_prototype_every_some_closure),
    __destroy: Some(__policy::__large_destroy_c_reduce_array_prototype_every_some_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_COLLECT_TEMPORARY_NATIVE_CONTEXT_TAGS_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_collect_temporary_native_context_tags_closure),
        __destroy: Some(__policy::__large_destroy_c_collect_temporary_native_context_tags_closure),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_REDUCE_JS_STORE_CONTEXT_CLOSURE_4: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_js_store_context_closure_4),
    __destroy: Some(__policy::__large_destroy_c_reduce_js_store_context_closure_4),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_BUILD_DETACHED_OR_OUT_OF_BOUNDS_CHECK_CLOSURE_2: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_build_detached_or_out_of_bounds_check_closure_2),
        __destroy: Some(__policy::__large_destroy_c_build_detached_or_out_of_bounds_check_closure_2),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_HANDLE_PROGRAM_BREAK_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_handle_program_break_closure),
    __destroy: Some(__policy::__large_destroy_c_handle_program_break_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_STRING_PROTOTYPE_SLICE_CLOSURE_3: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_string_prototype_slice_closure_4),
    __destroy: Some(__policy::__large_destroy_c_reduce_string_prototype_slice_closure_4),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_CONTEXT_CREATED_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_context_created_closure),
    __destroy: Some(__policy::__large_destroy_c_context_created_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_SCRIPT_COMPILED_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_script_compiled_closure),
    __destroy: Some(__policy::__large_destroy_c_script_compiled_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_PROMISE_CONSTRUCTOR_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_promise_constructor_closure_3),
    __destroy: Some(__policy::__large_destroy_c_reduce_promise_constructor_closure_3),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_STRING_PROTOTYPE_CHAR_AT_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_string_prototype_char_at_closure),
    __destroy: Some(__policy::__large_destroy_c_reduce_string_prototype_char_at_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_BUILD_LENGTH_CLOSURE_5: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_build_length_closure_7),
    __destroy: Some(__policy::__large_destroy_c_build_length_closure_7),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_PROMISE_CONSTRUCTOR_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_promise_constructor_closure_2),
    __destroy: Some(__policy::__large_destroy_c_reduce_promise_constructor_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_STRING_PROTOTYPE_SLICE_CLOSURE_4: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_string_prototype_slice_closure_3),
    __destroy: Some(__policy::__large_destroy_c_reduce_string_prototype_slice_closure_3),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_BUILD_LENGTH_CLOSURE_7: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_build_length_closure_4),
    __destroy: Some(__policy::__large_destroy_c_build_length_closure_4),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_STRING_PROTOTYPE_ENDS_WITH_CLOSURE_3: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_string_prototype_ends_with_closure),
    __destroy: Some(__policy::__large_destroy_c_reduce_string_prototype_ends_with_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_SHOULD_BE_SKIPPED_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_should_be_skipped_closure),
    __destroy: Some(__policy::__large_destroy_c_should_be_skipped_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_STRING_PROTOTYPE_CHAR_CODE_AT_CLOSURE_2: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_reduce_string_prototype_char_code_at_closure_2),
        __destroy: Some(__policy::__large_destroy_c_reduce_string_prototype_char_code_at_closure_2),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_BUILD_BYTE_LENGTH_CLOSURE_5: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_build_byte_length_closure_7),
    __destroy: Some(__policy::__large_destroy_c_build_byte_length_closure_7),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_SET_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_CLOSURE_2: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_set_more_functions_can_be_serialized_callback_closure_2),
        __destroy: Some(__policy::__large_destroy_c_set_more_functions_can_be_serialized_callback_closure_2),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_BUILD_LENGTH_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_build_length_closure_2),
    __destroy: Some(__policy::__large_destroy_c_build_length_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_STRING_PROTOTYPE_SLICE_CLOSURE_5: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_string_prototype_slice_closure_2),
    __destroy: Some(__policy::__large_destroy_c_reduce_string_prototype_slice_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_COMPUTE_DICTIONARY_PROTO_ACCESS_INFO_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_compute_dictionary_proto_access_info_closure),
    __destroy: Some(__policy::__large_destroy_c_compute_dictionary_proto_access_info_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_THROW_IF_NOT_CALLABLE_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_throw_if_not_callable_closure),
    __destroy: Some(__policy::__large_destroy_c_throw_if_not_callable_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_STRING_PROTOTYPE_STARTS_WITH_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_string_prototype_starts_with_closure),
    __destroy: Some(__policy::__large_destroy_c_reduce_string_prototype_starts_with_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_STRING_PROTOTYPE_ENDS_WITH_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_string_prototype_ends_with_closure_2),
    __destroy: Some(__policy::__large_destroy_c_reduce_string_prototype_ends_with_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_CREATE_SUBSTRING_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_create_substring_closure_2),
    __destroy: Some(__policy::__large_destroy_c_create_substring_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_STRING_PROTOTYPE_SLICE_CLOSURE_6: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_string_prototype_slice_closure),
    __destroy: Some(__policy::__large_destroy_c_reduce_string_prototype_slice_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_ARRAY_PROTOTYPE_MAP_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_array_prototype_map_closure),
    __destroy: Some(__policy::__large_destroy_c_reduce_array_prototype_map_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_COMPUTE_ACCESSOR_DESCRIPTOR_ACCESS_INFO_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_compute_accessor_descriptor_access_info_closure),
        __destroy: Some(__policy::__large_destroy_c_compute_accessor_descriptor_access_info_closure),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_REDUCE_JS_STORE_CONTEXT_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_js_store_context_closure),
    __destroy: Some(__policy::__large_destroy_c_reduce_js_store_context_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_BUILD_LENGTH_CLOSURE_3: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_build_length_closure_3),
    __destroy: Some(__policy::__large_destroy_c_build_length_closure_3),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_ARRAY_PROTOTYPE_REDUCE_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_array_prototype_reduce_closure),
    __destroy: Some(__policy::__large_destroy_c_reduce_array_prototype_reduce_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_ARRAY_PROTOTYPE_SORT_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_array_prototype_sort_closure_2),
    __destroy: Some(__policy::__large_destroy_c_reduce_array_prototype_sort_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_JS_CALL_RUNTIME2_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_js_call_runtime2_closure),
    __destroy: Some(__policy::__large_destroy_c_js_call_runtime2_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_ADD_BINDING_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_add_binding_closure),
    __destroy: Some(__policy::__large_destroy_c_add_binding_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_STRING_PROTOTYPE_SLICE_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_string_prototype_slice_closure_6),
    __destroy: Some(__policy::__large_destroy_c_reduce_string_prototype_slice_closure_6),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_BUILD_BYTE_LENGTH_CLOSURE_3: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_build_byte_length_closure_4),
    __destroy: Some(__policy::__large_destroy_c_build_byte_length_closure_4),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_BUILD_LENGTH_CLOSURE_8: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_build_length_closure_6),
    __destroy: Some(__policy::__large_destroy_c_build_length_closure_6),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_CLEAR_NON_LIVE_REFERENCES_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_clear_non_live_references_closure),
    __destroy: Some(__policy::__large_destroy_c_clear_non_live_references_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_BUILD_BYTE_LENGTH_CLOSURE_6: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_build_byte_length_closure_3),
    __destroy: Some(__policy::__large_destroy_c_build_byte_length_closure_3),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_SET_MORE_FUNCTIONS_CAN_BE_SERIALIZED_CALLBACK_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_set_more_functions_can_be_serialized_callback_closure),
        __destroy: Some(__policy::__large_destroy_c_set_more_functions_can_be_serialized_callback_closure),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_REDUCE_STRING_PROTOTYPE_ENDS_WITH_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_string_prototype_ends_with_closure_3),
    __destroy: Some(__policy::__large_destroy_c_reduce_string_prototype_ends_with_closure_3),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_BUILD_LENGTH_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_build_length_closure),
    __destroy: Some(__policy::__large_destroy_c_build_length_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_JS_STORE_CONTEXT_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_js_store_context_closure_2),
    __destroy: Some(__policy::__large_destroy_c_reduce_js_store_context_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_BUILD_DETACHED_OR_OUT_OF_BOUNDS_CHECK_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_build_detached_or_out_of_bounds_check_closure),
        __destroy: Some(__policy::__large_destroy_c_build_detached_or_out_of_bounds_check_closure),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_REDUCE_STRING_PROTOTYPE_CHAR_CODE_AT_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_string_prototype_char_code_at_closure),
    __destroy: Some(__policy::__large_destroy_c_reduce_string_prototype_char_code_at_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REFINE_TYPES_AFTER_BRANCH_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_refine_types_after_branch_closure),
    __destroy: Some(__policy::__large_destroy_c_refine_types_after_branch_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_JS_CALL_WITH_ARRAY_LIKE_OR_SPREAD_OF_EMPTY_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_reduce_js_call_with_array_like_or_spread_of_empty_closure),
        __destroy: Some(__policy::__large_destroy_c_reduce_js_call_with_array_like_or_spread_of_empty_closure),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_REDUCE_ARRAY_PROTOTYPE_REDUCE_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_array_prototype_reduce_closure_2),
    __destroy: Some(__policy::__large_destroy_c_reduce_array_prototype_reduce_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_ARRAY_PROTOTYPE_AT_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_array_prototype_at_closure),
    __destroy: Some(__policy::__large_destroy_c_reduce_array_prototype_at_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_BUILD_BYTE_LENGTH_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_build_byte_length_closure_2),
    __destroy: Some(__policy::__large_destroy_c_build_byte_length_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TRY_EMIT_INLINE_SMI_COMPARE_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_try_emit_inline_smi_compare_closure),
    __destroy: Some(__policy::__large_destroy_c_try_emit_inline_smi_compare_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_JS_CALL4_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_js_call4_closure),
    __destroy: Some(__policy::__large_destroy_c_js_call4_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_ARRAY_PROTOTYPE_INDEX_OF_INCLUDES_CLOSURE: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_reduce_array_prototype_index_of_includes_closure),
        __destroy: Some(__policy::__large_destroy_c_reduce_array_prototype_index_of_includes_closure),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_REDUCE_ARRAY_PROTOTYPE_SORT_CLOSURE_3: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_array_prototype_sort_closure),
    __destroy: Some(__policy::__large_destroy_c_reduce_array_prototype_sort_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_BUILD_LENGTH_CLOSURE_4: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_build_length_closure_5),
    __destroy: Some(__policy::__large_destroy_c_build_length_closure_5),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_ARRAY_PROTOTYPE_FIND_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_array_prototype_find_closure),
    __destroy: Some(__policy::__large_destroy_c_reduce_array_prototype_find_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_BUILD_BYTE_LENGTH_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_build_byte_length_closure),
    __destroy: Some(__policy::__large_destroy_c_build_byte_length_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REFINE_TYPES_AFTER_BRANCH_CLOSURE_3: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_refine_types_after_branch_closure_2),
    __destroy: Some(__policy::__large_destroy_c_refine_types_after_branch_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_ARRAY_PROTOTYPE_FOR_EACH_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_array_prototype_for_each_closure),
    __destroy: Some(__policy::__large_destroy_c_reduce_array_prototype_for_each_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_SHOULD_ENTER_FUNCTION_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_should_enter_function_closure),
    __destroy: Some(__policy::__large_destroy_c_should_enter_function_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_ARRAY_FILL_IMPL_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_array_fill_impl_closure),
    __destroy: Some(__policy::__large_destroy_c_array_fill_impl_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_CALL_PROMISE_REJECT_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_call_promise_reject_closure),
    __destroy: Some(__policy::__large_destroy_c_call_promise_reject_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_TRY_EMIT_INLINE_SMI_COMPARE_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_try_emit_inline_smi_compare_closure_2),
    __destroy: Some(__policy::__large_destroy_c_try_emit_inline_smi_compare_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_STRING_PROTOTYPE_CHAR_AT_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_string_prototype_char_at_closure_2),
    __destroy: Some(__policy::__large_destroy_c_reduce_string_prototype_char_at_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_IS_FUNCTION_BLACKBOXED_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_is_function_blackboxed_closure),
    __destroy: Some(__policy::__large_destroy_c_is_function_blackboxed_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_PROMISE_CONSTRUCTOR_CLOSURE_3: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_promise_constructor_closure),
    __destroy: Some(__policy::__large_destroy_c_reduce_promise_constructor_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_JS_CALL_RUNTIME1_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_js_call_runtime1_closure),
    __destroy: Some(__policy::__large_destroy_c_js_call_runtime1_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_BUILD_BYTE_LENGTH_CLOSURE_7: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_build_byte_length_closure_5),
    __destroy: Some(__policy::__large_destroy_c_build_byte_length_closure_5),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_BUILD_DETACHED_OR_OUT_OF_BOUNDS_CHECK_CLOSURE_3: rt::Const<__policy> =
    rt::Const::new(__policy {
        __clone: Some(__policy::__large_clone_c_build_detached_or_out_of_bounds_check_closure_3),
        __destroy: Some(__policy::__large_destroy_c_build_detached_or_out_of_bounds_check_closure_3),
        __is_null: false,
        __type_info: std::ptr::null::<type_info>(),
    });

pub static CREATE_POLICY_REDUCE_ARRAY_PROTOTYPE_SORT_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_array_prototype_sort_closure_3),
    __destroy: Some(__policy::__large_destroy_c_reduce_array_prototype_sort_closure_3),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_STRING_PROTOTYPE_SLICE_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_string_prototype_slice_closure_5),
    __destroy: Some(__policy::__large_destroy_c_reduce_string_prototype_slice_closure_5),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_JS_LOAD_CONTEXT_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_js_load_context_closure),
    __destroy: Some(__policy::__large_destroy_c_reduce_js_load_context_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_STRING_LOCALE_COMPARE_INTL_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_string_locale_compare_intl_closure_2),
    __destroy: Some(__policy::__large_destroy_c_reduce_string_locale_compare_intl_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_CALL_ONCE_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_call_once_closure),
    __destroy: Some(__policy::__large_destroy_c_call_once_closure),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_ARRAY_PROTOTYPE_AT_CLOSURE: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_array_prototype_at_closure_2),
    __destroy: Some(__policy::__large_destroy_c_reduce_array_prototype_at_closure_2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REDUCE_JS_STORE_CONTEXT_CLOSURE_3: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_reduce_js_store_context_closure_3),
    __destroy: Some(__policy::__large_destroy_c_reduce_js_store_context_closure_3),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_BUILD_BYTE_LENGTH_CLOSURE_4: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_build_byte_length_closure_6),
    __destroy: Some(__policy::__large_destroy_c_build_byte_length_closure_6),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_REFINE_TYPES_AFTER_BRANCH_CLOSURE_2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_refine_types_after_branch_closure_3),
    __destroy: Some(__policy::__large_destroy_c_refine_types_after_branch_closure_3),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static CREATE_POLICY_BUILD_LENGTH_CLOSURE_6: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__large_clone_c_build_length_closure_8),
    __destroy: Some(__policy::__large_destroy_c_build_length_closure_8),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

impl __policy {
    pub unsafe extern "C" fn __large_clone_c_call_once_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CallOnceClosureCodeRange>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_try_emit_inline_smi_compare_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<
            TryEmitInlineSmiCompareClosure_2<
                { Operation::StrictEqual as u8 },
                { builtin::StrictEqual_SignedSmall_Baseline },
                { builtin::StrictEqual_Generic_Baseline },
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_try_emit_inline_smi_compare_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<
            TryEmitInlineSmiCompareClosure_2<
                { Operation::Equal as u8 },
                { builtin::Equal_SignedSmall_Baseline },
                { builtin::Equal_Generic_Baseline },
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_compute_accessor_descriptor_access_info_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<ComputeAccessorDescriptorAccessInfoClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_compute_dictionary_proto_access_info_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<ComputeDictionaryProtoAccessInfoClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_js_call_runtime1_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<JSCallRuntime1Closure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_js_call_runtime2_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<JSCallRuntime2Closure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_build_length_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<ArrayBufferViewAccessBuilderBuildLengthClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_build_length_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<ArrayBufferViewAccessBuilderBuildLengthClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_build_length_closure_3(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<ArrayBufferViewAccessBuilderBuildLengthClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_build_length_closure_4(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<ArrayBufferViewAccessBuilderBuildLengthClosure_5>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_build_length_closure_5(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<ArrayBufferViewAccessBuilderBuildLengthClosure_4>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_build_length_closure_6(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<ArrayBufferViewAccessBuilderBuildLengthClosure_6>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_build_length_closure_7(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<ArrayBufferViewAccessBuilderBuildLengthClosure_7>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_build_length_closure_8(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<ArrayBufferViewAccessBuilderBuildLengthClosure_8>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_build_byte_length_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<ArrayBufferViewAccessBuilderBuildByteLengthClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_build_byte_length_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_build_byte_length_closure_3(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_4>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_build_byte_length_closure_4(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_build_byte_length_closure_5(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_5>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_build_byte_length_closure_6(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_6>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_build_byte_length_closure_7(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_7>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_build_detached_or_out_of_bounds_check_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_build_detached_or_out_of_bounds_check_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_build_detached_or_out_of_bounds_check_closure_3(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_string_prototype_starts_with_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<ReduceStringPrototypeStartsWithClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_string_prototype_ends_with_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_string_prototype_ends_with_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_string_prototype_ends_with_closure_3(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_5>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_string_prototype_char_at_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<JSCallReducerAssemblerReduceStringPrototypeCharAtClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_string_prototype_char_at_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_string_prototype_char_code_at_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_string_prototype_char_code_at_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_string_prototype_slice_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_string_prototype_slice_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_string_prototype_slice_closure_3(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_string_prototype_slice_closure_4(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_4>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_string_prototype_slice_closure_5(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_5>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_string_prototype_slice_closure_6(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_6>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_array_prototype_at_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_array_prototype_at_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_array_prototype_for_each_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<ReduceArrayPrototypeForEachClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_array_prototype_sort_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_array_prototype_sort_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_array_prototype_sort_closure_3(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_array_prototype_reduce_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_array_prototype_reduce_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_array_prototype_map_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<ReduceArrayPrototypeMapClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_array_prototype_filter_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<ReduceArrayPrototypeFilterClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_array_prototype_find_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<ReduceArrayPrototypeFindClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_array_prototype_every_some_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<ReduceArrayPrototypeEverySomeClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_array_prototype_index_of_includes_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_promise_constructor_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_promise_constructor_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_promise_constructor_closure_3(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_throw_if_not_callable_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<ThrowIfNotCallableClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_js_call_with_array_like_or_spread_of_empty_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_call_promise_executor_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CallPromiseExecutorClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_call_promise_reject_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<CallPromiseRejectClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_js_call2_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<JSCall2Closure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_js_call3_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<JSCall3Closure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_js_call4_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<JSCall4Closure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_js_load_context_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<JSTypedLoweringReduceJSLoadContextClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_js_store_context_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<JSTypedLoweringReduceJSStoreContextClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_js_store_context_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<JSTypedLoweringReduceJSStoreContextClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_js_store_context_closure_3(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<JSTypedLoweringReduceJSStoreContextClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_js_store_context_closure_4(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<JSTypedLoweringReduceJSStoreContextClosure_4>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_new_array_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<
            ReduceNewArrayClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_double_array_min_max_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<
            ReduceDoubleArrayMinMaxClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_create_substring_closure_2(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<
            MachineLoweringReducerCreateSubstringClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_create_substring_closure_3(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<
            MachineLoweringReducerCreateSubstringClosure_2<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_reduce_string_locale_compare_intl_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<
            ReduceStringLocaleCompareIntlClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_refine_types_after_branch_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<TypeInferenceAnalysisRefineTypesAfterBranchClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_refine_types_after_branch_closure_3(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<
            TypeInferenceReducerRefineTypesAfterBranchClosure<
                EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_refine_types_after_branch_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<TypeInferenceReducerRefineTypesAfterBranchClosure<AssemblerOpInterfaceAssertTypesReducer>>(
            p0,
        )
    }

    pub unsafe extern "C" fn __large_clone_c_on_exception_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<OnExceptionClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_clear_non_live_references_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<MarkCompactCollectorClearNonLiveReferencesClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_handle_program_break_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<V8DebuggerHandleProgramBreakClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_script_compiled_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<ScriptCompiledClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_is_function_blackboxed_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<IsFunctionBlackboxedClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_should_be_skipped_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<ShouldBeSkippedClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_should_enter_function_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<ShouldEnterFunctionClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_context_created_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<ContextCreatedClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_add_binding_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<AddBindingClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_binding_callback_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<BindingCallbackClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_collect_temporary_native_context_tags_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone::<CollectTemporaryNativeContextTagsClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_array_fill_impl_closure(p0: *const rt::c_void) -> *mut rt::c_void {
        Self::__large_clone::<ArrayFillImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_set_more_functions_can_be_serialized_callback_closure(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_3::<ImplSetMoreFunctionsCanBeSerializedCallbackClosure>(p0)
    }

    pub unsafe extern "C" fn __large_clone_c_set_more_functions_can_be_serialized_callback_closure_2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__large_clone_3::<WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_call_once_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CallOnceClosureCodeRange>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_try_emit_inline_smi_compare_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            TryEmitInlineSmiCompareClosure_2<
                { Operation::Equal as u8 },
                { builtin::Equal_SignedSmall_Baseline },
                { builtin::Equal_Generic_Baseline },
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_try_emit_inline_smi_compare_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            TryEmitInlineSmiCompareClosure_2<
                { Operation::StrictEqual as u8 },
                { builtin::StrictEqual_SignedSmall_Baseline },
                { builtin::StrictEqual_Generic_Baseline },
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_compute_accessor_descriptor_access_info_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<ComputeAccessorDescriptorAccessInfoClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_compute_dictionary_proto_access_info_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<ComputeDictionaryProtoAccessInfoClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_js_call_runtime1_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<JSCallRuntime1Closure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_js_call_runtime2_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<JSCallRuntime2Closure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_build_length_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<ArrayBufferViewAccessBuilderBuildLengthClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_build_length_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<ArrayBufferViewAccessBuilderBuildLengthClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_build_length_closure_3(p0: *mut rt::c_void) {
        Self::__large_destroy::<ArrayBufferViewAccessBuilderBuildLengthClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_build_length_closure_4(p0: *mut rt::c_void) {
        Self::__large_destroy::<ArrayBufferViewAccessBuilderBuildLengthClosure_5>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_build_length_closure_5(p0: *mut rt::c_void) {
        Self::__large_destroy::<ArrayBufferViewAccessBuilderBuildLengthClosure_4>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_build_length_closure_6(p0: *mut rt::c_void) {
        Self::__large_destroy::<ArrayBufferViewAccessBuilderBuildLengthClosure_6>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_build_length_closure_7(p0: *mut rt::c_void) {
        Self::__large_destroy::<ArrayBufferViewAccessBuilderBuildLengthClosure_7>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_build_length_closure_8(p0: *mut rt::c_void) {
        Self::__large_destroy::<ArrayBufferViewAccessBuilderBuildLengthClosure_8>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_build_byte_length_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<ArrayBufferViewAccessBuilderBuildByteLengthClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_build_byte_length_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_build_byte_length_closure_3(p0: *mut rt::c_void) {
        Self::__large_destroy::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_4>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_build_byte_length_closure_4(p0: *mut rt::c_void) {
        Self::__large_destroy::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_build_byte_length_closure_5(p0: *mut rt::c_void) {
        Self::__large_destroy::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_5>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_build_byte_length_closure_6(p0: *mut rt::c_void) {
        Self::__large_destroy::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_6>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_build_byte_length_closure_7(p0: *mut rt::c_void) {
        Self::__large_destroy::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_7>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_build_detached_or_out_of_bounds_check_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_build_detached_or_out_of_bounds_check_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_build_detached_or_out_of_bounds_check_closure_3(p0: *mut rt::c_void) {
        Self::__large_destroy::<ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_string_prototype_starts_with_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<ReduceStringPrototypeStartsWithClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_string_prototype_ends_with_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_string_prototype_ends_with_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_string_prototype_ends_with_closure_3(p0: *mut rt::c_void) {
        Self::__large_destroy::<JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_5>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_string_prototype_char_at_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<JSCallReducerAssemblerReduceStringPrototypeCharAtClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_string_prototype_char_at_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_string_prototype_char_code_at_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_string_prototype_char_code_at_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_string_prototype_slice_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_string_prototype_slice_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_string_prototype_slice_closure_3(p0: *mut rt::c_void) {
        Self::__large_destroy::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_string_prototype_slice_closure_4(p0: *mut rt::c_void) {
        Self::__large_destroy::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_4>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_string_prototype_slice_closure_5(p0: *mut rt::c_void) {
        Self::__large_destroy::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_5>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_string_prototype_slice_closure_6(p0: *mut rt::c_void) {
        Self::__large_destroy::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_6>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_array_prototype_at_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_array_prototype_at_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_array_prototype_for_each_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<ReduceArrayPrototypeForEachClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_array_prototype_sort_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_array_prototype_sort_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_array_prototype_sort_closure_3(p0: *mut rt::c_void) {
        Self::__large_destroy::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_array_prototype_reduce_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_array_prototype_reduce_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_array_prototype_map_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<ReduceArrayPrototypeMapClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_array_prototype_filter_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<ReduceArrayPrototypeFilterClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_array_prototype_find_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<ReduceArrayPrototypeFindClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_array_prototype_every_some_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<ReduceArrayPrototypeEverySomeClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_array_prototype_index_of_includes_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_promise_constructor_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_promise_constructor_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_promise_constructor_closure_3(p0: *mut rt::c_void) {
        Self::__large_destroy::<PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_throw_if_not_callable_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<ThrowIfNotCallableClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_js_call_with_array_like_or_spread_of_empty_closure(
        p0: *mut rt::c_void,
    ) {
        Self::__large_destroy::<JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_call_promise_executor_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CallPromiseExecutorClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_call_promise_reject_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CallPromiseRejectClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_js_call2_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<JSCall2Closure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_js_call3_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<JSCall3Closure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_js_call4_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<JSCall4Closure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_js_load_context_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<JSTypedLoweringReduceJSLoadContextClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_js_store_context_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<JSTypedLoweringReduceJSStoreContextClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_js_store_context_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<JSTypedLoweringReduceJSStoreContextClosure_2>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_js_store_context_closure_3(p0: *mut rt::c_void) {
        Self::__large_destroy::<JSTypedLoweringReduceJSStoreContextClosure_3>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_js_store_context_closure_4(p0: *mut rt::c_void) {
        Self::__large_destroy::<JSTypedLoweringReduceJSStoreContextClosure_4>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_new_array_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            ReduceNewArrayClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_double_array_min_max_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            ReduceDoubleArrayMinMaxClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_create_substring_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            MachineLoweringReducerCreateSubstringClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_create_substring_closure_4(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            MachineLoweringReducerCreateSubstringClosure_2<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_reduce_string_locale_compare_intl_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            ReduceStringLocaleCompareIntlClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_refine_types_after_branch_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<TypeInferenceAnalysisRefineTypesAfterBranchClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_refine_types_after_branch_closure_3(p0: *mut rt::c_void) {
        Self::__large_destroy::<
            TypeInferenceReducerRefineTypesAfterBranchClosure<
                EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
            >,
        >(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_refine_types_after_branch_closure_2(p0: *mut rt::c_void) {
        Self::__large_destroy::<TypeInferenceReducerRefineTypesAfterBranchClosure<AssemblerOpInterfaceAssertTypesReducer>>(
            p0,
        )
    }

    pub unsafe extern "C" fn __large_destroy_c_on_exception_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<OnExceptionClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_clear_non_live_references_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<MarkCompactCollectorClearNonLiveReferencesClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_handle_program_break_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<V8DebuggerHandleProgramBreakClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_script_compiled_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<ScriptCompiledClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_is_function_blackboxed_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<IsFunctionBlackboxedClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_should_be_skipped_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<ShouldBeSkippedClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_should_enter_function_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<ShouldEnterFunctionClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_context_created_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<ContextCreatedClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_add_binding_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<AddBindingClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_binding_callback_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<BindingCallbackClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_collect_temporary_native_context_tags_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<CollectTemporaryNativeContextTagsClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_array_fill_impl_closure(p0: *mut rt::c_void) {
        Self::__large_destroy::<ArrayFillImplClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_set_more_functions_can_be_serialized_callback_closure(
        p0: *mut rt::c_void,
    ) {
        Self::__large_destroy_2::<ImplSetMoreFunctionsCanBeSerializedCallbackClosure>(p0)
    }

    pub unsafe extern "C" fn __large_destroy_c_set_more_functions_can_be_serialized_callback_closure_2(
        p0: *mut rt::c_void,
    ) {
        Self::__large_destroy_2::<WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure>(p0)
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const i8) -> bool> {
    #[inline]
    pub unsafe fn __empty_func_str(p1: *const __policy_storage, p2: *const i8) -> bool { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn __call_func_available_numbering_systems_closure(
        __buf: *const __policy_storage,
        __args: *const i8,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AvailableNumberingSystemsClosure;
        __invoke_r_2::<
            *mut AvailableNumberingSystemsClosure,
            *const i8,
            bool,
            AvailableNumberingSystemsClosure,
            *const i8,
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_fn_str(__buf: *const __policy_storage, __args: *const i8) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Option<unsafe fn(*const i8) -> bool>;
        __invoke_r_2::<
            Option<unsafe fn(*const i8) -> bool>,
            *const i8,
            bool,
            Option<unsafe fn(*const i8) -> bool>,
            *const i8,
            0,
        >(*func, __args)
    }

    #[inline]
    pub unsafe fn new_2() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_str),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_available_numbering_systems_closure(
        this: *mut Self,
        __f: *mut AvailableNumberingSystemsClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AvailableNumberingSystemsClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_available_numbering_systems_closure);
        (*this).__policy = __policy::__create::<AvailableNumberingSystemsClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut AvailableNumberingSystemsClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<AvailableNumberingSystemsClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_fn(this: *mut Self, __f: Option<unsafe fn(*const i8) -> bool>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null_fn::<*const i8>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_fn_str);
        (*this).__policy = __policy::__create::<Option<unsafe fn(*const i8) -> bool>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut Option<unsafe fn(*const i8) -> bool>, __f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<Option<unsafe fn(*const i8) -> bool>>())
                    as *mut Option<unsafe fn(*const i8) -> bool>,
                __f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, i32) -> bool> {
    #[inline]
    pub unsafe fn __empty_func_i32(p1: *const __policy_storage, p2: i32) -> bool { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn new_4() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_i32),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn destroy_12(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, i32) -> i32> {
    #[inline]
    pub unsafe fn __empty_func_i32_2(p1: *const __policy_storage, p2: i32) -> i32 { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn new_6() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_i32_2),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn destroy_35(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, isize) -> isize> {
    #[inline]
    pub unsafe fn __empty_func_isize(p1: *const __policy_storage, p2: isize) -> isize { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn new_7() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_isize),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn destroy_40(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*mut string, *const __policy_storage, *const i8)> {
    #[inline]
    pub unsafe fn __empty_func_str_2(ret: *mut string, p1: *const __policy_storage, p2: *const i8) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn __call_func_available_collations_closure(
        ret: *mut string,
        __buf: *const __policy_storage,
        __args: *const i8,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AvailableCollationsClosure;
        __invoke_r_4::<string, AvailableCollationsClosure, *const i8>(ret, func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_available_numbering_systems_closure_2(
        ret: *mut string,
        __buf: *const __policy_storage,
        __args: *const i8,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AvailableNumberingSystemsClosure_2;
        __invoke_r_4::<string, AvailableNumberingSystemsClosure_2, *const i8>(ret, func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_get_keyword_values_from_locale_closure_2(
        ret: *mut string,
        __buf: *const __policy_storage,
        __args: *const i8,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GetKeywordValuesFromLocaleClosure<Collator>;
        __invoke_r_4::<string, GetKeywordValuesFromLocaleClosure<Collator>, *const i8>(ret, func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_get_keyword_values_from_locale_closure(
        ret: *mut string,
        __buf: *const __policy_storage,
        __args: *const i8,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GetKeywordValuesFromLocaleClosure<Calendar>;
        __invoke_r_4::<string, GetKeywordValuesFromLocaleClosure<Calendar>, *const i8>(ret, func, __args);
    }

    #[inline]
    pub unsafe fn new_8() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_str_2),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_available_collations_closure(this: *mut Self, __f: *mut AvailableCollationsClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AvailableCollationsClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_available_collations_closure);
        (*this).__policy = __policy::__create::<AvailableCollationsClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut AvailableCollationsClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<AvailableCollationsClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_available_numbering_systems_closure_2(
        this: *mut Self,
        __f: *mut AvailableNumberingSystemsClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AvailableNumberingSystemsClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_available_numbering_systems_closure_2);
        (*this).__policy = __policy::__create::<AvailableNumberingSystemsClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut AvailableNumberingSystemsClosure_2;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<AvailableNumberingSystemsClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_get_keyword_values_from_locale_closure_2(
        this: *mut Self,
        __f: *mut GetKeywordValuesFromLocaleClosure<Collator>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GetKeywordValuesFromLocaleClosure<Collator>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_get_keyword_values_from_locale_closure_2);
        (*this).__policy = __policy::__create::<GetKeywordValuesFromLocaleClosure<Collator>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GetKeywordValuesFromLocaleClosure<Collator>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GetKeywordValuesFromLocaleClosure<Collator>>())
                    as *mut GetKeywordValuesFromLocaleClosure<Collator>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_get_keyword_values_from_locale_closure(
        this: *mut Self,
        __f: *mut GetKeywordValuesFromLocaleClosure<Calendar>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GetKeywordValuesFromLocaleClosure<Calendar>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_get_keyword_values_from_locale_closure);
        (*this).__policy = __policy::__create::<GetKeywordValuesFromLocaleClosure<Calendar>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GetKeywordValuesFromLocaleClosure<Calendar>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GetKeywordValuesFromLocaleClosure<Calendar>>())
                    as *mut GetKeywordValuesFromLocaleClosure<Calendar>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_46(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_19 {
    #[inline]
    pub unsafe fn __empty_func_15(ret: *mut vector<string, allocator<string>>, p1: *const __policy_storage) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_23() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_15),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_35(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_19(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_62(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_15(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> usize> {
    #[inline]
    pub unsafe fn __empty_func_89(p1: *const __policy_storage) -> usize { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn new_97() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_89),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn destroy_152(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, usize) -> usize> {
    #[inline]
    pub unsafe fn __empty_func_usize(p1: *const __policy_storage, p2: usize) -> usize { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn new_98() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_usize),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn destroy_153(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Float32) -> Float32> {
    #[inline]
    pub unsafe fn __empty_func_float32(p1: *const __policy_storage, p2: *mut Float32) -> Float32 {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_103() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_float32),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn destroy_160(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Float64) -> Float64> {
    #[inline]
    pub unsafe fn __empty_func_float64(p1: *const __policy_storage, p2: *mut Float64) -> Float64 {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_104() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_float64),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn destroy_161(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_83 {
    #[inline]
    pub unsafe fn __empty_func_map_handle(p1: *const __policy_storage, p2: *mut Handle<Map>) -> MaybeHandle<Map> {
        __throw_bad_function_call_2()
    }

    pub unsafe fn __call_func_plain_update_store_element_closure(
        p0: *const __policy_storage,
        p1: *mut Handle<Map>,
    ) -> MaybeHandle<Map> {
        Self::__call_func::<Handle<Map>, UpdateStoreElementClosure, Handle<Map>, 0>(p0, *p1)
    }

    #[inline]
    pub unsafe fn new_105() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_map_handle),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_update_store_element_closure(this: *mut Self, __f: *mut UpdateStoreElementClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const UpdateStoreElementClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_update_store_element_closure);
        (*this).__policy = __policy::__create::<UpdateStoreElementClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut UpdateStoreElementClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<UpdateStoreElementClosure>()) as *mut UpdateStoreElementClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_169(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Boolean>> {
    #[inline]
    pub unsafe fn __empty_func_90(p1: *const __policy_storage) -> TNode<Boolean> { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn __call_func_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Boolean> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_5;
        __invoke_r::<
            *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_5,
            TNode<Boolean>,
            JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_5,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<Boolean> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_6;
        __invoke_r::<
            *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_6,
            TNode<Boolean>,
            JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_6,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn new_106() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_90),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure(
        this: *mut Self,
        __f: *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_5,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_5,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure);
        (*this).__policy = __policy::__create::<
            JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_5,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_5,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_5,
                >())
                    as *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_5,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_2(
        this: *mut Self,
        __f: *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_6,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_6,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_2);
        (*this).__policy = __policy::__create::<
            JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_6,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_6,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_6,
                >())
                    as *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_6,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_116(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_172(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_85 {
    #[inline]
    pub unsafe fn __empty_func_number(p1: *const __policy_storage, p2: *mut TNode<Number>) -> TNode<Boolean> {
        __throw_bad_function_call_2()
    }

    pub unsafe fn __call_func_plain_reduce_array_prototype_reduce_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Number>,
    ) -> TNode<Boolean> {
        Self::__call_func::<
            TNode<Number>,
            IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4,
            TNode<Number>,
            0,
        >(p0, *p1)
    }

    pub unsafe fn __call_func_plain_reduce_array_prototype_reduce_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<Number>,
    ) -> TNode<Boolean> {
        Self::__call_func::<
            TNode<Number>,
            IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_6,
            TNode<Number>,
            0,
        >(p0, *p1)
    }

    pub unsafe fn __call_func_plain_for_zero_until_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Number>,
    ) -> TNode<Boolean> {
        Self::__call_func::<TNode<Number>, JSCallReducerAssemblerForZeroUntilClosure, TNode<Number>, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_forever_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Number>,
    ) -> TNode<Boolean> {
        Self::__call_func::<TNode<Number>, ForeverClosure, TNode<Number>, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_for1_zero_until_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Number>,
    ) -> TNode<Boolean> {
        Self::__call_func::<TNode<Number>, JSCallReducerAssemblerFor1ZeroUntilClosure, TNode<Number>, 0>(p0, *p1)
    }

    #[inline]
    pub unsafe fn new_107() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_number),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_array_prototype_reduce_closure(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4>(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_reduce_array_prototype_reduce_closure);
        (*this).__policy =
            __policy::__create::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4>())
                    as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_array_prototype_reduce_closure_2(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_6,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_6>(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_reduce_array_prototype_reduce_closure_2);
        (*this).__policy =
            __policy::__create::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_6>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_6,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_6>())
                    as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_6,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_for_zero_until_closure(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerForZeroUntilClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerForZeroUntilClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_for_zero_until_closure);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerForZeroUntilClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerForZeroUntilClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerForZeroUntilClosure>())
                    as *mut JSCallReducerAssemblerForZeroUntilClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_forever_closure(this: *mut Self, __f: *mut ForeverClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ForeverClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_forever_closure);
        (*this).__policy = __policy::__create::<ForeverClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ForeverClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<ForeverClosure>()) as *mut ForeverClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_for1_zero_until_closure(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerFor1ZeroUntilClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerFor1ZeroUntilClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_for1_zero_until_closure);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerFor1ZeroUntilClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerFor1ZeroUntilClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerFor1ZeroUntilClosure>())
                    as *mut JSCallReducerAssemblerFor1ZeroUntilClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_117(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_173(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Object>> {
    #[inline]
    pub unsafe fn __empty_func_92(p1: *const __policy_storage) -> TNode<Object> { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn __call_func_js_call_runtime1_closure(__buf: *const __policy_storage) -> TNode<Object> {
        let func = *(*__buf).__large() as *mut JSCallRuntime1Closure;
        __invoke_r::<*mut JSCallRuntime1Closure, TNode<Object>, JSCallRuntime1Closure, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_js_call_runtime2_closure(__buf: *const __policy_storage) -> TNode<Object> {
        let func = *(*__buf).__large() as *mut JSCallRuntime2Closure;
        __invoke_r::<*mut JSCallRuntime2Closure, TNode<Object>, JSCallRuntime2Closure, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_array_prototype_at_closure(__buf: *const __policy_storage) -> TNode<Object> {
        let func = *(*__buf).__large() as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_2;
        __invoke_r::<
            *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_2,
            TNode<Object>,
            IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_array_prototype_sort_closure(__buf: *const __policy_storage) -> TNode<Object> {
        let func = *(*__buf).__large() as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure;
        __invoke_r::<
            *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure,
            TNode<Object>,
            IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_js_call_with_array_like_or_spread_of_empty_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = *(*__buf).__large() as *mut JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure;
        __invoke_r::<
            *mut JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure,
            TNode<Object>,
            JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_js_call_with_array_like_or_spread_of_empty_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure_2;
        __invoke_r::<
            *mut JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure_2,
            TNode<Object>,
            JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_call_promise_executor_closure(__buf: *const __policy_storage) -> TNode<Object> {
        let func = *(*__buf).__large() as *mut CallPromiseExecutorClosure;
        __invoke_r::<*mut CallPromiseExecutorClosure, TNode<Object>, CallPromiseExecutorClosure, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_call_promise_reject_closure(__buf: *const __policy_storage) -> TNode<Object> {
        let func = *(*__buf).__large() as *mut CallPromiseRejectClosure;
        __invoke_r::<*mut CallPromiseRejectClosure, TNode<Object>, CallPromiseRejectClosure, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_js_call2_closure(__buf: *const __policy_storage) -> TNode<Object> {
        let func = *(*__buf).__large() as *mut JSCall2Closure;
        __invoke_r::<*mut JSCall2Closure, TNode<Object>, JSCall2Closure, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_js_call3_closure(__buf: *const __policy_storage) -> TNode<Object> {
        let func = *(*__buf).__large() as *mut JSCall3Closure;
        __invoke_r::<*mut JSCall3Closure, TNode<Object>, JSCall3Closure, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_js_call4_closure(__buf: *const __policy_storage) -> TNode<Object> {
        let func = *(*__buf).__large() as *mut JSCall4Closure;
        __invoke_r::<*mut JSCall4Closure, TNode<Object>, JSCall4Closure, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_copy_node_closure(__buf: *const __policy_storage) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CopyNodeClosure;
        __invoke_r::<*mut CopyNodeClosure, TNode<Object>, CopyNodeClosure, (), ()>(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_js_load_context_closure(__buf: *const __policy_storage) -> TNode<Object> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut JSTypedLoweringReduceJSLoadContextClosure_2;
        __invoke_r::<
            *mut JSTypedLoweringReduceJSLoadContextClosure_2,
            TNode<Object>,
            JSTypedLoweringReduceJSLoadContextClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_js_load_context_closure_2(__buf: *const __policy_storage) -> TNode<Object> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut JSTypedLoweringReduceJSLoadContextClosure_3;
        __invoke_r::<
            *mut JSTypedLoweringReduceJSLoadContextClosure_3,
            TNode<Object>,
            JSTypedLoweringReduceJSLoadContextClosure_3,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_js_load_context_closure_3(__buf: *const __policy_storage) -> TNode<Object> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut JSTypedLoweringReduceJSLoadContextClosure_4;
        __invoke_r::<
            *mut JSTypedLoweringReduceJSLoadContextClosure_4,
            TNode<Object>,
            JSTypedLoweringReduceJSLoadContextClosure_4,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_js_load_context_closure_4(__buf: *const __policy_storage) -> TNode<Object> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut JSTypedLoweringReduceJSLoadContextClosure_5;
        __invoke_r::<
            *mut JSTypedLoweringReduceJSLoadContextClosure_5,
            TNode<Object>,
            JSTypedLoweringReduceJSLoadContextClosure_5,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_js_load_context_closure_5(__buf: *const __policy_storage) -> TNode<Object> {
        let func = *(*__buf).__large() as *mut JSTypedLoweringReduceJSLoadContextClosure;
        __invoke_r::<
            *mut JSTypedLoweringReduceJSLoadContextClosure,
            TNode<Object>,
            JSTypedLoweringReduceJSLoadContextClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_js_load_context_closure_6(__buf: *const __policy_storage) -> TNode<Object> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut JSTypedLoweringReduceJSLoadContextClosure_7;
        __invoke_r_ref_t_node::<JSTypedLoweringReduceJSLoadContextClosure_7, Object, Number>(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_js_load_context_closure_7(__buf: *const __policy_storage) -> TNode<Object> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut JSTypedLoweringReduceJSLoadContextClosure_8;
        __invoke_r_ref_t_node::<JSTypedLoweringReduceJSLoadContextClosure_8, Object, Number>(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_js_load_context_closure_8(__buf: *const __policy_storage) -> TNode<Object> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut JSTypedLoweringReduceJSLoadContextClosure_6;
        __invoke_r::<
            *mut JSTypedLoweringReduceJSLoadContextClosure_6,
            TNode<Object>,
            JSTypedLoweringReduceJSLoadContextClosure_6,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn new_109() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_92),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_js_call_runtime1_closure(this: *mut Self, __f: *mut JSCallRuntime1Closure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallRuntime1Closure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_js_call_runtime1_closure);
        (*this).__policy = __policy::__create::<JSCallRuntime1Closure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut JSCallRuntime1Closure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<JSCallRuntime1Closure>()) as *mut JSCallRuntime1Closure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_js_call_runtime2_closure(this: *mut Self, __f: *mut JSCallRuntime2Closure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallRuntime2Closure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_js_call_runtime2_closure);
        (*this).__policy = __policy::__create::<JSCallRuntime2Closure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut JSCallRuntime2Closure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<JSCallRuntime2Closure>()) as *mut JSCallRuntime2Closure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_array_prototype_at_closure(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_array_prototype_at_closure);
        (*this).__policy = __policy::__create::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_2>())
                    as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_array_prototype_sort_closure(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_array_prototype_sort_closure);
        (*this).__policy = __policy::__create::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure>())
                    as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_js_call_with_array_like_or_spread_of_empty_closure(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_js_call_with_array_like_or_spread_of_empty_closure);
        (*this).__policy =
            __policy::__create::<JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure>())
                    as *mut JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_js_call_with_array_like_or_spread_of_empty_closure_2(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure_2>(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_js_call_with_array_like_or_spread_of_empty_closure_2);
        (*this).__policy =
            __policy::__create::<JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure_2>())
                    as *mut JSCallReducerAssemblerReduceJSCallWithArrayLikeOrSpreadOfEmptyClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_call_promise_executor_closure(this: *mut Self, __f: *mut CallPromiseExecutorClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CallPromiseExecutorClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_call_promise_executor_closure);
        (*this).__policy = __policy::__create::<CallPromiseExecutorClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CallPromiseExecutorClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CallPromiseExecutorClosure>()) as *mut CallPromiseExecutorClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_call_promise_reject_closure(this: *mut Self, __f: *mut CallPromiseRejectClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CallPromiseRejectClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_call_promise_reject_closure);
        (*this).__policy = __policy::__create::<CallPromiseRejectClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CallPromiseRejectClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CallPromiseRejectClosure>()) as *mut CallPromiseRejectClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_js_call2_closure(this: *mut Self, __f: *mut JSCall2Closure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCall2Closure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_js_call2_closure);
        (*this).__policy = __policy::__create::<JSCall2Closure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut JSCall2Closure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<JSCall2Closure>()) as *mut JSCall2Closure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_js_call3_closure(this: *mut Self, __f: *mut JSCall3Closure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCall3Closure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_js_call3_closure);
        (*this).__policy = __policy::__create::<JSCall3Closure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut JSCall3Closure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<JSCall3Closure>()) as *mut JSCall3Closure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_js_call4_closure(this: *mut Self, __f: *mut JSCall4Closure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCall4Closure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_js_call4_closure);
        (*this).__policy = __policy::__create::<JSCall4Closure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut JSCall4Closure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<JSCall4Closure>()) as *mut JSCall4Closure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_copy_node_closure(this: *mut Self, __f: *mut CopyNodeClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CopyNodeClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_copy_node_closure);
        (*this).__policy = __policy::__create::<CopyNodeClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CopyNodeClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<CopyNodeClosure>()) as *mut CopyNodeClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_js_load_context_closure(
        this: *mut Self,
        __f: *mut JSTypedLoweringReduceJSLoadContextClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSTypedLoweringReduceJSLoadContextClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_js_load_context_closure);
        (*this).__policy = __policy::__create::<JSTypedLoweringReduceJSLoadContextClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut JSTypedLoweringReduceJSLoadContextClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSTypedLoweringReduceJSLoadContextClosure_2>())
                    as *mut JSTypedLoweringReduceJSLoadContextClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_js_load_context_closure_2(
        this: *mut Self,
        __f: *mut JSTypedLoweringReduceJSLoadContextClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSTypedLoweringReduceJSLoadContextClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_js_load_context_closure_2);
        (*this).__policy = __policy::__create::<JSTypedLoweringReduceJSLoadContextClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut JSTypedLoweringReduceJSLoadContextClosure_3, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSTypedLoweringReduceJSLoadContextClosure_3>())
                    as *mut JSTypedLoweringReduceJSLoadContextClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_js_load_context_closure_3(
        this: *mut Self,
        __f: *mut JSTypedLoweringReduceJSLoadContextClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSTypedLoweringReduceJSLoadContextClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_js_load_context_closure_3);
        (*this).__policy = __policy::__create::<JSTypedLoweringReduceJSLoadContextClosure_4>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut JSTypedLoweringReduceJSLoadContextClosure_4, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSTypedLoweringReduceJSLoadContextClosure_4>())
                    as *mut JSTypedLoweringReduceJSLoadContextClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_js_load_context_closure_4(
        this: *mut Self,
        __f: *mut JSTypedLoweringReduceJSLoadContextClosure_5,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSTypedLoweringReduceJSLoadContextClosure_5>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_js_load_context_closure_4);
        (*this).__policy = __policy::__create::<JSTypedLoweringReduceJSLoadContextClosure_5>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut JSTypedLoweringReduceJSLoadContextClosure_5, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSTypedLoweringReduceJSLoadContextClosure_5>())
                    as *mut JSTypedLoweringReduceJSLoadContextClosure_5,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_js_load_context_closure_5(
        this: *mut Self,
        __f: *mut JSTypedLoweringReduceJSLoadContextClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSTypedLoweringReduceJSLoadContextClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_js_load_context_closure_5);
        (*this).__policy = __policy::__create::<JSTypedLoweringReduceJSLoadContextClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut JSTypedLoweringReduceJSLoadContextClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSTypedLoweringReduceJSLoadContextClosure>())
                    as *mut JSTypedLoweringReduceJSLoadContextClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_js_load_context_closure_6(
        this: *mut Self,
        __f: *mut JSTypedLoweringReduceJSLoadContextClosure_7,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSTypedLoweringReduceJSLoadContextClosure_7>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_js_load_context_closure_6);
        (*this).__policy = __policy::__create::<JSTypedLoweringReduceJSLoadContextClosure_7>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut JSTypedLoweringReduceJSLoadContextClosure_7, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSTypedLoweringReduceJSLoadContextClosure_7>())
                    as *mut JSTypedLoweringReduceJSLoadContextClosure_7,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_js_load_context_closure_7(
        this: *mut Self,
        __f: *mut JSTypedLoweringReduceJSLoadContextClosure_8,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSTypedLoweringReduceJSLoadContextClosure_8>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_js_load_context_closure_7);
        (*this).__policy = __policy::__create::<JSTypedLoweringReduceJSLoadContextClosure_8>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut JSTypedLoweringReduceJSLoadContextClosure_8, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSTypedLoweringReduceJSLoadContextClosure_8>())
                    as *mut JSTypedLoweringReduceJSLoadContextClosure_8,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_js_load_context_closure_8(
        this: *mut Self,
        __f: *mut JSTypedLoweringReduceJSLoadContextClosure_6,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSTypedLoweringReduceJSLoadContextClosure_6>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_js_load_context_closure_8);
        (*this).__policy = __policy::__create::<JSTypedLoweringReduceJSLoadContextClosure_6>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut JSTypedLoweringReduceJSLoadContextClosure_6, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSTypedLoweringReduceJSLoadContextClosure_6>())
                    as *mut JSTypedLoweringReduceJSLoadContextClosure_6,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_121(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_187(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<String>> {
    #[inline]
    pub unsafe fn __empty_func_93(p1: *const __policy_storage) -> TNode<String> { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn __call_func_reduce_string_prototype_char_at_closure(__buf: *const __policy_storage) -> TNode<String> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_3;
        __invoke_r::<
            *mut JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_3,
            TNode<String>,
            JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_3,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_string_prototype_char_at_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<String> {
        let func = *(*__buf).__large() as *mut JSCallReducerAssemblerReduceStringPrototypeCharAtClosure;
        __invoke_r::<
            *mut JSCallReducerAssemblerReduceStringPrototypeCharAtClosure,
            TNode<String>,
            JSCallReducerAssemblerReduceStringPrototypeCharAtClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_string_prototype_char_at_closure_3(
        __buf: *const __policy_storage,
    ) -> TNode<String> {
        let func = *(*__buf).__large() as *mut JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_2;
        __invoke_r::<
            *mut JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_2,
            TNode<String>,
            JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_string_prototype_char_at_closure_4(
        __buf: *const __policy_storage,
    ) -> TNode<String> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_4;
        __invoke_r::<
            *mut JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_4,
            TNode<String>,
            JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_4,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_string_prototype_slice_closure(__buf: *const __policy_storage) -> TNode<String> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_7;
        __invoke_r::<
            *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_7,
            TNode<String>,
            JSCallReducerAssemblerReduceStringPrototypeSliceClosure_7,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_string_prototype_slice_closure_2(__buf: *const __policy_storage) -> TNode<String> {
        let func = *(*__buf).__large() as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure;
        __invoke_r::<
            *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure,
            TNode<String>,
            JSCallReducerAssemblerReduceStringPrototypeSliceClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_string_prototype_slice_closure_3(__buf: *const __policy_storage) -> TNode<String> {
        let func = *(*__buf).__large() as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_6;
        __invoke_r::<
            *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_6,
            TNode<String>,
            JSCallReducerAssemblerReduceStringPrototypeSliceClosure_6,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_string_prototype_slice_closure_4(__buf: *const __policy_storage) -> TNode<String> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_9;
        __invoke_r::<
            *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_9,
            TNode<String>,
            JSCallReducerAssemblerReduceStringPrototypeSliceClosure_9,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn new_110() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_93),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_prototype_char_at_closure(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_string_prototype_char_at_closure);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_3>())
                    as *mut JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_prototype_char_at_closure_2(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerReduceStringPrototypeCharAtClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerReduceStringPrototypeCharAtClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_string_prototype_char_at_closure_2);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerReduceStringPrototypeCharAtClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerReduceStringPrototypeCharAtClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerReduceStringPrototypeCharAtClosure>())
                    as *mut JSCallReducerAssemblerReduceStringPrototypeCharAtClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_prototype_char_at_closure_3(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_string_prototype_char_at_closure_3);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_2>())
                    as *mut JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_prototype_char_at_closure_4(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_string_prototype_char_at_closure_4);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_4>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_4,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_4>())
                    as *mut JSCallReducerAssemblerReduceStringPrototypeCharAtClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_prototype_slice_closure(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_7,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerReduceStringPrototypeSliceClosure_7>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_string_prototype_slice_closure);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_7>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_7,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_7>())
                    as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_7,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_prototype_slice_closure_2(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerReduceStringPrototypeSliceClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_string_prototype_slice_closure_2);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure>())
                    as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_prototype_slice_closure_3(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_6,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerReduceStringPrototypeSliceClosure_6>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_string_prototype_slice_closure_3);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_6>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_6,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_6>())
                    as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_6,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_prototype_slice_closure_4(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_9,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerReduceStringPrototypeSliceClosure_9>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_string_prototype_slice_closure_4);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_9>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_9,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_9>())
                    as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_9,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_123(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_194(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<UintPtrT>> {
    #[inline]
    pub unsafe fn __empty_func_95(p1: *const __policy_storage) -> TNode<UintPtrT> { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn __call_func_build_length_closure(__buf: *const __policy_storage) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilderBuildLengthClosure;
        __invoke_r::<
            *mut ArrayBufferViewAccessBuilderBuildLengthClosure,
            TNode<UintPtrT>,
            ArrayBufferViewAccessBuilderBuildLengthClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_build_length_closure_2(__buf: *const __policy_storage) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_2;
        __invoke_r::<
            *mut ArrayBufferViewAccessBuilderBuildLengthClosure_2,
            TNode<UintPtrT>,
            ArrayBufferViewAccessBuilderBuildLengthClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_build_length_closure_3(__buf: *const __policy_storage) -> TNode<UintPtrT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_9;
        __invoke_r::<
            *mut ArrayBufferViewAccessBuilderBuildLengthClosure_9,
            TNode<UintPtrT>,
            ArrayBufferViewAccessBuilderBuildLengthClosure_9,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_build_length_closure_4(__buf: *const __policy_storage) -> TNode<UintPtrT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_10;
        __invoke_r::<
            *mut ArrayBufferViewAccessBuilderBuildLengthClosure_10,
            TNode<UintPtrT>,
            ArrayBufferViewAccessBuilderBuildLengthClosure_10,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_build_length_closure_5(__buf: *const __policy_storage) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_3;
        __invoke_r::<
            *mut ArrayBufferViewAccessBuilderBuildLengthClosure_3,
            TNode<UintPtrT>,
            ArrayBufferViewAccessBuilderBuildLengthClosure_3,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_build_length_closure_6(__buf: *const __policy_storage) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_5;
        __invoke_r::<
            *mut ArrayBufferViewAccessBuilderBuildLengthClosure_5,
            TNode<UintPtrT>,
            ArrayBufferViewAccessBuilderBuildLengthClosure_5,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_build_length_closure_7(__buf: *const __policy_storage) -> TNode<UintPtrT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_11;
        __invoke_r::<
            *mut ArrayBufferViewAccessBuilderBuildLengthClosure_11,
            TNode<UintPtrT>,
            ArrayBufferViewAccessBuilderBuildLengthClosure_11,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_build_length_closure_8(__buf: *const __policy_storage) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_4;
        __invoke_r::<
            *mut ArrayBufferViewAccessBuilderBuildLengthClosure_4,
            TNode<UintPtrT>,
            ArrayBufferViewAccessBuilderBuildLengthClosure_4,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_build_length_closure_9(__buf: *const __policy_storage) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_6;
        __invoke_r::<
            *mut ArrayBufferViewAccessBuilderBuildLengthClosure_6,
            TNode<UintPtrT>,
            ArrayBufferViewAccessBuilderBuildLengthClosure_6,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_build_length_closure_10(__buf: *const __policy_storage) -> TNode<UintPtrT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_12;
        __invoke_r::<
            *mut ArrayBufferViewAccessBuilderBuildLengthClosure_12,
            TNode<UintPtrT>,
            ArrayBufferViewAccessBuilderBuildLengthClosure_12,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_build_length_closure_11(__buf: *const __policy_storage) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_7;
        __invoke_r::<
            *mut ArrayBufferViewAccessBuilderBuildLengthClosure_7,
            TNode<UintPtrT>,
            ArrayBufferViewAccessBuilderBuildLengthClosure_7,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_build_length_closure_12(__buf: *const __policy_storage) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_8;
        __invoke_r::<
            *mut ArrayBufferViewAccessBuilderBuildLengthClosure_8,
            TNode<UintPtrT>,
            ArrayBufferViewAccessBuilderBuildLengthClosure_8,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_build_byte_length_closure(__buf: *const __policy_storage) -> TNode<UintPtrT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_8;
        __invoke_r::<
            *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_8,
            TNode<UintPtrT>,
            ArrayBufferViewAccessBuilderBuildByteLengthClosure_8,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_build_byte_length_closure_2(__buf: *const __policy_storage) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure;
        __invoke_r::<
            *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure,
            TNode<UintPtrT>,
            ArrayBufferViewAccessBuilderBuildByteLengthClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_build_byte_length_closure_3(__buf: *const __policy_storage) -> TNode<UintPtrT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_9;
        __invoke_r::<
            *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_9,
            TNode<UintPtrT>,
            ArrayBufferViewAccessBuilderBuildByteLengthClosure_9,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_build_byte_length_closure_4(__buf: *const __policy_storage) -> TNode<UintPtrT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_10;
        __invoke_r::<
            *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_10,
            TNode<UintPtrT>,
            ArrayBufferViewAccessBuilderBuildByteLengthClosure_10,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_build_byte_length_closure_5(__buf: *const __policy_storage) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_2;
        __invoke_r::<
            *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_2,
            TNode<UintPtrT>,
            ArrayBufferViewAccessBuilderBuildByteLengthClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_build_byte_length_closure_6(__buf: *const __policy_storage) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_4;
        __invoke_r::<
            *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_4,
            TNode<UintPtrT>,
            ArrayBufferViewAccessBuilderBuildByteLengthClosure_4,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_build_byte_length_closure_7(__buf: *const __policy_storage) -> TNode<UintPtrT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_11;
        __invoke_r::<
            *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_11,
            TNode<UintPtrT>,
            ArrayBufferViewAccessBuilderBuildByteLengthClosure_11,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_build_byte_length_closure_8(__buf: *const __policy_storage) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_3;
        __invoke_r::<
            *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_3,
            TNode<UintPtrT>,
            ArrayBufferViewAccessBuilderBuildByteLengthClosure_3,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_build_byte_length_closure_9(__buf: *const __policy_storage) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_5;
        __invoke_r::<
            *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_5,
            TNode<UintPtrT>,
            ArrayBufferViewAccessBuilderBuildByteLengthClosure_5,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_build_byte_length_closure_10(__buf: *const __policy_storage) -> TNode<UintPtrT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_12;
        __invoke_r::<
            *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_12,
            TNode<UintPtrT>,
            ArrayBufferViewAccessBuilderBuildByteLengthClosure_12,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_build_byte_length_closure_11(__buf: *const __policy_storage) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_6;
        __invoke_r::<
            *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_6,
            TNode<UintPtrT>,
            ArrayBufferViewAccessBuilderBuildByteLengthClosure_6,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_build_byte_length_closure_12(__buf: *const __policy_storage) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_7;
        __invoke_r::<
            *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_7,
            TNode<UintPtrT>,
            ArrayBufferViewAccessBuilderBuildByteLengthClosure_7,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn new_112() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_95),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_length_closure(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilderBuildLengthClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ArrayBufferViewAccessBuilderBuildLengthClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_length_closure);
        (*this).__policy = __policy::__create::<ArrayBufferViewAccessBuilderBuildLengthClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ArrayBufferViewAccessBuilderBuildLengthClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilderBuildLengthClosure>())
                    as *mut ArrayBufferViewAccessBuilderBuildLengthClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_length_closure_2(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilderBuildLengthClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ArrayBufferViewAccessBuilderBuildLengthClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_length_closure_2);
        (*this).__policy = __policy::__create::<ArrayBufferViewAccessBuilderBuildLengthClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilderBuildLengthClosure_2>())
                    as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_length_closure_3(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilderBuildLengthClosure_9,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ArrayBufferViewAccessBuilderBuildLengthClosure_9>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_length_closure_3);
        (*this).__policy = __policy::__create::<ArrayBufferViewAccessBuilderBuildLengthClosure_9>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_9, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilderBuildLengthClosure_9>())
                    as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_9,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_length_closure_4(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilderBuildLengthClosure_10,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ArrayBufferViewAccessBuilderBuildLengthClosure_10>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_length_closure_4);
        (*this).__policy = __policy::__create::<ArrayBufferViewAccessBuilderBuildLengthClosure_10>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_10, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilderBuildLengthClosure_10>())
                    as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_10,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_length_closure_5(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilderBuildLengthClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ArrayBufferViewAccessBuilderBuildLengthClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_length_closure_5);
        (*this).__policy = __policy::__create::<ArrayBufferViewAccessBuilderBuildLengthClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_3, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilderBuildLengthClosure_3>())
                    as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_length_closure_6(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilderBuildLengthClosure_5,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ArrayBufferViewAccessBuilderBuildLengthClosure_5>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_length_closure_6);
        (*this).__policy = __policy::__create::<ArrayBufferViewAccessBuilderBuildLengthClosure_5>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_5, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilderBuildLengthClosure_5>())
                    as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_5,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_length_closure_7(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilderBuildLengthClosure_11,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ArrayBufferViewAccessBuilderBuildLengthClosure_11>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_length_closure_7);
        (*this).__policy = __policy::__create::<ArrayBufferViewAccessBuilderBuildLengthClosure_11>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_11, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilderBuildLengthClosure_11>())
                    as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_11,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_length_closure_8(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilderBuildLengthClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ArrayBufferViewAccessBuilderBuildLengthClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_length_closure_8);
        (*this).__policy = __policy::__create::<ArrayBufferViewAccessBuilderBuildLengthClosure_4>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_4, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilderBuildLengthClosure_4>())
                    as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_length_closure_9(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilderBuildLengthClosure_6,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ArrayBufferViewAccessBuilderBuildLengthClosure_6>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_length_closure_9);
        (*this).__policy = __policy::__create::<ArrayBufferViewAccessBuilderBuildLengthClosure_6>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_6, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilderBuildLengthClosure_6>())
                    as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_6,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_length_closure_10(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilderBuildLengthClosure_12,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ArrayBufferViewAccessBuilderBuildLengthClosure_12>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_length_closure_10);
        (*this).__policy = __policy::__create::<ArrayBufferViewAccessBuilderBuildLengthClosure_12>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_12, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilderBuildLengthClosure_12>())
                    as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_12,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_length_closure_11(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilderBuildLengthClosure_7,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ArrayBufferViewAccessBuilderBuildLengthClosure_7>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_length_closure_11);
        (*this).__policy = __policy::__create::<ArrayBufferViewAccessBuilderBuildLengthClosure_7>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_7, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilderBuildLengthClosure_7>())
                    as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_7,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_length_closure_12(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilderBuildLengthClosure_8,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ArrayBufferViewAccessBuilderBuildLengthClosure_8>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_length_closure_12);
        (*this).__policy = __policy::__create::<ArrayBufferViewAccessBuilderBuildLengthClosure_8>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_8, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilderBuildLengthClosure_8>())
                    as *mut ArrayBufferViewAccessBuilderBuildLengthClosure_8,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_byte_length_closure(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_8,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ArrayBufferViewAccessBuilderBuildByteLengthClosure_8>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_byte_length_closure);
        (*this).__policy = __policy::__create::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_8>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_8,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_8>())
                    as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_8,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_byte_length_closure_2(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ArrayBufferViewAccessBuilderBuildByteLengthClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_byte_length_closure_2);
        (*this).__policy = __policy::__create::<ArrayBufferViewAccessBuilderBuildByteLengthClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilderBuildByteLengthClosure>())
                    as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_byte_length_closure_3(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_9,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ArrayBufferViewAccessBuilderBuildByteLengthClosure_9>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_byte_length_closure_3);
        (*this).__policy = __policy::__create::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_9>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_9,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_9>())
                    as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_9,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_byte_length_closure_4(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_10,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ArrayBufferViewAccessBuilderBuildByteLengthClosure_10>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_byte_length_closure_4);
        (*this).__policy = __policy::__create::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_10>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_10,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_10>())
                    as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_10,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_byte_length_closure_5(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ArrayBufferViewAccessBuilderBuildByteLengthClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_byte_length_closure_5);
        (*this).__policy = __policy::__create::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_2>())
                    as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_byte_length_closure_6(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ArrayBufferViewAccessBuilderBuildByteLengthClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_byte_length_closure_6);
        (*this).__policy = __policy::__create::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_4>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_4,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_4>())
                    as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_byte_length_closure_7(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_11,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ArrayBufferViewAccessBuilderBuildByteLengthClosure_11>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_byte_length_closure_7);
        (*this).__policy = __policy::__create::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_11>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_11,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_11>())
                    as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_11,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_byte_length_closure_8(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ArrayBufferViewAccessBuilderBuildByteLengthClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_byte_length_closure_8);
        (*this).__policy = __policy::__create::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_3>())
                    as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_byte_length_closure_9(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_5,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ArrayBufferViewAccessBuilderBuildByteLengthClosure_5>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_byte_length_closure_9);
        (*this).__policy = __policy::__create::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_5>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_5,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_5>())
                    as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_5,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_byte_length_closure_10(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_12,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ArrayBufferViewAccessBuilderBuildByteLengthClosure_12>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_byte_length_closure_10);
        (*this).__policy = __policy::__create::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_12>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_12,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_12>())
                    as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_12,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_byte_length_closure_11(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_6,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ArrayBufferViewAccessBuilderBuildByteLengthClosure_6>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_byte_length_closure_11);
        (*this).__policy = __policy::__create::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_6>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_6,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_6>())
                    as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_6,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_byte_length_closure_12(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_7,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ArrayBufferViewAccessBuilderBuildByteLengthClosure_7>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_byte_length_closure_12);
        (*this).__policy = __policy::__create::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_7>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_7,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilderBuildByteLengthClosure_7>())
                    as *mut ArrayBufferViewAccessBuilderBuildByteLengthClosure_7,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_125(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_198(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Number>> {
    #[inline]
    pub unsafe fn __empty_func_96(p1: *const __policy_storage) -> TNode<Number> { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn __call_func_reduce_string_prototype_substring_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Number> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerAssemblerReduceStringPrototypeSubstringClosure;
        __invoke_r::<
            *mut JSCallReducerAssemblerReduceStringPrototypeSubstringClosure,
            TNode<Number>,
            JSCallReducerAssemblerReduceStringPrototypeSubstringClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_string_prototype_substring_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<Number> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerAssemblerReduceStringPrototypeSubstringClosure_2;
        __invoke_r_ref_t_node::<JSCallReducerAssemblerReduceStringPrototypeSubstringClosure_2, Number, Smi>(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_string_prototype_ends_with_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Number> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_3;
        __invoke_r::<
            *mut JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_3,
            TNode<Number>,
            JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_3,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_string_prototype_ends_with_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<Number> {
        let func = *(*__buf).__large() as *mut JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure;
        __invoke_r::<
            *mut JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure,
            TNode<Number>,
            JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_string_prototype_ends_with_closure_3(
        __buf: *const __policy_storage,
    ) -> TNode<Number> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_4;
        __invoke_r::<
            *mut JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_4,
            TNode<Number>,
            JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_4,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_string_prototype_ends_with_closure_4(
        __buf: *const __policy_storage,
    ) -> TNode<Number> {
        let func = *(*__buf).__large() as *mut JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_2;
        __invoke_r::<
            *mut JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_2,
            TNode<Number>,
            JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_string_prototype_char_code_at_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Number> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_3;
        __invoke_r::<
            *mut JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_3,
            TNode<Number>,
            JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_3,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_string_prototype_char_code_at_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<Number> {
        let func = *(*__buf).__large() as *mut JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure;
        __invoke_r::<
            *mut JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure,
            TNode<Number>,
            JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_string_prototype_char_code_at_closure_3(
        __buf: *const __policy_storage,
    ) -> TNode<Number> {
        let func = *(*__buf).__large() as *mut JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_2;
        __invoke_r::<
            *mut JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_2,
            TNode<Number>,
            JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_string_prototype_char_code_at_closure_4(
        __buf: *const __policy_storage,
    ) -> TNode<Number> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_4;
        __invoke_r::<
            *mut JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_4,
            TNode<Number>,
            JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_4,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_string_prototype_slice_closure_5(__buf: *const __policy_storage) -> TNode<Number> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_8;
        __invoke_r::<
            *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_8,
            TNode<Number>,
            JSCallReducerAssemblerReduceStringPrototypeSliceClosure_8,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_string_prototype_slice_closure_6(__buf: *const __policy_storage) -> TNode<Number> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_10;
        __invoke_r_ref_t_node::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_10, Number, Smi>(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_string_prototype_slice_closure_7(__buf: *const __policy_storage) -> TNode<Number> {
        let func = *(*__buf).__large() as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_2;
        __invoke_r::<
            *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_2,
            TNode<Number>,
            JSCallReducerAssemblerReduceStringPrototypeSliceClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_string_prototype_slice_closure_8(__buf: *const __policy_storage) -> TNode<Number> {
        let func = *(*__buf).__large() as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_3;
        __invoke_r::<
            *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_3,
            TNode<Number>,
            JSCallReducerAssemblerReduceStringPrototypeSliceClosure_3,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_string_prototype_slice_closure_9(__buf: *const __policy_storage) -> TNode<Number> {
        let func = *(*__buf).__large() as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_4;
        __invoke_r::<
            *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_4,
            TNode<Number>,
            JSCallReducerAssemblerReduceStringPrototypeSliceClosure_4,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_string_prototype_slice_closure_10(
        __buf: *const __policy_storage,
    ) -> TNode<Number> {
        let func = *(*__buf).__large() as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_5;
        __invoke_r::<
            *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_5,
            TNode<Number>,
            JSCallReducerAssemblerReduceStringPrototypeSliceClosure_5,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_array_prototype_at_closure_2(__buf: *const __policy_storage) -> TNode<Number> {
        let func = *(*__buf).__large() as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure;
        __invoke_r::<
            *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure,
            TNode<Number>,
            IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_array_prototype_at_closure_3(__buf: *const __policy_storage) -> TNode<Number> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_3;
        __invoke_r::<
            *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_3,
            TNode<Number>,
            IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_3,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_array_prototype_index_of_includes_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Number> {
        let func =
            *(*__buf).__large() as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure;
        __invoke_r::<
            *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure,
            TNode<Number>,
            IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_array_prototype_index_of_includes_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<Number> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure_2;
        __invoke_r_ref_t_node::<
            IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure_2,
            Number,
            Smi,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_array_buffer_view_byte_length_accessor_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Number> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure;
        __invoke_r::<
            *mut JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure,
            TNode<Number>,
            JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_array_buffer_view_byte_length_accessor_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<Number> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure_2;
        __invoke_r::<
            *mut JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure_2,
            TNode<Number>,
            JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_typed_array_prototype_length_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Number> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerReduceTypedArrayPrototypeLengthClosure;
        __invoke_r::<
            *mut JSCallReducerReduceTypedArrayPrototypeLengthClosure,
            TNode<Number>,
            JSCallReducerReduceTypedArrayPrototypeLengthClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_typed_array_prototype_length_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<Number> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerReduceTypedArrayPrototypeLengthClosure_2;
        __invoke_r::<
            *mut JSCallReducerReduceTypedArrayPrototypeLengthClosure_2,
            TNode<Number>,
            JSCallReducerReduceTypedArrayPrototypeLengthClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn new_113() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_96),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_prototype_substring_closure(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerReduceStringPrototypeSubstringClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerReduceStringPrototypeSubstringClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_string_prototype_substring_closure);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerReduceStringPrototypeSubstringClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerReduceStringPrototypeSubstringClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerReduceStringPrototypeSubstringClosure>())
                    as *mut JSCallReducerAssemblerReduceStringPrototypeSubstringClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_prototype_substring_closure_2(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerReduceStringPrototypeSubstringClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerReduceStringPrototypeSubstringClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_string_prototype_substring_closure_2);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerReduceStringPrototypeSubstringClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerReduceStringPrototypeSubstringClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerReduceStringPrototypeSubstringClosure_2>())
                    as *mut JSCallReducerAssemblerReduceStringPrototypeSubstringClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_prototype_ends_with_closure(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_string_prototype_ends_with_closure);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_3>())
                    as *mut JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_prototype_ends_with_closure_2(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_string_prototype_ends_with_closure_2);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure>())
                    as *mut JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_prototype_ends_with_closure_3(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_string_prototype_ends_with_closure_3);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_4>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_4,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_4>())
                    as *mut JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_prototype_ends_with_closure_4(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_string_prototype_ends_with_closure_4);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_2>())
                    as *mut JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_prototype_char_code_at_closure(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_string_prototype_char_code_at_closure);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_3>())
                    as *mut JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_prototype_char_code_at_closure_2(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_string_prototype_char_code_at_closure_2);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure>())
                    as *mut JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_prototype_char_code_at_closure_3(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_string_prototype_char_code_at_closure_3);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_2>())
                    as *mut JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_prototype_char_code_at_closure_4(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_string_prototype_char_code_at_closure_4);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_4>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_4,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_4>())
                    as *mut JSCallReducerAssemblerReduceStringPrototypeCharCodeAtClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_prototype_slice_closure_5(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_8,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerReduceStringPrototypeSliceClosure_8>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_string_prototype_slice_closure_5);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_8>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_8,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_8>())
                    as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_8,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_prototype_slice_closure_6(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_10,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerReduceStringPrototypeSliceClosure_10>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_string_prototype_slice_closure_6);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_10>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_10,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_10>())
                    as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_10,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_prototype_slice_closure_7(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerReduceStringPrototypeSliceClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_string_prototype_slice_closure_7);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_2>())
                    as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_prototype_slice_closure_8(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerReduceStringPrototypeSliceClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_string_prototype_slice_closure_8);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_3>())
                    as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_prototype_slice_closure_9(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerReduceStringPrototypeSliceClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_string_prototype_slice_closure_9);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_4>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_4,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_4>())
                    as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_prototype_slice_closure_10(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_5,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerReduceStringPrototypeSliceClosure_5>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_string_prototype_slice_closure_10);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_5>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_5,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerReduceStringPrototypeSliceClosure_5>())
                    as *mut JSCallReducerAssemblerReduceStringPrototypeSliceClosure_5,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_array_prototype_at_closure_2(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_array_prototype_at_closure_2);
        (*this).__policy = __policy::__create::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure>())
                    as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_array_prototype_at_closure_3(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_array_prototype_at_closure_3);
        (*this).__policy = __policy::__create::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_3>())
                    as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeAtClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_array_prototype_index_of_includes_closure(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure>(
            __f,
        ) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_array_prototype_index_of_includes_closure);
        (*this).__policy =
            __policy::__create::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure,
                >())
                    as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_array_prototype_index_of_includes_closure_2(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure_2,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_array_prototype_index_of_includes_closure_2);
        (*this).__policy =
            __policy::__create::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure_2,
                >())
                    as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeIndexOfIncludesClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_array_buffer_view_byte_length_accessor_closure(
        this: *mut Self,
        __f: *mut JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_array_buffer_view_byte_length_accessor_closure);
        (*this).__policy = __policy::__create::<JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure>())
                    as *mut JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_array_buffer_view_byte_length_accessor_closure_2(
        this: *mut Self,
        __f: *mut JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_array_buffer_view_byte_length_accessor_closure_2);
        (*this).__policy = __policy::__create::<JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure_2>())
                    as *mut JSCallReducerReduceArrayBufferViewByteLengthAccessorClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_typed_array_prototype_length_closure(
        this: *mut Self,
        __f: *mut JSCallReducerReduceTypedArrayPrototypeLengthClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerReduceTypedArrayPrototypeLengthClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_typed_array_prototype_length_closure);
        (*this).__policy = __policy::__create::<JSCallReducerReduceTypedArrayPrototypeLengthClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut JSCallReducerReduceTypedArrayPrototypeLengthClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerReduceTypedArrayPrototypeLengthClosure>())
                    as *mut JSCallReducerReduceTypedArrayPrototypeLengthClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_typed_array_prototype_length_closure_2(
        this: *mut Self,
        __f: *mut JSCallReducerReduceTypedArrayPrototypeLengthClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerReduceTypedArrayPrototypeLengthClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_typed_array_prototype_length_closure_2);
        (*this).__policy = __policy::__create::<JSCallReducerReduceTypedArrayPrototypeLengthClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut JSCallReducerReduceTypedArrayPrototypeLengthClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerReduceTypedArrayPrototypeLengthClosure_2>())
                    as *mut JSCallReducerReduceTypedArrayPrototypeLengthClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_127(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_201(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_97 {
    #[inline]
    pub unsafe fn __empty_func_number_2(p1: *const __policy_storage, p2: *mut TNode<Number>) -> TNode<Number> {
        __throw_bad_function_call_2()
    }

    pub unsafe fn __call_func_plain_reduce_array_prototype_reduce_closure_3(
        p0: *const __policy_storage,
        p1: *mut TNode<Number>,
    ) -> TNode<Number> {
        Self::__call_func::<
            TNode<Number>,
            IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3,
            TNode<Number>,
            0,
        >(p0, *p1)
    }

    pub unsafe fn __call_func_plain_reduce_array_prototype_reduce_closure_4(
        p0: *const __policy_storage,
        p1: *mut TNode<Number>,
    ) -> TNode<Number> {
        Self::__call_func::<
            TNode<Number>,
            IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_5,
            TNode<Number>,
            0,
        >(p0, *p1)
    }

    pub unsafe fn __call_func_plain_for_zero_until_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<Number>,
    ) -> TNode<Number> {
        Self::__call_func::<TNode<Number>, JSCallReducerAssemblerForZeroUntilClosure_2, TNode<Number>, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_for1_zero_until_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<Number>,
    ) -> TNode<Number> {
        Self::__call_func::<TNode<Number>, JSCallReducerAssemblerFor1ZeroUntilClosure_2, TNode<Number>, 0>(p0, *p1)
    }

    #[inline]
    pub unsafe fn new_114() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_number_2),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_array_prototype_reduce_closure_3(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3>(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_reduce_array_prototype_reduce_closure_3);
        (*this).__policy =
            __policy::__create::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3>())
                    as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_array_prototype_reduce_closure_4(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_5,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_5>(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_reduce_array_prototype_reduce_closure_4);
        (*this).__policy =
            __policy::__create::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_5>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_5,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_5>())
                    as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_5,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_for_zero_until_closure_2(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerForZeroUntilClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerForZeroUntilClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_for_zero_until_closure_2);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerForZeroUntilClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerForZeroUntilClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerForZeroUntilClosure_2>())
                    as *mut JSCallReducerAssemblerForZeroUntilClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_for1_zero_until_closure_2(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerFor1ZeroUntilClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerFor1ZeroUntilClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_for1_zero_until_closure_2);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerFor1ZeroUntilClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerFor1ZeroUntilClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerFor1ZeroUntilClosure_2>())
                    as *mut JSCallReducerAssemblerFor1ZeroUntilClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_128(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_203(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode<Word32T>> {
    #[inline]
    pub unsafe fn __empty_func_97(p1: *const __policy_storage) -> TNode<Word32T> { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn __call_func_build_detached_or_out_of_bounds_check_closure(
        __buf: *const __policy_storage,
    ) -> TNode<Word32T> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure;
        __invoke_r::<
            *mut ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure,
            TNode<Word32T>,
            ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_build_detached_or_out_of_bounds_check_closure_2(
        __buf: *const __policy_storage,
    ) -> TNode<Word32T> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_2;
        __invoke_r::<
            *mut ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_2,
            TNode<Word32T>,
            ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_build_detached_or_out_of_bounds_check_closure_3(
        __buf: *const __policy_storage,
    ) -> TNode<Word32T> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_3;
        __invoke_r::<
            *mut ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_3,
            TNode<Word32T>,
            ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_3,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_build_detached_or_out_of_bounds_check_closure_4(
        __buf: *const __policy_storage,
    ) -> TNode<Word32T> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_4;
        __invoke_r::<
            *mut ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_4,
            TNode<Word32T>,
            ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_4,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn new_115() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_97),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_detached_or_out_of_bounds_check_closure(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_detached_or_out_of_bounds_check_closure);
        (*this).__policy = __policy::__create::<ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure>())
                    as *mut ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_detached_or_out_of_bounds_check_closure_2(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_detached_or_out_of_bounds_check_closure_2);
        (*this).__policy = __policy::__create::<ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_2>())
                    as *mut ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_detached_or_out_of_bounds_check_closure_3(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_detached_or_out_of_bounds_check_closure_3);
        (*this).__policy = __policy::__create::<ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_3>())
                    as *mut ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_detached_or_out_of_bounds_check_closure_4(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_build_detached_or_out_of_bounds_check_closure_4);
        (*this).__policy = __policy::__create::<ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_4>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_4,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_4>())
                    as *mut ArrayBufferViewAccessBuilderBuildDetachedOrOutOfBoundsCheckClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_129(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_205(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage)> {
    #[inline]
    pub unsafe fn __empty_func_98(p1: *const __policy_storage) { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn __call_func_call_once_closure_3(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CallOnceClosure<*mut StartupData>;
        __invoke_r_ref_void_2::<*mut CallOnceClosure<*mut StartupData>, CallOnceClosure<*mut StartupData>>(func);
    }

    #[inline]
    pub unsafe fn __call_func_call_once_closure(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut once::CallOnceClosure;
        __invoke_r_ref_void_2::<*mut once::CallOnceClosure, once::CallOnceClosure>(func);
    }

    #[inline]
    pub unsafe fn __call_func_call_once_closure_5(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut CallOnceClosureCodeRange;
        __invoke_r_ref_void_2::<*mut CallOnceClosureCodeRange, CallOnceClosureCodeRange>(func);
    }

    #[inline]
    pub unsafe fn __call_func_reduce_promise_constructor_closure(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_2;
        __invoke_r_ref_void_2::<
            *mut PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_2,
            PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_2,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_reduce_promise_constructor_closure_2(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure;
        __invoke_r_ref_void_2::<
            *mut PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure,
            PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_throw_if_not_callable_closure(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut ThrowIfNotCallableClosure;
        __invoke_r_ref_void_2::<*mut ThrowIfNotCallableClosure, ThrowIfNotCallableClosure>(func);
    }

    #[inline]
    pub unsafe fn __call_func_reduce_js_store_context_closure(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut JSTypedLoweringReduceJSStoreContextClosure;
        __invoke_r_ref_void_2::<
            *mut JSTypedLoweringReduceJSStoreContextClosure,
            JSTypedLoweringReduceJSStoreContextClosure,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_reduce_js_store_context_closure_2(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut JSTypedLoweringReduceJSStoreContextClosure_2;
        __invoke_r_ref_void_2::<
            *mut JSTypedLoweringReduceJSStoreContextClosure_2,
            JSTypedLoweringReduceJSStoreContextClosure_2,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_reduce_js_store_context_closure_3(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut JSTypedLoweringReduceJSStoreContextClosure_3;
        __invoke_r_ref_void_2::<
            *mut JSTypedLoweringReduceJSStoreContextClosure_3,
            JSTypedLoweringReduceJSStoreContextClosure_3,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_reduce_js_store_context_closure_4(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut JSTypedLoweringReduceJSStoreContextClosure_4;
        __invoke_r_ref_void_2::<
            *mut JSTypedLoweringReduceJSStoreContextClosure_4,
            JSTypedLoweringReduceJSStoreContextClosure_4,
        >(func);
    }

    #[inline]
    pub unsafe fn __call_func_post_garbage_collection_processing_closure(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut PostGarbageCollectionProcessingClosure;
        __invoke_r_ref_void_2::<*mut PostGarbageCollectionProcessingClosure, PostGarbageCollectionProcessingClosure>(
            func,
        );
    }

    #[inline]
    pub unsafe fn __call_func_schedule_reporting_task_closure(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ScheduleReportingTaskClosure;
        __invoke_r_ref_void_2::<*mut ScheduleReportingTaskClosure, ScheduleReportingTaskClosure>(func);
    }

    #[inline]
    pub unsafe fn __call_func_schedule_gc_task_closure(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ScheduleGCTaskClosure;
        __invoke_r_ref_void_2::<*mut ScheduleGCTaskClosure, ScheduleGCTaskClosure>(func);
    }

    #[inline]
    pub unsafe fn new_117() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_98),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_call_once_closure_3(this: *mut Self, __f: *mut CallOnceClosure<*mut StartupData>) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CallOnceClosure<*mut StartupData>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_call_once_closure_3);
        (*this).__policy = __policy::__create::<CallOnceClosure<*mut StartupData>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CallOnceClosure<*mut StartupData>, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CallOnceClosure<*mut StartupData>>())
                    as *mut CallOnceClosure<*mut StartupData>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_call_once_closure_5(this: *mut Self, __f: *mut CallOnceClosureCodeRange) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CallOnceClosureCodeRange>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_call_once_closure_5);
        (*this).__policy = __policy::__create::<CallOnceClosureCodeRange>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CallOnceClosureCodeRange, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CallOnceClosureCodeRange>()) as *mut CallOnceClosureCodeRange,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_call_once_closure(this: *mut Self, __f: *mut once::CallOnceClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const once::CallOnceClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_call_once_closure);
        (*this).__policy = __policy::__create::<once::CallOnceClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut once::CallOnceClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<once::CallOnceClosure>()) as *mut once::CallOnceClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_promise_constructor_closure(
        this: *mut Self,
        __f: *mut PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_promise_constructor_closure);
        (*this).__policy = __policy::__create::<PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_2>())
                    as *mut PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_promise_constructor_closure_2(
        this: *mut Self,
        __f: *mut PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_promise_constructor_closure_2);
        (*this).__policy = __policy::__create::<PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure>())
                    as *mut PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_throw_if_not_callable_closure(this: *mut Self, __f: *mut ThrowIfNotCallableClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ThrowIfNotCallableClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_throw_if_not_callable_closure);
        (*this).__policy = __policy::__create::<ThrowIfNotCallableClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ThrowIfNotCallableClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ThrowIfNotCallableClosure>()) as *mut ThrowIfNotCallableClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_js_store_context_closure(
        this: *mut Self,
        __f: *mut JSTypedLoweringReduceJSStoreContextClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSTypedLoweringReduceJSStoreContextClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_js_store_context_closure);
        (*this).__policy = __policy::__create::<JSTypedLoweringReduceJSStoreContextClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut JSTypedLoweringReduceJSStoreContextClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSTypedLoweringReduceJSStoreContextClosure>())
                    as *mut JSTypedLoweringReduceJSStoreContextClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_js_store_context_closure_2(
        this: *mut Self,
        __f: *mut JSTypedLoweringReduceJSStoreContextClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSTypedLoweringReduceJSStoreContextClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_js_store_context_closure_2);
        (*this).__policy = __policy::__create::<JSTypedLoweringReduceJSStoreContextClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut JSTypedLoweringReduceJSStoreContextClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSTypedLoweringReduceJSStoreContextClosure_2>())
                    as *mut JSTypedLoweringReduceJSStoreContextClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_js_store_context_closure_3(
        this: *mut Self,
        __f: *mut JSTypedLoweringReduceJSStoreContextClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSTypedLoweringReduceJSStoreContextClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_js_store_context_closure_3);
        (*this).__policy = __policy::__create::<JSTypedLoweringReduceJSStoreContextClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut JSTypedLoweringReduceJSStoreContextClosure_3, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSTypedLoweringReduceJSStoreContextClosure_3>())
                    as *mut JSTypedLoweringReduceJSStoreContextClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_js_store_context_closure_4(
        this: *mut Self,
        __f: *mut JSTypedLoweringReduceJSStoreContextClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSTypedLoweringReduceJSStoreContextClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_js_store_context_closure_4);
        (*this).__policy = __policy::__create::<JSTypedLoweringReduceJSStoreContextClosure_4>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut JSTypedLoweringReduceJSStoreContextClosure_4, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSTypedLoweringReduceJSStoreContextClosure_4>())
                    as *mut JSTypedLoweringReduceJSStoreContextClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_post_garbage_collection_processing_closure(
        this: *mut Self,
        __f: *mut PostGarbageCollectionProcessingClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const PostGarbageCollectionProcessingClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_post_garbage_collection_processing_closure);
        (*this).__policy = __policy::__create::<PostGarbageCollectionProcessingClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut PostGarbageCollectionProcessingClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<PostGarbageCollectionProcessingClosure>())
                    as *mut PostGarbageCollectionProcessingClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_schedule_reporting_task_closure(
        this: *mut Self,
        __f: *mut ScheduleReportingTaskClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ScheduleReportingTaskClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_schedule_reporting_task_closure);
        (*this).__policy = __policy::__create::<ScheduleReportingTaskClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ScheduleReportingTaskClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ScheduleReportingTaskClosure>()) as *mut ScheduleReportingTaskClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_schedule_gc_task_closure(this: *mut Self, __f: *mut ScheduleGCTaskClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ScheduleGCTaskClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_schedule_gc_task_closure);
        (*this).__policy = __policy::__create::<ScheduleGCTaskClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ScheduleGCTaskClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<ScheduleGCTaskClosure>()) as *mut ScheduleGCTaskClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_137(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_104(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn assign_90(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const shared_ptr<NativeModule>)> {
    #[inline]
    pub unsafe fn __empty_func_native_module(p1: *const __policy_storage, p2: *const shared_ptr<NativeModule>) {
        __throw_bad_function_call_2()
    }

    pub unsafe fn __call_func_plain_set_more_functions_can_be_serialized_callback_closure(
        p0: *const __policy_storage,
        p1: *const shared_ptr<NativeModule>,
    ) {
        Self::__call_func_3::<
            shared_ptr<NativeModule>,
            ImplSetMoreFunctionsCanBeSerializedCallbackClosure,
            *const shared_ptr<NativeModule>,
            (),
        >(p0, *p1)
    }

    pub unsafe fn __call_func_plain_set_more_functions_can_be_serialized_callback_closure_2(
        p0: *const __policy_storage,
        p1: *const shared_ptr<NativeModule>,
    ) {
        Self::__call_func_3::<
            shared_ptr<NativeModule>,
            WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure,
            *const shared_ptr<NativeModule>,
            (),
        >(p0, *p1)
    }

    #[inline]
    pub unsafe fn new_119() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_native_module),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_set_more_functions_can_be_serialized_callback_closure(
        this: *mut Self,
        __f: *mut ImplSetMoreFunctionsCanBeSerializedCallbackClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ImplSetMoreFunctionsCanBeSerializedCallbackClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_set_more_functions_can_be_serialized_callback_closure);
        (*this).__policy = __policy::__create::<ImplSetMoreFunctionsCanBeSerializedCallbackClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut ImplSetMoreFunctionsCanBeSerializedCallbackClosure,
                ImplSetMoreFunctionsCanBeSerializedCallbackClosure::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ImplSetMoreFunctionsCanBeSerializedCallbackClosure>())
                    as *mut ImplSetMoreFunctionsCanBeSerializedCallbackClosure,
                ImplSetMoreFunctionsCanBeSerializedCallbackClosure::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_set_more_functions_can_be_serialized_callback_closure_2(
        this: *mut Self,
        __f: *mut WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_set_more_functions_can_be_serialized_callback_closure_2);
        (*this).__policy = __policy::__create::<WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure,
                WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure::new_move(__f),
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure>())
                    as *mut WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure,
                WasmStreamingImplSetMoreFunctionsCanBeSerializedCallbackClosure::new_move(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_move_106(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_222(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_92(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func_100 {
    #[inline]
    pub unsafe fn __empty_func_i32_u8(
        p1: *const __policy_storage,
        p2: i32,
        p3: *mut span<u8, *const u8>,
        p4: *mut span<u8, *const u8>,
        p5: *mut string_view,
    ) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_122() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_i32_u8),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_move_108(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_231(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_93(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

#[cfg(not(feature = "libv8.so"))]
impl __policy_func<unsafe fn(*const __policy_storage, *mut VariantWasmModuleObject)> {
    #[inline]
    pub unsafe fn __empty_func_wasm_module_object(p1: *const __policy_storage, p2: *mut VariantWasmModuleObject) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_125() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_wasm_module_object),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_148(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_238(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl __policy_func<unsafe fn(*const __policy_storage, *mut ModuleCachingInterface)> {
    #[inline]
    pub unsafe fn __empty_func_module_caching_interface(p1: *const __policy_storage, p2: *mut ModuleCachingInterface) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_128() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_module_caching_interface),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn destroy_244(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_117 {
    #[inline]
    pub unsafe fn __empty_func_number_object(
        p1: *const __policy_storage,
        p2: *mut TNode<Number>,
        p3: *mut TNode<Object>,
    ) {
        __throw_bad_function_call_2()
    }

    pub unsafe fn __call_func_plain_reduce_array_prototype_reduce_closure_object(
        p0: *const __policy_storage,
        p1: *mut TNode<Number>,
        p2: *mut TNode<Object>,
    ) {
        Self::__call_func_7::<
            TNode<Number>,
            *mut TNode<Object>,
            IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2,
        >(p0, *p1, p2)
    }

    pub unsafe fn __call_func_plain_reduce_array_prototype_filter_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Number>,
        p2: *mut TNode<Object>,
    ) {
        Self::__call_func_7::<TNode<Number>, *mut TNode<Object>, ReduceArrayPrototypeFilterClosure>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn new_132() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_number_object),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_array_prototype_reduce_closure_6(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2>(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_reduce_array_prototype_reduce_closure_object);
        (*this).__policy =
            __policy::__create::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2>())
                    as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_array_prototype_filter_closure(
        this: *mut Self,
        __f: *mut ReduceArrayPrototypeFilterClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ReduceArrayPrototypeFilterClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_reduce_array_prototype_filter_closure);
        (*this).__policy = __policy::__create::<ReduceArrayPrototypeFilterClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ReduceArrayPrototypeFilterClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ReduceArrayPrototypeFilterClosure>())
                    as *mut ReduceArrayPrototypeFilterClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_158(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_278(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Tagged<Map>)> {
    #[inline]
    pub unsafe fn __empty_func_map_tagged(p1: *const __policy_storage, p2: *mut Tagged<Map>) {
        __throw_bad_function_call_2()
    }

    pub unsafe fn __call_func_plain_instance_size_with_min_slack_closure(
        p0: *const __policy_storage,
        p1: *mut Tagged<Map>,
    ) {
        Self::__call_func_move::<InstanceSizeWithMinSlackClosure>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_complete_inobject_slack_tracking_closure(
        p0: *const __policy_storage,
        p1: *mut Tagged<Map>,
    ) {
        Self::__call_func_move::<MapUpdaterCompleteInobjectSlackTrackingClosure>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_complete_inobject_slack_tracking_closure_2(
        p0: *const __policy_storage,
        p1: *mut Tagged<Map>,
    ) {
        Self::__call_func_move::<MapUpdaterCompleteInobjectSlackTrackingClosure_2>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_compute_min_object_slack_closure(
        p0: *const __policy_storage,
        p1: *mut Tagged<Map>,
    ) {
        Self::__call_func_move::<ComputeMinObjectSlackClosure>(p0, *p1)
    }

    #[inline]
    pub unsafe fn new_133() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_map_tagged),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn construct_from_instance_size_with_min_slack_closure(
        this: *mut Self,
        __f: *mut InstanceSizeWithMinSlackClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const InstanceSizeWithMinSlackClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_instance_size_with_min_slack_closure);
        (*this).__policy = __policy::__create::<InstanceSizeWithMinSlackClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut InstanceSizeWithMinSlackClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<InstanceSizeWithMinSlackClosure>()) as *mut InstanceSizeWithMinSlackClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_complete_inobject_slack_tracking_closure(
        this: *mut Self,
        __f: *mut MapUpdaterCompleteInobjectSlackTrackingClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MapUpdaterCompleteInobjectSlackTrackingClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_complete_inobject_slack_tracking_closure);
        (*this).__policy = __policy::__create::<MapUpdaterCompleteInobjectSlackTrackingClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut MapUpdaterCompleteInobjectSlackTrackingClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<MapUpdaterCompleteInobjectSlackTrackingClosure>())
                    as *mut MapUpdaterCompleteInobjectSlackTrackingClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_complete_inobject_slack_tracking_closure_2(
        this: *mut Self,
        __f: *mut MapUpdaterCompleteInobjectSlackTrackingClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MapUpdaterCompleteInobjectSlackTrackingClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_complete_inobject_slack_tracking_closure_2);
        (*this).__policy = __policy::__create::<MapUpdaterCompleteInobjectSlackTrackingClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut MapUpdaterCompleteInobjectSlackTrackingClosure_2;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<MapUpdaterCompleteInobjectSlackTrackingClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_compute_min_object_slack_closure(
        this: *mut Self,
        __f: *mut ComputeMinObjectSlackClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ComputeMinObjectSlackClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_compute_min_object_slack_closure);
        (*this).__policy = __policy::__create::<ComputeMinObjectSlackClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ComputeMinObjectSlackClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ComputeMinObjectSlackClosure>()) as *mut ComputeMinObjectSlackClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_280(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl __policy_func<unsafe fn(*const __policy_storage, *mut rt::c_void, *mut string_view)> {
    #[inline]
    pub unsafe fn __empty_func_void(p1: *const __policy_storage, p2: *mut rt::c_void, p3: *mut string_view) {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_137() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_void),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_172(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_300(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl __policy_func<unsafe fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void> {
    #[inline]
    pub unsafe fn __empty_func_str_crash_key_size(
        p1: *const __policy_storage,
        p2: *const i8,
        p3: CrashKeySize,
    ) -> *mut rt::c_void {
        __throw_bad_function_call_2()
    }

    pub unsafe fn __empty_func_plain(p0: *const __policy_storage, p1: *const i8, p2: i32) -> *mut rt::c_void {
        Self::__empty_func_str_crash_key_size(p0, p1, CrashKeySize::from_raw(p2))
    }

    #[inline]
    pub unsafe fn new_138() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_174(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_302(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn call_str_crash_key_size(
        this: *const Self,
        __args: *const i8,
        __args_2: CrashKeySize,
    ) -> *mut rt::c_void {
        rt::known((*this).__func)(&raw const (*this).__buf, __args, __args_2 as i32)
    }
}

impl __policy_func_4 {
    pub unsafe fn __call_func_plain_print_turboshaft_graph_for_turbolizer_closure(
        p0: *const __policy_storage,
        p1: *mut ostream,
        p2: *const Graph,
        p3: *mut OpIndex,
    ) -> bool {
        Self::__call_func_8::<*mut ostream, *const Graph, OpIndex, PrintTurboshaftGraphForTurbolizerClosure_4>(
            p0, p1, p2, *p3,
        )
    }

    pub unsafe fn __call_func_plain_print_turboshaft_graph_for_turbolizer_closure_2(
        p0: *const __policy_storage,
        p1: *mut ostream,
        p2: *const Graph,
        p3: *mut OpIndex,
    ) -> bool {
        Self::__call_func_8::<*mut ostream, *const Graph, OpIndex, PrintTurboshaftGraphForTurbolizerClosure>(
            p0, p1, p2, *p3,
        )
    }

    pub unsafe fn __call_func_plain_print_turboshaft_graph_for_turbolizer_closure_3(
        p0: *const __policy_storage,
        p1: *mut ostream,
        p2: *const Graph,
        p3: *mut OpIndex,
    ) -> bool {
        Self::__call_func_8::<*mut ostream, *const Graph, OpIndex, PrintTurboshaftGraphForTurbolizerClosure_2>(
            p0, p1, p2, *p3,
        )
    }

    pub unsafe fn __call_func_plain_print_turboshaft_graph_for_turbolizer_closure_4(
        p0: *const __policy_storage,
        p1: *mut ostream,
        p2: *const Graph,
        p3: *mut OpIndex,
    ) -> bool {
        Self::__call_func_8::<*mut ostream, *const Graph, OpIndex, PrintTurboshaftGraphForTurbolizerClosure_3>(
            p0, p1, p2, *p3,
        )
    }

    pub unsafe fn __call_func_plain_analyze_closure_2(
        p0: *const __policy_storage,
        p1: *mut ostream,
        p2: *const Graph,
        p3: *mut OpIndex,
    ) -> bool {
        Self::__call_func_8::<
            *mut ostream,
            *const Graph,
            OpIndex,
            AnalyzeClosure<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >(p0, p1, p2, *p3)
    }

    pub unsafe fn __call_func_plain_analyze_closure(
        p0: *const __policy_storage,
        p1: *mut ostream,
        p2: *const Graph,
        p3: *mut OpIndex,
    ) -> bool {
        Self::__call_func_8::<*mut ostream, *const Graph, OpIndex, AnalyzeClosure<AssemblerOpInterfaceAssertTypesReducer>>(
            p0, p1, p2, *p3,
        )
    }

    #[inline]
    pub unsafe fn construct_from_print_turboshaft_graph_for_turbolizer_closure(
        this: *mut Self,
        __f: *mut PrintTurboshaftGraphForTurbolizerClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const PrintTurboshaftGraphForTurbolizerClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_print_turboshaft_graph_for_turbolizer_closure);
        (*this).__policy = __policy::__create::<PrintTurboshaftGraphForTurbolizerClosure_4>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut PrintTurboshaftGraphForTurbolizerClosure_4;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<PrintTurboshaftGraphForTurbolizerClosure_4>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_print_turboshaft_graph_for_turbolizer_closure_2(
        this: *mut Self,
        __f: *mut PrintTurboshaftGraphForTurbolizerClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const PrintTurboshaftGraphForTurbolizerClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_print_turboshaft_graph_for_turbolizer_closure_2);
        (*this).__policy = __policy::__create::<PrintTurboshaftGraphForTurbolizerClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut PrintTurboshaftGraphForTurbolizerClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<PrintTurboshaftGraphForTurbolizerClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_print_turboshaft_graph_for_turbolizer_closure_3(
        this: *mut Self,
        __f: *mut PrintTurboshaftGraphForTurbolizerClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const PrintTurboshaftGraphForTurbolizerClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_print_turboshaft_graph_for_turbolizer_closure_3);
        (*this).__policy = __policy::__create::<PrintTurboshaftGraphForTurbolizerClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut PrintTurboshaftGraphForTurbolizerClosure_2;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<PrintTurboshaftGraphForTurbolizerClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_print_turboshaft_graph_for_turbolizer_closure_4(
        this: *mut Self,
        __f: *mut PrintTurboshaftGraphForTurbolizerClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const PrintTurboshaftGraphForTurbolizerClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_print_turboshaft_graph_for_turbolizer_closure_4);
        (*this).__policy = __policy::__create::<PrintTurboshaftGraphForTurbolizerClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut PrintTurboshaftGraphForTurbolizerClosure_3;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<PrintTurboshaftGraphForTurbolizerClosure_3>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_analyze_closure(
        this: *mut Self,
        __f: *mut AnalyzeClosure<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const AnalyzeClosure<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_analyze_closure_2);
        (*this).__policy = __policy::__create::<
            AnalyzeClosure<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut AnalyzeClosure<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    AnalyzeClosure<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
                >())
                    as *mut AnalyzeClosure<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_analyze_closure_2(
        this: *mut Self,
        __f: *mut AnalyzeClosure<AssemblerOpInterfaceAssertTypesReducer>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AnalyzeClosure<AssemblerOpInterfaceAssertTypesReducer>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_analyze_closure);
        (*this).__policy = __policy::__create::<AnalyzeClosure<AssemblerOpInterfaceAssertTypesReducer>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut AnalyzeClosure<AssemblerOpInterfaceAssertTypesReducer>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AnalyzeClosure<AssemblerOpInterfaceAssertTypesReducer>>())
                    as *mut AnalyzeClosure<AssemblerOpInterfaceAssertTypesReducer>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_5(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_14(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_6 {
    pub unsafe fn __call_func_plain_declares_locals_closure(
        p0: *const __policy_storage,
        p1: *mut DirectHandle<String>,
        p2: *mut DirectHandle<Object>,
        p3: u32,
    ) -> bool {
        Self::__call_func_8::<DirectHandle<String>, DirectHandle<Object>, ScopeIteratorScopeType, DeclaresLocalsClosure>(
            p0,
            *p1,
            *p2,
            ScopeIteratorScopeType::from_raw(p3),
        )
    }

    pub unsafe fn __call_func_plain_get_variable_info_closure(
        p0: *const __policy_storage,
        p1: *mut DirectHandle<String>,
        p2: *mut DirectHandle<Object>,
        p3: u32,
    ) -> bool {
        Self::__call_func_8::<DirectHandle<String>, DirectHandle<Object>, ScopeIteratorScopeType, GetVariableInfoClosure>(
            p0,
            *p1,
            *p2,
            ScopeIteratorScopeType::from_raw(p3),
        )
    }

    pub unsafe fn __call_func_plain_scope_object_closure(
        p0: *const __policy_storage,
        p1: *mut DirectHandle<String>,
        p2: *mut DirectHandle<Object>,
        p3: u32,
    ) -> bool {
        Self::__call_func_8::<DirectHandle<String>, DirectHandle<Object>, ScopeIteratorScopeType, ScopeObjectClosure>(
            p0,
            *p1,
            *p2,
            ScopeIteratorScopeType::from_raw(p3),
        )
    }

    #[inline]
    pub unsafe fn construct_from_declares_locals_closure(this: *mut Self, __f: *mut DeclaresLocalsClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const DeclaresLocalsClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_declares_locals_closure);
        (*this).__policy = __policy::__create::<DeclaresLocalsClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut DeclaresLocalsClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<DeclaresLocalsClosure>()) as *mut DeclaresLocalsClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_get_variable_info_closure(this: *mut Self, __f: *mut GetVariableInfoClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GetVariableInfoClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_get_variable_info_closure);
        (*this).__policy = __policy::__create::<GetVariableInfoClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GetVariableInfoClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<GetVariableInfoClosure>()) as *mut GetVariableInfoClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_scope_object_closure(this: *mut Self, __f: *mut ScopeObjectClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ScopeObjectClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_scope_object_closure);
        (*this).__policy = __policy::__create::<ScopeObjectClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ScopeObjectClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<ScopeObjectClosure>()) as *mut ScopeObjectClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_18(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn call_string(
        this: *const Self,
        __args: *mut DirectHandle<String>,
        __args_2: *mut DirectHandle<Object>,
        __args_3: ScopeIteratorScopeType,
    ) -> bool {
        rt::known((*this).__func)(&raw const (*this).__buf, __args, __args_2, __args_3 as u32)
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, InstanceType) -> bool> {
    #[inline]
    pub unsafe fn __call_func_all_of_instance_types_are_closure(
        __buf: *const __policy_storage,
        __args: InstanceType,
    ) -> bool {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut MapInferenceAllOfInstanceTypesAreClosure;
        __invoke_r_2::<
            *mut MapInferenceAllOfInstanceTypesAreClosure,
            InstanceType,
            bool,
            MapInferenceAllOfInstanceTypesAreClosure,
            InstanceType,
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_any_of_instance_types_are_closure(
        __buf: *const __policy_storage,
        __args: InstanceType,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AnyOfInstanceTypesAreClosure;
        __invoke_r_2::<
            *mut AnyOfInstanceTypesAreClosure,
            InstanceType,
            bool,
            AnyOfInstanceTypesAreClosure,
            InstanceType,
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_all_of_instance_types_are_closure_2(
        __buf: *const __policy_storage,
        __args: InstanceType,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AllOfInstanceTypesAreClosure;
        __invoke_r_2::<
            *mut AllOfInstanceTypesAreClosure,
            InstanceType,
            bool,
            AllOfInstanceTypesAreClosure,
            InstanceType,
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_fn_instance_type(__buf: *const __policy_storage, __args: InstanceType) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Option<unsafe fn(InstanceType) -> bool>;
        __invoke_r_2::<
            Option<unsafe fn(InstanceType) -> bool>,
            InstanceType,
            bool,
            Option<unsafe fn(InstanceType) -> bool>,
            InstanceType,
            0,
        >(*func, __args)
    }

    #[inline]
    pub unsafe fn construct_from_all_of_instance_types_are_closure(
        this: *mut Self,
        __f: *mut MapInferenceAllOfInstanceTypesAreClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MapInferenceAllOfInstanceTypesAreClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_all_of_instance_types_are_closure);
        (*this).__policy = __policy::__create::<MapInferenceAllOfInstanceTypesAreClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut MapInferenceAllOfInstanceTypesAreClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<MapInferenceAllOfInstanceTypesAreClosure>())
                    as *mut MapInferenceAllOfInstanceTypesAreClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_any_of_instance_types_are_closure(
        this: *mut Self,
        __f: *mut AnyOfInstanceTypesAreClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AnyOfInstanceTypesAreClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_any_of_instance_types_are_closure);
        (*this).__policy = __policy::__create::<AnyOfInstanceTypesAreClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AnyOfInstanceTypesAreClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AnyOfInstanceTypesAreClosure>()) as *mut AnyOfInstanceTypesAreClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_all_of_instance_types_are_closure_2(
        this: *mut Self,
        __f: *mut AllOfInstanceTypesAreClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AllOfInstanceTypesAreClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_all_of_instance_types_are_closure_2);
        (*this).__policy = __policy::__create::<AllOfInstanceTypesAreClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AllOfInstanceTypesAreClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<AllOfInstanceTypesAreClosure>()) as *mut AllOfInstanceTypesAreClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_fn_3(this: *mut Self, __f: Option<unsafe fn(InstanceType) -> bool>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null_fn::<InstanceType>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_fn_instance_type);
        (*this).__policy = __policy::__create::<Option<unsafe fn(InstanceType) -> bool>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut Option<unsafe fn(InstanceType) -> bool>, __f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<Option<unsafe fn(InstanceType) -> bool>>())
                    as *mut Option<unsafe fn(InstanceType) -> bool>,
                __f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_8(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_19(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, u8) -> bool> {
    pub unsafe fn __call_func_plain_get_private_members_closure_is_static_flag(
        p0: *const __policy_storage,
        p1: u8,
    ) -> bool {
        Self::__call_func::<IsStaticFlag, GetPrivateMembersClosure, IsStaticFlag, 0>(p0, IsStaticFlag::from_raw(p1))
    }

    pub unsafe fn __call_func_plain_get_private_members_closure_is_static_flag_2(
        p0: *const __policy_storage,
        p1: u8,
    ) -> bool {
        Self::__call_func::<IsStaticFlag, GetPrivateMembersClosure_2, IsStaticFlag, 0>(p0, IsStaticFlag::from_raw(p1))
    }

    #[inline]
    pub unsafe fn __call_func_fn_variable_mode(__buf: *const __policy_storage, __args: VariableMode) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Option<unsafe fn(u8) -> bool>;
        __invoke_r_bool(*func, __args)
    }

    pub unsafe fn __call_func_plain_fn(p0: *const __policy_storage, p1: u8) -> bool {
        Self::__call_func_fn_variable_mode(p0, VariableMode::from_raw(p1))
    }

    #[inline]
    pub unsafe fn construct_from_get_private_members_closure(this: *mut Self, __f: *mut GetPrivateMembersClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GetPrivateMembersClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_get_private_members_closure_is_static_flag);
        (*this).__policy = __policy::__create::<GetPrivateMembersClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut GetPrivateMembersClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<GetPrivateMembersClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_get_private_members_closure_2(this: *mut Self, __f: *mut GetPrivateMembersClosure_2) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GetPrivateMembersClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_get_private_members_closure_is_static_flag_2);
        (*this).__policy = __policy::__create::<GetPrivateMembersClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut GetPrivateMembersClosure_2;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<GetPrivateMembersClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_fn_4(this: *mut Self, __f: Option<unsafe fn(u8) -> bool>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null_fn::<u8>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_fn);
        (*this).__policy = __policy::__create::<Option<unsafe fn(u8) -> bool>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut Option<unsafe fn(u8) -> bool>, __f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<Option<unsafe fn(u8) -> bool>>()) as *mut Option<unsafe fn(u8) -> bool>,
                __f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_20(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn destroy_22(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn call_is_static_flag(this: *const Self, __args: IsStaticFlag) -> bool {
        rt::known((*this).__func)(&raw const (*this).__buf, __args as u8)
    }

    #[inline]
    pub unsafe fn call_variable_mode(this: *const Self, __args: VariableMode) -> bool {
        rt::known((*this).__func)(&raw const (*this).__buf, __args as u8)
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TaggedHeapObject) -> bool> {
    pub unsafe fn __call_func_plain_collect_garbage_closure(
        p0: *const __policy_storage,
        p1: *mut TaggedHeapObject,
    ) -> bool {
        Self::__call_func::<TaggedHeapObject, ScavengerCollectorCollectGarbageClosure, TaggedHeapObject, 0>(p0, *p1)
    }

    #[inline]
    pub unsafe fn construct_from_collect_garbage_closure(
        this: *mut Self,
        __f: *mut ScavengerCollectorCollectGarbageClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ScavengerCollectorCollectGarbageClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_collect_garbage_closure);
        (*this).__policy = __policy::__create::<ScavengerCollectorCollectGarbageClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ScavengerCollectorCollectGarbageClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ScavengerCollectorCollectGarbageClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy_21(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TopLevelLiveRange) -> bool> {
    #[inline]
    pub unsafe fn __call_func_compute_state_from_many_predecessors_closure(
        __buf: *const __policy_storage,
        __args: *mut TopLevelLiveRange,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut LinearScanAllocatorComputeStateFromManyPredecessorsClosure;
        __invoke_r_2::<
            *mut LinearScanAllocatorComputeStateFromManyPredecessorsClosure,
            *mut TopLevelLiveRange,
            bool,
            LinearScanAllocatorComputeStateFromManyPredecessorsClosure,
            *mut TopLevelLiveRange,
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_compute_state_from_many_predecessors_closure_2(
        __buf: *const __policy_storage,
        __args: *mut TopLevelLiveRange,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut LinearScanAllocatorComputeStateFromManyPredecessorsClosure_2;
        __invoke_r_2::<
            *mut LinearScanAllocatorComputeStateFromManyPredecessorsClosure_2,
            *mut TopLevelLiveRange,
            bool,
            LinearScanAllocatorComputeStateFromManyPredecessorsClosure_2,
            *mut TopLevelLiveRange,
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn construct_from_compute_state_from_many_predecessors_closure(
        this: *mut Self,
        __f: *mut LinearScanAllocatorComputeStateFromManyPredecessorsClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const LinearScanAllocatorComputeStateFromManyPredecessorsClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_compute_state_from_many_predecessors_closure);
        (*this).__policy = __policy::__create::<LinearScanAllocatorComputeStateFromManyPredecessorsClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut LinearScanAllocatorComputeStateFromManyPredecessorsClosure;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<LinearScanAllocatorComputeStateFromManyPredecessorsClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_compute_state_from_many_predecessors_closure_2(
        this: *mut Self,
        __f: *mut LinearScanAllocatorComputeStateFromManyPredecessorsClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const LinearScanAllocatorComputeStateFromManyPredecessorsClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_compute_state_from_many_predecessors_closure_2);
        (*this).__policy = __policy::__create::<LinearScanAllocatorComputeStateFromManyPredecessorsClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut LinearScanAllocatorComputeStateFromManyPredecessorsClosure_2;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<LinearScanAllocatorComputeStateFromManyPredecessorsClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn destroy_23(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, f64, f64) -> f64> {
    #[inline]
    pub unsafe fn __call_func_add_closure_f64(__buf: *const __policy_storage, __args: f64, __args_2: f64) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AddClosure<64>;
        __invoke_r_6::<AddClosure<64>, f64, f64, f64>(func, __args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_func_subtract_closure_f64(__buf: *const __policy_storage, __args: f64, __args_2: f64) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut SubtractClosure<64>;
        __invoke_r_6::<SubtractClosure<64>, f64, f64, f64>(func, __args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_func_multiply_closure_f64(__buf: *const __policy_storage, __args: f64, __args_2: f64) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut MultiplyClosure<64>;
        __invoke_r_6::<MultiplyClosure<64>, f64, f64, f64>(func, __args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_func_divide_closure_f64(__buf: *const __policy_storage, __args: f64, __args_2: f64) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut DivideClosure<64>;
        __invoke_r_6::<DivideClosure<64>, f64, f64, f64>(func, __args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_func_min_closure_f64(__buf: *const __policy_storage, __args: f64, __args_2: f64) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut MinClosure<64>;
        __invoke_r_6::<MinClosure<64>, f64, f64, f64>(func, __args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_func_max_closure_f64(__buf: *const __policy_storage, __args: f64, __args_2: f64) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut MaxClosure<64>;
        __invoke_r_6::<MaxClosure<64>, f64, f64, f64>(func, __args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_func_power_closure_f64(__buf: *const __policy_storage, __args: f64, __args_2: f64) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut PowerClosure<64>;
        __invoke_r_6::<PowerClosure<64>, f64, f64, f64>(func, __args, __args_2)
    }

    #[inline]
    pub unsafe fn construct_from_add_closure(this: *mut Self, __f: *mut AddClosure<64>) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AddClosure<64>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_add_closure_f64);
        (*this).__policy = __policy::__create::<AddClosure<64>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut AddClosure<64>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<AddClosure<64>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_subtract_closure(this: *mut Self, __f: *mut SubtractClosure<64>) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const SubtractClosure<64>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_subtract_closure_f64);
        (*this).__policy = __policy::__create::<SubtractClosure<64>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut SubtractClosure<64>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<SubtractClosure<64>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_multiply_closure(this: *mut Self, __f: *mut MultiplyClosure<64>) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MultiplyClosure<64>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_multiply_closure_f64);
        (*this).__policy = __policy::__create::<MultiplyClosure<64>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut MultiplyClosure<64>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<MultiplyClosure<64>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_divide_closure(this: *mut Self, __f: *mut DivideClosure<64>) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const DivideClosure<64>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_divide_closure_f64);
        (*this).__policy = __policy::__create::<DivideClosure<64>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut DivideClosure<64>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<DivideClosure<64>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_min_closure(this: *mut Self, __f: *mut MinClosure<64>) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MinClosure<64>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_min_closure_f64);
        (*this).__policy = __policy::__create::<MinClosure<64>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut MinClosure<64>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<MinClosure<64>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_max_closure(this: *mut Self, __f: *mut MaxClosure<64>) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MaxClosure<64>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_max_closure_f64);
        (*this).__policy = __policy::__create::<MaxClosure<64>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut MaxClosure<64>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<MaxClosure<64>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_power_closure(this: *mut Self, __f: *mut PowerClosure<64>) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const PowerClosure<64>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_power_closure_f64);
        (*this).__policy = __policy::__create::<PowerClosure<64>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut PowerClosure<64>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<PowerClosure<64>>());
        }
    }

    #[inline]
    pub unsafe fn destroy_28(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, f32, f32) -> f32> {
    #[inline]
    pub unsafe fn __call_func_add_closure_f32(__buf: *const __policy_storage, __args: f32, __args_2: f32) -> f32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AddClosure<32>;
        __invoke_r_6::<AddClosure<32>, f32, f32, f32>(func, __args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_func_subtract_closure_f32(__buf: *const __policy_storage, __args: f32, __args_2: f32) -> f32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut SubtractClosure<32>;
        __invoke_r_6::<SubtractClosure<32>, f32, f32, f32>(func, __args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_func_multiply_closure_f32(__buf: *const __policy_storage, __args: f32, __args_2: f32) -> f32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut MultiplyClosure<32>;
        __invoke_r_6::<MultiplyClosure<32>, f32, f32, f32>(func, __args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_func_divide_closure_f32(__buf: *const __policy_storage, __args: f32, __args_2: f32) -> f32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut DivideClosure<32>;
        __invoke_r_6::<DivideClosure<32>, f32, f32, f32>(func, __args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_func_min_closure_f32(__buf: *const __policy_storage, __args: f32, __args_2: f32) -> f32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut MinClosure<32>;
        __invoke_r_6::<MinClosure<32>, f32, f32, f32>(func, __args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_func_max_closure_f32(__buf: *const __policy_storage, __args: f32, __args_2: f32) -> f32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut MaxClosure<32>;
        __invoke_r_6::<MaxClosure<32>, f32, f32, f32>(func, __args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_func_power_closure_f32(__buf: *const __policy_storage, __args: f32, __args_2: f32) -> f32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut PowerClosure<32>;
        __invoke_r_6::<PowerClosure<32>, f32, f32, f32>(func, __args, __args_2)
    }

    #[inline]
    pub unsafe fn construct_from_add_closure_2(this: *mut Self, __f: *mut AddClosure<32>) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AddClosure<32>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_add_closure_f32);
        (*this).__policy = __policy::__create::<AddClosure<32>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut AddClosure<32>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<AddClosure<32>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_subtract_closure_2(this: *mut Self, __f: *mut SubtractClosure<32>) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const SubtractClosure<32>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_subtract_closure_f32);
        (*this).__policy = __policy::__create::<SubtractClosure<32>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut SubtractClosure<32>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<SubtractClosure<32>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_multiply_closure_2(this: *mut Self, __f: *mut MultiplyClosure<32>) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MultiplyClosure<32>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_multiply_closure_f32);
        (*this).__policy = __policy::__create::<MultiplyClosure<32>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut MultiplyClosure<32>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<MultiplyClosure<32>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_divide_closure_2(this: *mut Self, __f: *mut DivideClosure<32>) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const DivideClosure<32>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_divide_closure_f32);
        (*this).__policy = __policy::__create::<DivideClosure<32>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut DivideClosure<32>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<DivideClosure<32>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_min_closure_2(this: *mut Self, __f: *mut MinClosure<32>) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MinClosure<32>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_min_closure_f32);
        (*this).__policy = __policy::__create::<MinClosure<32>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut MinClosure<32>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<MinClosure<32>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_max_closure_2(this: *mut Self, __f: *mut MaxClosure<32>) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MaxClosure<32>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_max_closure_f32);
        (*this).__policy = __policy::__create::<MaxClosure<32>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut MaxClosure<32>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<MaxClosure<32>>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_power_closure_2(this: *mut Self, __f: *mut PowerClosure<32>) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const PowerClosure<32>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_power_closure_f32);
        (*this).__policy = __policy::__create::<PowerClosure<32>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut PowerClosure<32>;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<PowerClosure<32>>());
        }
    }

    #[inline]
    pub unsafe fn destroy_33(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*mut ResultDuration, *const __policy_storage, *mut string_view)> {
    pub unsafe fn __call_func_plain_to_temporal_duration_rust_closure_string_view(
        p0: *mut ResultDuration,
        p1: *const __policy_storage,
        p2: *mut string_view,
    ) {
        Self::__call_func_move_2::<ToTemporalDurationRustClosure>(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_to_temporal_duration_rust_closure(
        this: *mut Self,
        __f: *mut ToTemporalDurationRustClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ToTemporalDurationRustClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_to_temporal_duration_rust_closure_string_view);
        (*this).__policy = __policy::__create::<ToTemporalDurationRustClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ToTemporalDurationRustClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ToTemporalDurationRustClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy_136(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*mut ResultDuration, *const __policy_storage, *mut u16string_view)> {
    pub unsafe fn __call_func_plain_to_temporal_duration_rust_closure_u16string_view(
        p0: *mut ResultDuration,
        p1: *const __policy_storage,
        p2: *mut u16string_view,
    ) {
        Self::__call_func_move_2::<ToTemporalDurationRustClosure_2>(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_to_temporal_duration_rust_closure_2(
        this: *mut Self,
        __f: *mut ToTemporalDurationRustClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ToTemporalDurationRustClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_to_temporal_duration_rust_closure_u16string_view);
        (*this).__policy = __policy::__create::<ToTemporalDurationRustClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ToTemporalDurationRustClosure_2;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ToTemporalDurationRustClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn destroy_137(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*mut ResultInstant, *const __policy_storage, *mut string_view)> {
    pub unsafe fn __call_func_plain_to_temporal_instant_closure_string_view(
        p0: *mut ResultInstant,
        p1: *const __policy_storage,
        p2: *mut string_view,
    ) {
        Self::__call_func_move_2::<ToTemporalInstantClosure>(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_to_temporal_instant_closure(this: *mut Self, __f: *mut ToTemporalInstantClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ToTemporalInstantClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_to_temporal_instant_closure_string_view);
        (*this).__policy = __policy::__create::<ToTemporalInstantClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ToTemporalInstantClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ToTemporalInstantClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy_138(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*mut ResultInstant, *const __policy_storage, *mut u16string_view)> {
    pub unsafe fn __call_func_plain_to_temporal_instant_closure_u16string_view(
        p0: *mut ResultInstant,
        p1: *const __policy_storage,
        p2: *mut u16string_view,
    ) {
        Self::__call_func_move_2::<ToTemporalInstantClosure_2>(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_to_temporal_instant_closure_2(this: *mut Self, __f: *mut ToTemporalInstantClosure_2) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ToTemporalInstantClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_to_temporal_instant_closure_u16string_view);
        (*this).__policy = __policy::__create::<ToTemporalInstantClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ToTemporalInstantClosure_2;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ToTemporalInstantClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn destroy_139(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*mut ResultParsedDate, *const __policy_storage, *mut string_view)> {
    pub unsafe fn __call_func_plain_to_temporal_date_closure_string_view(
        p0: *mut ResultParsedDate,
        p1: *const __policy_storage,
        p2: *mut string_view,
    ) {
        Self::__call_func_move_2::<ToTemporalDateClosure>(p0, p1, *p2)
    }

    pub unsafe fn __call_func_plain_to_temporal_year_month_closure_string_view(
        p0: *mut ResultParsedDate,
        p1: *const __policy_storage,
        p2: *mut string_view,
    ) {
        Self::__call_func_move_2::<ToTemporalYearMonthClosure>(p0, p1, *p2)
    }

    pub unsafe fn __call_func_plain_to_temporal_month_day_closure_string_view(
        p0: *mut ResultParsedDate,
        p1: *const __policy_storage,
        p2: *mut string_view,
    ) {
        Self::__call_func_move_2::<ToTemporalMonthDayClosure>(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_to_temporal_date_closure(this: *mut Self, __f: *mut ToTemporalDateClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ToTemporalDateClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_to_temporal_date_closure_string_view);
        (*this).__policy = __policy::__create::<ToTemporalDateClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ToTemporalDateClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ToTemporalDateClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_to_temporal_year_month_closure(this: *mut Self, __f: *mut ToTemporalYearMonthClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ToTemporalYearMonthClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_to_temporal_year_month_closure_string_view);
        (*this).__policy = __policy::__create::<ToTemporalYearMonthClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ToTemporalYearMonthClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ToTemporalYearMonthClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_to_temporal_month_day_closure(this: *mut Self, __f: *mut ToTemporalMonthDayClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ToTemporalMonthDayClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_to_temporal_month_day_closure_string_view);
        (*this).__policy = __policy::__create::<ToTemporalMonthDayClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ToTemporalMonthDayClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ToTemporalMonthDayClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy_140(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*mut ResultParsedDate, *const __policy_storage, *mut u16string_view)> {
    pub unsafe fn __call_func_plain_to_temporal_date_closure_u16string_view(
        p0: *mut ResultParsedDate,
        p1: *const __policy_storage,
        p2: *mut u16string_view,
    ) {
        Self::__call_func_move_2::<ToTemporalDateClosure_2>(p0, p1, *p2)
    }

    pub unsafe fn __call_func_plain_to_temporal_year_month_closure_u16string_view(
        p0: *mut ResultParsedDate,
        p1: *const __policy_storage,
        p2: *mut u16string_view,
    ) {
        Self::__call_func_move_2::<ToTemporalYearMonthClosure_2>(p0, p1, *p2)
    }

    pub unsafe fn __call_func_plain_to_temporal_month_day_closure_u16string_view(
        p0: *mut ResultParsedDate,
        p1: *const __policy_storage,
        p2: *mut u16string_view,
    ) {
        Self::__call_func_move_2::<ToTemporalMonthDayClosure_2>(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_to_temporal_date_closure_2(this: *mut Self, __f: *mut ToTemporalDateClosure_2) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ToTemporalDateClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_to_temporal_date_closure_u16string_view);
        (*this).__policy = __policy::__create::<ToTemporalDateClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ToTemporalDateClosure_2;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ToTemporalDateClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_to_temporal_year_month_closure_2(
        this: *mut Self,
        __f: *mut ToTemporalYearMonthClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ToTemporalYearMonthClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_to_temporal_year_month_closure_u16string_view);
        (*this).__policy = __policy::__create::<ToTemporalYearMonthClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ToTemporalYearMonthClosure_2;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ToTemporalYearMonthClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_to_temporal_month_day_closure_2(
        this: *mut Self,
        __f: *mut ToTemporalMonthDayClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ToTemporalMonthDayClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_to_temporal_month_day_closure_u16string_view);
        (*this).__policy = __policy::__create::<ToTemporalMonthDayClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ToTemporalMonthDayClosure_2;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ToTemporalMonthDayClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn destroy_141(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*mut ResultParsedDateTime, *const __policy_storage, *mut string_view)> {
    pub unsafe fn __call_func_plain_to_temporal_date_time_closure_string_view(
        p0: *mut ResultParsedDateTime,
        p1: *const __policy_storage,
        p2: *mut string_view,
    ) {
        Self::__call_func_move_2::<ToTemporalDateTimeClosure>(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_to_temporal_date_time_closure(this: *mut Self, __f: *mut ToTemporalDateTimeClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ToTemporalDateTimeClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_to_temporal_date_time_closure_string_view);
        (*this).__policy = __policy::__create::<ToTemporalDateTimeClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ToTemporalDateTimeClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ToTemporalDateTimeClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy_142(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*mut ResultParsedDateTime, *const __policy_storage, *mut u16string_view)> {
    pub unsafe fn __call_func_plain_to_temporal_date_time_closure_u16string_view(
        p0: *mut ResultParsedDateTime,
        p1: *const __policy_storage,
        p2: *mut u16string_view,
    ) {
        Self::__call_func_move_2::<ToTemporalDateTimeClosure_2>(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_to_temporal_date_time_closure_2(
        this: *mut Self,
        __f: *mut ToTemporalDateTimeClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ToTemporalDateTimeClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_to_temporal_date_time_closure_u16string_view);
        (*this).__policy = __policy::__create::<ToTemporalDateTimeClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ToTemporalDateTimeClosure_2;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ToTemporalDateTimeClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn destroy_143(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*mut ResultParsedZonedDateTime, *const __policy_storage, *mut string_view)> {
    pub unsafe fn __call_func_plain_to_temporal_zoned_date_time_closure_string_view(
        p0: *mut ResultParsedZonedDateTime,
        p1: *const __policy_storage,
        p2: *mut string_view,
    ) {
        Self::__call_func_move_2::<ToTemporalZonedDateTimeClosure>(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_to_temporal_zoned_date_time_closure(
        this: *mut Self,
        __f: *mut ToTemporalZonedDateTimeClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ToTemporalZonedDateTimeClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_to_temporal_zoned_date_time_closure_string_view);
        (*this).__policy = __policy::__create::<ToTemporalZonedDateTimeClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ToTemporalZonedDateTimeClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ToTemporalZonedDateTimeClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy_144(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*mut ResultParsedZonedDateTime, *const __policy_storage, *mut u16string_view)> {
    pub unsafe fn __call_func_plain_to_temporal_zoned_date_time_closure_u16string_view(
        p0: *mut ResultParsedZonedDateTime,
        p1: *const __policy_storage,
        p2: *mut u16string_view,
    ) {
        Self::__call_func_move_2::<ToTemporalZonedDateTimeClosure_2>(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_to_temporal_zoned_date_time_closure_2(
        this: *mut Self,
        __f: *mut ToTemporalZonedDateTimeClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ToTemporalZonedDateTimeClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_to_temporal_zoned_date_time_closure_u16string_view);
        (*this).__policy = __policy::__create::<ToTemporalZonedDateTimeClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ToTemporalZonedDateTimeClosure_2;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ToTemporalZonedDateTimeClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn destroy_145(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*mut ResultPlainTime, *const __policy_storage, *mut string_view)> {
    pub unsafe fn __call_func_plain_to_temporal_time_closure_string_view(
        p0: *mut ResultPlainTime,
        p1: *const __policy_storage,
        p2: *mut string_view,
    ) {
        Self::__call_func_move_2::<ToTemporalTimeClosure>(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_to_temporal_time_closure(this: *mut Self, __f: *mut ToTemporalTimeClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ToTemporalTimeClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_to_temporal_time_closure_string_view);
        (*this).__policy = __policy::__create::<ToTemporalTimeClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ToTemporalTimeClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ToTemporalTimeClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy_146(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*mut ResultPlainTime, *const __policy_storage, *mut u16string_view)> {
    pub unsafe fn __call_func_plain_to_temporal_time_closure_u16string_view(
        p0: *mut ResultPlainTime,
        p1: *const __policy_storage,
        p2: *mut u16string_view,
    ) {
        Self::__call_func_move_2::<ToTemporalTimeClosure_2>(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_to_temporal_time_closure_2(this: *mut Self, __f: *mut ToTemporalTimeClosure_2) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ToTemporalTimeClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_to_temporal_time_closure_u16string_view);
        (*this).__policy = __policy::__create::<ToTemporalTimeClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ToTemporalTimeClosure_2;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ToTemporalTimeClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn destroy_147(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_72 {
    pub unsafe fn __call_func_plain_get_temporal_relative_to_option_handle_undefined_closure_string_view(
        p0: *mut result<OwnedRelativeTo, TemporalError>,
        p1: *const __policy_storage,
        p2: *mut string_view,
    ) {
        Self::__call_func_move_2::<GetTemporalRelativeToOptionHandleUndefinedClosure>(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_get_temporal_relative_to_option_handle_undefined_closure(
        this: *mut Self,
        __f: *mut GetTemporalRelativeToOptionHandleUndefinedClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GetTemporalRelativeToOptionHandleUndefinedClosure>(__f) {
            return;
        }
        (*this).__func =
            Some(Self::__call_func_plain_get_temporal_relative_to_option_handle_undefined_closure_string_view);
        (*this).__policy = __policy::__create::<GetTemporalRelativeToOptionHandleUndefinedClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut GetTemporalRelativeToOptionHandleUndefinedClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<GetTemporalRelativeToOptionHandleUndefinedClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy_148(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_73 {
    pub unsafe fn __call_func_plain_get_temporal_relative_to_option_handle_undefined_closure_u16string_view(
        p0: *mut result<OwnedRelativeTo, TemporalError>,
        p1: *const __policy_storage,
        p2: *mut u16string_view,
    ) {
        Self::__call_func_move_2::<GetTemporalRelativeToOptionHandleUndefinedClosure_2>(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn construct_from_get_temporal_relative_to_option_handle_undefined_closure_2(
        this: *mut Self,
        __f: *mut GetTemporalRelativeToOptionHandleUndefinedClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GetTemporalRelativeToOptionHandleUndefinedClosure_2>(__f) {
            return;
        }
        (*this).__func =
            Some(Self::__call_func_plain_get_temporal_relative_to_option_handle_undefined_closure_u16string_view);
        (*this).__policy = __policy::__create::<GetTemporalRelativeToOptionHandleUndefinedClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut GetTemporalRelativeToOptionHandleUndefinedClosure_2;
        } else {
            *(*this).__buf.__large() =
                rt::operator_new(size_of::<GetTemporalRelativeToOptionHandleUndefinedClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn destroy_149(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> Handle<Object>> {
    #[inline]
    pub unsafe fn __call_func_compute_accessor_descriptor_access_info_closure(
        __buf: *const __policy_storage,
    ) -> Handle<Object> {
        let func = *(*__buf).__large() as *mut ComputeAccessorDescriptorAccessInfoClosure;
        __invoke_r::<
            *mut ComputeAccessorDescriptorAccessInfoClosure,
            Handle<Object>,
            ComputeAccessorDescriptorAccessInfoClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_compute_dictionary_proto_access_info_closure(
        __buf: *const __policy_storage,
    ) -> Handle<Object> {
        let func = *(*__buf).__large() as *mut ComputeDictionaryProtoAccessInfoClosure;
        __invoke_r::<
            *mut ComputeDictionaryProtoAccessInfoClosure,
            Handle<Object>,
            ComputeDictionaryProtoAccessInfoClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn construct_from_compute_accessor_descriptor_access_info_closure(
        this: *mut Self,
        __f: *mut ComputeAccessorDescriptorAccessInfoClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ComputeAccessorDescriptorAccessInfoClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_compute_accessor_descriptor_access_info_closure);
        (*this).__policy = __policy::__create::<ComputeAccessorDescriptorAccessInfoClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ComputeAccessorDescriptorAccessInfoClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ComputeAccessorDescriptorAccessInfoClosure>())
                    as *mut ComputeAccessorDescriptorAccessInfoClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_compute_dictionary_proto_access_info_closure(
        this: *mut Self,
        __f: *mut ComputeDictionaryProtoAccessInfoClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ComputeDictionaryProtoAccessInfoClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_compute_dictionary_proto_access_info_closure);
        (*this).__policy = __policy::__create::<ComputeDictionaryProtoAccessInfoClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ComputeDictionaryProtoAccessInfoClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ComputeDictionaryProtoAccessInfoClosure>())
                    as *mut ComputeDictionaryProtoAccessInfoClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_163(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_81 {
    #[inline]
    pub unsafe fn __call_func_fn_isolate(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_2: *const FormattedValue,
    ) -> MaybeDirectHandle<JSArray> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<JSArray>>;
        __invoke_r_move::<
            Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<JSArray>>,
            *mut Isolate,
            *const FormattedValue,
            MaybeDirectHandle<JSArray>,
            *mut Isolate,
            *const FormattedValue,
        >(*func, __args, __args_2)
    }

    #[inline]
    pub unsafe fn construct_from_fn_8(
        this: *mut Self,
        __f: Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<JSArray>>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null_fn_2::<*mut Isolate, *const FormattedValue, MaybeDirectHandle<JSArray>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_fn_isolate);
        (*this).__policy = __policy::__create::<
            Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<JSArray>>,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<JSArray>>,
                __f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<JSArray>>,
                >())
                    as *mut Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<JSArray>>,
                __f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_167(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_82 {
    #[inline]
    pub unsafe fn __call_func_fn_isolate_2(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_2: *const FormattedValue,
    ) -> MaybeDirectHandle<String> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<String>>;
        __invoke_r_move::<
            Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<String>>,
            *mut Isolate,
            *const FormattedValue,
            MaybeDirectHandle<String>,
            *mut Isolate,
            *const FormattedValue,
        >(*func, __args, __args_2)
    }

    #[inline]
    pub unsafe fn construct_from_fn_9(
        this: *mut Self,
        __f: Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<String>>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null_fn_2::<*mut Isolate, *const FormattedValue, MaybeDirectHandle<String>>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_fn_isolate_2);
        (*this).__policy =
            __policy::__create::<Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<String>>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<String>>,
                __f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<String>>,
                >())
                    as *mut Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<String>>,
                __f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_168(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, i32) -> TaggedSmi> {
    #[inline]
    pub unsafe fn __call_func_read_closure(__buf: *const __policy_storage, __args: i32) -> TaggedSmi {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut DeoptimizationLiteralReadClosure;
        __invoke_r_2::<*mut DeoptimizationLiteralReadClosure, i32, TaggedSmi, DeoptimizationLiteralReadClosure, i32, 0>(
            func, __args,
        )
    }

    #[inline]
    pub unsafe fn construct_from_read_closure(this: *mut Self, __f: *mut DeoptimizationLiteralReadClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const DeoptimizationLiteralReadClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_read_closure);
        (*this).__policy = __policy::__create::<DeoptimizationLiteralReadClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut DeoptimizationLiteralReadClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<DeoptimizationLiteralReadClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy_206(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Zone) -> *mut CallDescriptor> {
    #[inline]
    pub unsafe fn __call_func_new_cs_linkage_code_stub_builtin_compilation_job_closure(
        __buf: *const __policy_storage,
        __args: *mut Zone,
    ) -> *mut CallDescriptor {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut NewCSLinkageCodeStubBuiltinCompilationJobClosure;
        __invoke_r_2::<
            *mut NewCSLinkageCodeStubBuiltinCompilationJobClosure,
            *mut Zone,
            *mut CallDescriptor,
            NewCSLinkageCodeStubBuiltinCompilationJobClosure,
            *mut Zone,
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_new_js_linkage_code_stub_builtin_compilation_job_closure(
        __buf: *const __policy_storage,
        __args: *mut Zone,
    ) -> *mut CallDescriptor {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut NewJSLinkageCodeStubBuiltinCompilationJobClosure;
        __invoke_r_2::<
            *mut NewJSLinkageCodeStubBuiltinCompilationJobClosure,
            *mut Zone,
            *mut CallDescriptor,
            NewJSLinkageCodeStubBuiltinCompilationJobClosure,
            *mut Zone,
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_new_bytecode_handler_compilation_job_closure(
        __buf: *const __policy_storage,
        __args: *mut Zone,
    ) -> *mut CallDescriptor {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut NewBytecodeHandlerCompilationJobClosure;
        __invoke_r_2::<
            *mut NewBytecodeHandlerCompilationJobClosure,
            *mut Zone,
            *mut CallDescriptor,
            NewBytecodeHandlerCompilationJobClosure,
            *mut Zone,
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_new_bytecode_handler_compilation_job_tsa_closure(
        __buf: *const __policy_storage,
        __args: *mut Zone,
    ) -> *mut CallDescriptor {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut NewBytecodeHandlerCompilationJobTSAClosure;
        __invoke_r_2::<
            *mut NewBytecodeHandlerCompilationJobTSAClosure,
            *mut Zone,
            *mut CallDescriptor,
            NewBytecodeHandlerCompilationJobTSAClosure,
            *mut Zone,
            0,
        >(func, __args)
    }

    #[inline]
    pub unsafe fn construct_from_new_cs_linkage_code_stub_builtin_compilation_job_closure(
        this: *mut Self,
        __f: *mut NewCSLinkageCodeStubBuiltinCompilationJobClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const NewCSLinkageCodeStubBuiltinCompilationJobClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_new_cs_linkage_code_stub_builtin_compilation_job_closure);
        (*this).__policy = __policy::__create::<NewCSLinkageCodeStubBuiltinCompilationJobClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut NewCSLinkageCodeStubBuiltinCompilationJobClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<NewCSLinkageCodeStubBuiltinCompilationJobClosure>())
                    as *mut NewCSLinkageCodeStubBuiltinCompilationJobClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_new_js_linkage_code_stub_builtin_compilation_job_closure(
        this: *mut Self,
        __f: *mut NewJSLinkageCodeStubBuiltinCompilationJobClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const NewJSLinkageCodeStubBuiltinCompilationJobClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_new_js_linkage_code_stub_builtin_compilation_job_closure);
        (*this).__policy = __policy::__create::<NewJSLinkageCodeStubBuiltinCompilationJobClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut NewJSLinkageCodeStubBuiltinCompilationJobClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<NewJSLinkageCodeStubBuiltinCompilationJobClosure>())
                    as *mut NewJSLinkageCodeStubBuiltinCompilationJobClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_new_bytecode_handler_compilation_job_closure(
        this: *mut Self,
        __f: *mut NewBytecodeHandlerCompilationJobClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const NewBytecodeHandlerCompilationJobClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_new_bytecode_handler_compilation_job_closure);
        (*this).__policy = __policy::__create::<NewBytecodeHandlerCompilationJobClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut NewBytecodeHandlerCompilationJobClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<NewBytecodeHandlerCompilationJobClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_new_bytecode_handler_compilation_job_tsa_closure(
        this: *mut Self,
        __f: *mut NewBytecodeHandlerCompilationJobTSAClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const NewBytecodeHandlerCompilationJobTSAClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_new_bytecode_handler_compilation_job_tsa_closure);
        (*this).__policy = __policy::__create::<NewBytecodeHandlerCompilationJobTSAClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut NewBytecodeHandlerCompilationJobTSAClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<NewBytecodeHandlerCompilationJobTSAClosure>());
        }
    }

    #[inline]
    pub unsafe fn new_copy_130(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_207(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut OpIndex) -> Type> {
    pub unsafe fn __call_func_plain_refine_types_after_branch_closure(
        p0: *const __policy_storage,
        p1: *mut OpIndex,
    ) -> Type {
        Self::__call_func::<OpIndex, TypeInferenceAnalysisRefineTypesAfterBranchClosure_2, OpIndex, 0>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_refine_types_after_branch_closure_2(
        p0: *const __policy_storage,
        p1: *mut OpIndex,
    ) -> Type {
        Self::__call_func::<
            OpIndex,
            TypeInferenceReducerRefineTypesAfterBranchClosure_2<AssemblerOpInterfaceAssertTypesReducer>,
            OpIndex,
            0,
        >(p0, *p1)
    }

    pub unsafe fn __call_func_plain_refine_types_after_branch_closure_3(
        p0: *const __policy_storage,
        p1: *mut OpIndex,
    ) -> Type {
        Self::__call_func::<
            OpIndex,
            TypeInferenceReducerRefineTypesAfterBranchClosure_2<
                EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
            >,
            OpIndex,
            0,
        >(p0, *p1)
    }

    #[inline]
    pub unsafe fn construct_from_refine_types_after_branch_closure(
        this: *mut Self,
        __f: *mut TypeInferenceAnalysisRefineTypesAfterBranchClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TypeInferenceAnalysisRefineTypesAfterBranchClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_refine_types_after_branch_closure);
        (*this).__policy = __policy::__create::<TypeInferenceAnalysisRefineTypesAfterBranchClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut TypeInferenceAnalysisRefineTypesAfterBranchClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TypeInferenceAnalysisRefineTypesAfterBranchClosure_2>())
                    as *mut TypeInferenceAnalysisRefineTypesAfterBranchClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_refine_types_after_branch_closure_3(
        this: *mut Self,
        __f: *mut TypeInferenceReducerRefineTypesAfterBranchClosure_2<AssemblerOpInterfaceAssertTypesReducer>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const TypeInferenceReducerRefineTypesAfterBranchClosure_2<AssemblerOpInterfaceAssertTypesReducer>,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_refine_types_after_branch_closure_2);
        (*this).__policy = __policy::__create::<
            TypeInferenceReducerRefineTypesAfterBranchClosure_2<AssemblerOpInterfaceAssertTypesReducer>,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TypeInferenceReducerRefineTypesAfterBranchClosure_2<AssemblerOpInterfaceAssertTypesReducer>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    TypeInferenceReducerRefineTypesAfterBranchClosure_2<AssemblerOpInterfaceAssertTypesReducer>,
                >())
                    as *mut TypeInferenceReducerRefineTypesAfterBranchClosure_2<AssemblerOpInterfaceAssertTypesReducer>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_refine_types_after_branch_closure_2(
        this: *mut Self,
        __f: *mut TypeInferenceReducerRefineTypesAfterBranchClosure_2<
            EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const TypeInferenceReducerRefineTypesAfterBranchClosure_2<
                EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_refine_types_after_branch_closure_3);
        (*this).__policy = __policy::__create::<
            TypeInferenceReducerRefineTypesAfterBranchClosure_2<
                EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
            >,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TypeInferenceReducerRefineTypesAfterBranchClosure_2<
                        EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
                    >,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    TypeInferenceReducerRefineTypesAfterBranchClosure_2<
                        EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
                    >,
                >())
                    as *mut TypeInferenceReducerRefineTypesAfterBranchClosure_2<
                        EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
                    >,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_135(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_212(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> V<Word32>> {
    #[inline]
    pub unsafe fn __call_func_reduce_new_array_closure_2(__buf: *const __policy_storage) -> V<Word32> {
        let func = *(*__buf).__large()
            as *mut ReduceNewArrayClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >;
        __invoke_r::<
            *mut ReduceNewArrayClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
            V<Word32>,
            ReduceNewArrayClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
            List1MachineLoweringReducer,
            WasmLoweringReducer<StringEscapeAnalysisReducer>,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_double_array_min_max_closure_2(__buf: *const __policy_storage) -> V<Word32> {
        let func = *(*__buf).__large()
            as *mut ReduceDoubleArrayMinMaxClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >;
        __invoke_r::<
            *mut ReduceDoubleArrayMinMaxClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
            V<Word32>,
            ReduceDoubleArrayMinMaxClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
            List1MachineLoweringReducer,
            WasmLoweringReducer<StringEscapeAnalysisReducer>,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_create_substring_closure_2(__buf: *const __policy_storage) -> V<Word32> {
        let func = *(*__buf).__large()
            as *mut MachineLoweringReducerCreateSubstringClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >;
        __invoke_r::<
            *mut MachineLoweringReducerCreateSubstringClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
            V<Word32>,
            MachineLoweringReducerCreateSubstringClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
            List1MachineLoweringReducer,
            WasmLoweringReducer<StringEscapeAnalysisReducer>,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_create_substring_closure_4(__buf: *const __policy_storage) -> V<Word32> {
        let func = *(*__buf).__large()
            as *mut MachineLoweringReducerCreateSubstringClosure_2<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >;
        __invoke_r::<
            *mut MachineLoweringReducerCreateSubstringClosure_2<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
            V<Word32>,
            MachineLoweringReducerCreateSubstringClosure_2<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
            List1MachineLoweringReducer,
            WasmLoweringReducer<StringEscapeAnalysisReducer>,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_reduce_string_locale_compare_intl_closure_2(__buf: *const __policy_storage) -> V<Word32> {
        let func = *(*__buf).__large()
            as *mut ReduceStringLocaleCompareIntlClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >;
        __invoke_r::<
            *mut ReduceStringLocaleCompareIntlClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
            V<Word32>,
            ReduceStringLocaleCompareIntlClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
            List1MachineLoweringReducer,
            WasmLoweringReducer<StringEscapeAnalysisReducer>,
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_array_copy_closure(__buf: *const __policy_storage) -> V<Word32> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut TurboshaftGraphBuildingInterfaceArrayCopyClosure;
        __invoke_r::<
            *mut TurboshaftGraphBuildingInterfaceArrayCopyClosure,
            V<Word32>,
            TurboshaftGraphBuildingInterfaceArrayCopyClosure,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_array_copy_closure_2(__buf: *const __policy_storage) -> V<Word32> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut TurboshaftGraphBuildingInterfaceArrayCopyClosure_2;
        __invoke_r::<
            *mut TurboshaftGraphBuildingInterfaceArrayCopyClosure_2,
            V<Word32>,
            TurboshaftGraphBuildingInterfaceArrayCopyClosure_2,
            (),
            (),
        >(func)
    }

    #[inline]
    pub unsafe fn __call_func_array_fill_impl_closure(__buf: *const __policy_storage) -> V<Word32> {
        let func = *(*__buf).__large() as *mut ArrayFillImplClosure;
        __invoke_r::<*mut ArrayFillImplClosure, V<Word32>, ArrayFillImplClosure, (), ()>(func)
    }

    #[inline]
    pub unsafe fn construct_from_reduce_new_array_closure_2(
        this: *mut Self,
        __f: *mut ReduceNewArrayClosure<
            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const ReduceNewArrayClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_new_array_closure_2);
        (*this).__policy = __policy::__create::<
            ReduceNewArrayClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ReduceNewArrayClosure<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    ReduceNewArrayClosure<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                >())
                    as *mut ReduceNewArrayClosure<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_double_array_min_max_closure_2(
        this: *mut Self,
        __f: *mut ReduceDoubleArrayMinMaxClosure<
            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const ReduceDoubleArrayMinMaxClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_double_array_min_max_closure_2);
        (*this).__policy = __policy::__create::<
            ReduceDoubleArrayMinMaxClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ReduceDoubleArrayMinMaxClosure<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    ReduceDoubleArrayMinMaxClosure<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                >())
                    as *mut ReduceDoubleArrayMinMaxClosure<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_create_substring_closure_2(
        this: *mut Self,
        __f: *mut MachineLoweringReducerCreateSubstringClosure<
            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const MachineLoweringReducerCreateSubstringClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_create_substring_closure_2);
        (*this).__policy = __policy::__create::<
            MachineLoweringReducerCreateSubstringClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut MachineLoweringReducerCreateSubstringClosure<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    MachineLoweringReducerCreateSubstringClosure<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                >())
                    as *mut MachineLoweringReducerCreateSubstringClosure<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_create_substring_closure_4(
        this: *mut Self,
        __f: *mut MachineLoweringReducerCreateSubstringClosure_2<
            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const MachineLoweringReducerCreateSubstringClosure_2<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_create_substring_closure_4);
        (*this).__policy = __policy::__create::<
            MachineLoweringReducerCreateSubstringClosure_2<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut MachineLoweringReducerCreateSubstringClosure_2<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    MachineLoweringReducerCreateSubstringClosure_2<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                >())
                    as *mut MachineLoweringReducerCreateSubstringClosure_2<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_locale_compare_intl_closure_2(
        this: *mut Self,
        __f: *mut ReduceStringLocaleCompareIntlClosure<
            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const ReduceStringLocaleCompareIntlClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_reduce_string_locale_compare_intl_closure_2);
        (*this).__policy = __policy::__create::<
            ReduceStringLocaleCompareIntlClosure<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut ReduceStringLocaleCompareIntlClosure<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    ReduceStringLocaleCompareIntlClosure<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                >())
                    as *mut ReduceStringLocaleCompareIntlClosure<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_array_copy_closure(
        this: *mut Self,
        __f: *mut TurboshaftGraphBuildingInterfaceArrayCopyClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TurboshaftGraphBuildingInterfaceArrayCopyClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_array_copy_closure);
        (*this).__policy = __policy::__create::<TurboshaftGraphBuildingInterfaceArrayCopyClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut TurboshaftGraphBuildingInterfaceArrayCopyClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TurboshaftGraphBuildingInterfaceArrayCopyClosure>())
                    as *mut TurboshaftGraphBuildingInterfaceArrayCopyClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_array_copy_closure_2(
        this: *mut Self,
        __f: *mut TurboshaftGraphBuildingInterfaceArrayCopyClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TurboshaftGraphBuildingInterfaceArrayCopyClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_array_copy_closure_2);
        (*this).__policy = __policy::__create::<TurboshaftGraphBuildingInterfaceArrayCopyClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut TurboshaftGraphBuildingInterfaceArrayCopyClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TurboshaftGraphBuildingInterfaceArrayCopyClosure_2>())
                    as *mut TurboshaftGraphBuildingInterfaceArrayCopyClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_array_fill_impl_closure(this: *mut Self, __f: *mut ArrayFillImplClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ArrayFillImplClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_array_fill_impl_closure);
        (*this).__policy = __policy::__create::<ArrayFillImplClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ArrayFillImplClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<ArrayFillImplClosure>()) as *mut ArrayFillImplClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_213(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> *mut BasicBlock> {
    #[inline]
    pub unsafe fn __call_func_visit_jump_loop_closure(__buf: *const __policy_storage) -> *mut BasicBlock {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut VisitJumpLoopClosure;
        __invoke_r::<*mut VisitJumpLoopClosure, *mut BasicBlock, VisitJumpLoopClosure, (), ()>(func)
    }

    #[inline]
    pub unsafe fn construct_from_visit_jump_loop_closure(this: *mut Self, __f: *mut VisitJumpLoopClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const VisitJumpLoopClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_visit_jump_loop_closure);
        (*this).__policy = __policy::__create::<VisitJumpLoopClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut VisitJumpLoopClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<VisitJumpLoopClosure>()) as *mut VisitJumpLoopClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_214(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, f64)> {
    #[inline]
    pub unsafe fn __call_func_schedule_idle_task_from_any_thread_closure(__buf: *const __policy_storage, __args: f64) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ScheduleIdleTaskFromAnyThreadClosure;
        __invoke_r_void::<*mut ScheduleIdleTaskFromAnyThreadClosure, f64, ScheduleIdleTaskFromAnyThreadClosure, f64, ()>(
            func, __args,
        );
    }

    #[inline]
    pub unsafe fn construct_from_schedule_idle_task_from_any_thread_closure(
        this: *mut Self,
        __f: *mut ScheduleIdleTaskFromAnyThreadClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ScheduleIdleTaskFromAnyThreadClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_schedule_idle_task_from_any_thread_closure);
        (*this).__policy = __policy::__create::<ScheduleIdleTaskFromAnyThreadClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ScheduleIdleTaskFromAnyThreadClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ScheduleIdleTaskFromAnyThreadClosure>())
                    as *mut ScheduleIdleTaskFromAnyThreadClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_move_107(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_229(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut ParallelItem, *mut JobDelegate)> {
    #[inline]
    pub unsafe fn __call_func_clear_non_live_references_closure(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_2: *mut JobDelegate,
    ) {
        let func = *(*__buf).__large() as *mut MarkCompactCollectorClearNonLiveReferencesClosure;
        __invoke_r_void_5::<MarkCompactCollectorClearNonLiveReferencesClosure, *mut ParallelItem, *mut JobDelegate>(
            func, __args, __args_2,
        );
    }

    #[inline]
    pub unsafe fn __call_func_clear_non_live_references_closure_2(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_2: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollectorClearNonLiveReferencesClosure_2;
        __invoke_r_void_5::<MarkCompactCollectorClearNonLiveReferencesClosure_2, *mut ParallelItem, *mut JobDelegate>(
            func, __args, __args_2,
        );
    }

    #[inline]
    pub unsafe fn __call_func_clear_non_live_references_closure_3(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_2: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollectorClearNonLiveReferencesClosure_16;
        __invoke_r_void_5::<MarkCompactCollectorClearNonLiveReferencesClosure_16, *mut ParallelItem, *mut JobDelegate>(
            func, __args, __args_2,
        );
    }

    #[inline]
    pub unsafe fn __call_func_clear_non_live_references_closure_4(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_2: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollectorClearNonLiveReferencesClosure_3;
        __invoke_r_void_5::<MarkCompactCollectorClearNonLiveReferencesClosure_3, *mut ParallelItem, *mut JobDelegate>(
            func, __args, __args_2,
        );
    }

    #[inline]
    pub unsafe fn __call_func_clear_non_live_references_closure_5(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_2: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollectorClearNonLiveReferencesClosure_4;
        __invoke_r_void_5::<MarkCompactCollectorClearNonLiveReferencesClosure_4, *mut ParallelItem, *mut JobDelegate>(
            func, __args, __args_2,
        );
    }

    #[inline]
    pub unsafe fn __call_func_clear_non_live_references_closure_6(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_2: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollectorClearNonLiveReferencesClosure_17;
        __invoke_r_void_5::<MarkCompactCollectorClearNonLiveReferencesClosure_17, *mut ParallelItem, *mut JobDelegate>(
            func, __args, __args_2,
        );
    }

    #[inline]
    pub unsafe fn __call_func_clear_non_live_references_closure_7(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_2: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollectorClearNonLiveReferencesClosure_5;
        __invoke_r_void_5::<MarkCompactCollectorClearNonLiveReferencesClosure_5, *mut ParallelItem, *mut JobDelegate>(
            func, __args, __args_2,
        );
    }

    #[inline]
    pub unsafe fn __call_func_clear_non_live_references_closure_8(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_2: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollectorClearNonLiveReferencesClosure_6;
        __invoke_r_void_5::<MarkCompactCollectorClearNonLiveReferencesClosure_6, *mut ParallelItem, *mut JobDelegate>(
            func, __args, __args_2,
        );
    }

    #[inline]
    pub unsafe fn __call_func_clear_non_live_references_closure_9(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_2: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollectorClearNonLiveReferencesClosure_7;
        __invoke_r_void_5::<MarkCompactCollectorClearNonLiveReferencesClosure_7, *mut ParallelItem, *mut JobDelegate>(
            func, __args, __args_2,
        );
    }

    #[inline]
    pub unsafe fn __call_func_clear_non_live_references_closure_10(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_2: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollectorClearNonLiveReferencesClosure_8;
        __invoke_r_void_5::<MarkCompactCollectorClearNonLiveReferencesClosure_8, *mut ParallelItem, *mut JobDelegate>(
            func, __args, __args_2,
        );
    }

    #[inline]
    pub unsafe fn __call_func_clear_non_live_references_closure_11(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_2: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollectorClearNonLiveReferencesClosure_9;
        __invoke_r_void_5::<MarkCompactCollectorClearNonLiveReferencesClosure_9, *mut ParallelItem, *mut JobDelegate>(
            func, __args, __args_2,
        );
    }

    #[inline]
    pub unsafe fn __call_func_clear_non_live_references_closure_12(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_2: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollectorClearNonLiveReferencesClosure_10;
        __invoke_r_void_5::<MarkCompactCollectorClearNonLiveReferencesClosure_10, *mut ParallelItem, *mut JobDelegate>(
            func, __args, __args_2,
        );
    }

    #[inline]
    pub unsafe fn __call_func_clear_non_live_references_closure_13(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_2: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollectorClearNonLiveReferencesClosure_11;
        __invoke_r_void_5::<MarkCompactCollectorClearNonLiveReferencesClosure_11, *mut ParallelItem, *mut JobDelegate>(
            func, __args, __args_2,
        );
    }

    #[inline]
    pub unsafe fn __call_func_clear_non_live_references_closure_14(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_2: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollectorClearNonLiveReferencesClosure_12;
        __invoke_r_void_5::<MarkCompactCollectorClearNonLiveReferencesClosure_12, *mut ParallelItem, *mut JobDelegate>(
            func, __args, __args_2,
        );
    }

    #[inline]
    pub unsafe fn __call_func_clear_non_live_references_closure_15(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_2: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollectorClearNonLiveReferencesClosure_13;
        __invoke_r_void_5::<MarkCompactCollectorClearNonLiveReferencesClosure_13, *mut ParallelItem, *mut JobDelegate>(
            func, __args, __args_2,
        );
    }

    #[inline]
    pub unsafe fn __call_func_clear_non_live_references_closure_16(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_2: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollectorClearNonLiveReferencesClosure_14;
        __invoke_r_void_5::<MarkCompactCollectorClearNonLiveReferencesClosure_14, *mut ParallelItem, *mut JobDelegate>(
            func, __args, __args_2,
        );
    }

    #[inline]
    pub unsafe fn __call_func_clear_non_live_references_closure_17(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_2: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollectorClearNonLiveReferencesClosure_15;
        __invoke_r_void_5::<MarkCompactCollectorClearNonLiveReferencesClosure_15, *mut ParallelItem, *mut JobDelegate>(
            func, __args, __args_2,
        );
    }

    #[inline]
    pub unsafe fn construct_from_clear_non_live_references_closure(
        this: *mut Self,
        __f: *mut MarkCompactCollectorClearNonLiveReferencesClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MarkCompactCollectorClearNonLiveReferencesClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_clear_non_live_references_closure);
        (*this).__policy = __policy::__create::<MarkCompactCollectorClearNonLiveReferencesClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut MarkCompactCollectorClearNonLiveReferencesClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollectorClearNonLiveReferencesClosure>())
                    as *mut MarkCompactCollectorClearNonLiveReferencesClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_clear_non_live_references_closure_2(
        this: *mut Self,
        __f: *mut MarkCompactCollectorClearNonLiveReferencesClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MarkCompactCollectorClearNonLiveReferencesClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_clear_non_live_references_closure_2);
        (*this).__policy = __policy::__create::<MarkCompactCollectorClearNonLiveReferencesClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut MarkCompactCollectorClearNonLiveReferencesClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollectorClearNonLiveReferencesClosure_2>())
                    as *mut MarkCompactCollectorClearNonLiveReferencesClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_clear_non_live_references_closure_3(
        this: *mut Self,
        __f: *mut MarkCompactCollectorClearNonLiveReferencesClosure_16,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MarkCompactCollectorClearNonLiveReferencesClosure_16>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_clear_non_live_references_closure_3);
        (*this).__policy = __policy::__create::<MarkCompactCollectorClearNonLiveReferencesClosure_16>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut MarkCompactCollectorClearNonLiveReferencesClosure_16,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollectorClearNonLiveReferencesClosure_16>())
                    as *mut MarkCompactCollectorClearNonLiveReferencesClosure_16,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_clear_non_live_references_closure_4(
        this: *mut Self,
        __f: *mut MarkCompactCollectorClearNonLiveReferencesClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MarkCompactCollectorClearNonLiveReferencesClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_clear_non_live_references_closure_4);
        (*this).__policy = __policy::__create::<MarkCompactCollectorClearNonLiveReferencesClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut MarkCompactCollectorClearNonLiveReferencesClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollectorClearNonLiveReferencesClosure_3>())
                    as *mut MarkCompactCollectorClearNonLiveReferencesClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_clear_non_live_references_closure_5(
        this: *mut Self,
        __f: *mut MarkCompactCollectorClearNonLiveReferencesClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MarkCompactCollectorClearNonLiveReferencesClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_clear_non_live_references_closure_5);
        (*this).__policy = __policy::__create::<MarkCompactCollectorClearNonLiveReferencesClosure_4>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut MarkCompactCollectorClearNonLiveReferencesClosure_4,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollectorClearNonLiveReferencesClosure_4>())
                    as *mut MarkCompactCollectorClearNonLiveReferencesClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_clear_non_live_references_closure_6(
        this: *mut Self,
        __f: *mut MarkCompactCollectorClearNonLiveReferencesClosure_17,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MarkCompactCollectorClearNonLiveReferencesClosure_17>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_clear_non_live_references_closure_6);
        (*this).__policy = __policy::__create::<MarkCompactCollectorClearNonLiveReferencesClosure_17>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut MarkCompactCollectorClearNonLiveReferencesClosure_17,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollectorClearNonLiveReferencesClosure_17>())
                    as *mut MarkCompactCollectorClearNonLiveReferencesClosure_17,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_clear_non_live_references_closure_7(
        this: *mut Self,
        __f: *mut MarkCompactCollectorClearNonLiveReferencesClosure_5,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MarkCompactCollectorClearNonLiveReferencesClosure_5>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_clear_non_live_references_closure_7);
        (*this).__policy = __policy::__create::<MarkCompactCollectorClearNonLiveReferencesClosure_5>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut MarkCompactCollectorClearNonLiveReferencesClosure_5,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollectorClearNonLiveReferencesClosure_5>())
                    as *mut MarkCompactCollectorClearNonLiveReferencesClosure_5,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_clear_non_live_references_closure_8(
        this: *mut Self,
        __f: *mut MarkCompactCollectorClearNonLiveReferencesClosure_6,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MarkCompactCollectorClearNonLiveReferencesClosure_6>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_clear_non_live_references_closure_8);
        (*this).__policy = __policy::__create::<MarkCompactCollectorClearNonLiveReferencesClosure_6>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut MarkCompactCollectorClearNonLiveReferencesClosure_6,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollectorClearNonLiveReferencesClosure_6>())
                    as *mut MarkCompactCollectorClearNonLiveReferencesClosure_6,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_clear_non_live_references_closure_9(
        this: *mut Self,
        __f: *mut MarkCompactCollectorClearNonLiveReferencesClosure_7,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MarkCompactCollectorClearNonLiveReferencesClosure_7>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_clear_non_live_references_closure_9);
        (*this).__policy = __policy::__create::<MarkCompactCollectorClearNonLiveReferencesClosure_7>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut MarkCompactCollectorClearNonLiveReferencesClosure_7,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollectorClearNonLiveReferencesClosure_7>())
                    as *mut MarkCompactCollectorClearNonLiveReferencesClosure_7,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_clear_non_live_references_closure_10(
        this: *mut Self,
        __f: *mut MarkCompactCollectorClearNonLiveReferencesClosure_8,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MarkCompactCollectorClearNonLiveReferencesClosure_8>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_clear_non_live_references_closure_10);
        (*this).__policy = __policy::__create::<MarkCompactCollectorClearNonLiveReferencesClosure_8>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut MarkCompactCollectorClearNonLiveReferencesClosure_8,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollectorClearNonLiveReferencesClosure_8>())
                    as *mut MarkCompactCollectorClearNonLiveReferencesClosure_8,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_clear_non_live_references_closure_11(
        this: *mut Self,
        __f: *mut MarkCompactCollectorClearNonLiveReferencesClosure_9,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MarkCompactCollectorClearNonLiveReferencesClosure_9>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_clear_non_live_references_closure_11);
        (*this).__policy = __policy::__create::<MarkCompactCollectorClearNonLiveReferencesClosure_9>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut MarkCompactCollectorClearNonLiveReferencesClosure_9,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollectorClearNonLiveReferencesClosure_9>())
                    as *mut MarkCompactCollectorClearNonLiveReferencesClosure_9,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_clear_non_live_references_closure_12(
        this: *mut Self,
        __f: *mut MarkCompactCollectorClearNonLiveReferencesClosure_10,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MarkCompactCollectorClearNonLiveReferencesClosure_10>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_clear_non_live_references_closure_12);
        (*this).__policy = __policy::__create::<MarkCompactCollectorClearNonLiveReferencesClosure_10>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut MarkCompactCollectorClearNonLiveReferencesClosure_10,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollectorClearNonLiveReferencesClosure_10>())
                    as *mut MarkCompactCollectorClearNonLiveReferencesClosure_10,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_clear_non_live_references_closure_13(
        this: *mut Self,
        __f: *mut MarkCompactCollectorClearNonLiveReferencesClosure_11,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MarkCompactCollectorClearNonLiveReferencesClosure_11>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_clear_non_live_references_closure_13);
        (*this).__policy = __policy::__create::<MarkCompactCollectorClearNonLiveReferencesClosure_11>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut MarkCompactCollectorClearNonLiveReferencesClosure_11,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollectorClearNonLiveReferencesClosure_11>())
                    as *mut MarkCompactCollectorClearNonLiveReferencesClosure_11,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_clear_non_live_references_closure_14(
        this: *mut Self,
        __f: *mut MarkCompactCollectorClearNonLiveReferencesClosure_12,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MarkCompactCollectorClearNonLiveReferencesClosure_12>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_clear_non_live_references_closure_14);
        (*this).__policy = __policy::__create::<MarkCompactCollectorClearNonLiveReferencesClosure_12>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut MarkCompactCollectorClearNonLiveReferencesClosure_12,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollectorClearNonLiveReferencesClosure_12>())
                    as *mut MarkCompactCollectorClearNonLiveReferencesClosure_12,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_clear_non_live_references_closure_15(
        this: *mut Self,
        __f: *mut MarkCompactCollectorClearNonLiveReferencesClosure_13,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MarkCompactCollectorClearNonLiveReferencesClosure_13>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_clear_non_live_references_closure_15);
        (*this).__policy = __policy::__create::<MarkCompactCollectorClearNonLiveReferencesClosure_13>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut MarkCompactCollectorClearNonLiveReferencesClosure_13,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollectorClearNonLiveReferencesClosure_13>())
                    as *mut MarkCompactCollectorClearNonLiveReferencesClosure_13,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_clear_non_live_references_closure_16(
        this: *mut Self,
        __f: *mut MarkCompactCollectorClearNonLiveReferencesClosure_14,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MarkCompactCollectorClearNonLiveReferencesClosure_14>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_clear_non_live_references_closure_16);
        (*this).__policy = __policy::__create::<MarkCompactCollectorClearNonLiveReferencesClosure_14>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut MarkCompactCollectorClearNonLiveReferencesClosure_14,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollectorClearNonLiveReferencesClosure_14>())
                    as *mut MarkCompactCollectorClearNonLiveReferencesClosure_14,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_clear_non_live_references_closure_17(
        this: *mut Self,
        __f: *mut MarkCompactCollectorClearNonLiveReferencesClosure_15,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MarkCompactCollectorClearNonLiveReferencesClosure_15>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_clear_non_live_references_closure_17);
        (*this).__policy = __policy::__create::<MarkCompactCollectorClearNonLiveReferencesClosure_15>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut MarkCompactCollectorClearNonLiveReferencesClosure_15,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollectorClearNonLiveReferencesClosure_15>())
                    as *mut MarkCompactCollectorClearNonLiveReferencesClosure_15,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_153(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_111(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_246(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Handle<DebugInfo>)> {
    pub unsafe fn __call_func_plain_clear_all_break_points_closure(
        p0: *const __policy_storage,
        p1: *mut Handle<DebugInfo>,
    ) {
        Self::__call_func_move::<ClearAllBreakPointsClosure>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_remove_all_coverage_infos_closure(
        p0: *const __policy_storage,
        p1: *mut Handle<DebugInfo>,
    ) {
        Self::__call_func_move_4::<RemoveAllCoverageInfosClosure, DirectHandle<DebugInfo>, DebugInfo>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_clear_all_debugger_hints_closure(
        p0: *const __policy_storage,
        p1: *mut Handle<DebugInfo>,
    ) {
        Self::__call_func_move_4::<ClearAllDebuggerHintsClosure, DirectHandle<DebugInfo>, DebugInfo>(p0, *p1)
    }

    #[inline]
    pub unsafe fn construct_from_clear_all_break_points_closure(this: *mut Self, __f: *mut ClearAllBreakPointsClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ClearAllBreakPointsClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_clear_all_break_points_closure);
        (*this).__policy = __policy::__create::<ClearAllBreakPointsClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ClearAllBreakPointsClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ClearAllBreakPointsClosure>()) as *mut ClearAllBreakPointsClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_remove_all_coverage_infos_closure(
        this: *mut Self,
        __f: *mut RemoveAllCoverageInfosClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const RemoveAllCoverageInfosClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_remove_all_coverage_infos_closure);
        (*this).__policy = __policy::__create::<RemoveAllCoverageInfosClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut RemoveAllCoverageInfosClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<RemoveAllCoverageInfosClosure>()) as *mut RemoveAllCoverageInfosClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_clear_all_debugger_hints_closure(
        this: *mut Self,
        __f: *mut ClearAllDebuggerHintsClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ClearAllDebuggerHintsClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_clear_all_debugger_hints_closure);
        (*this).__policy = __policy::__create::<ClearAllDebuggerHintsClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ClearAllDebuggerHintsClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ClearAllDebuggerHintsClosure>());
        }
    }

    #[inline]
    pub unsafe fn destroy_252(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Handle<NativeContext>)> {
    pub unsafe fn __call_func_plain_collect_temporary_native_context_tags_closure(
        p0: *const __policy_storage,
        p1: *mut Handle<NativeContext>,
    ) {
        Self::__call_func_move_3::<CollectTemporaryNativeContextTagsClosure, DirectHandle<NativeContext>, NativeContext>(
            p0, *p1,
        )
    }

    #[inline]
    pub unsafe fn construct_from_collect_temporary_native_context_tags_closure(
        this: *mut Self,
        __f: *mut CollectTemporaryNativeContextTagsClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CollectTemporaryNativeContextTagsClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_collect_temporary_native_context_tags_closure);
        (*this).__policy = __policy::__create::<CollectTemporaryNativeContextTagsClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CollectTemporaryNativeContextTagsClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CollectTemporaryNativeContextTagsClosure>())
                    as *mut CollectTemporaryNativeContextTagsClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_155(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_253(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_105 {
    #[inline]
    pub unsafe fn __call_func_fn_heap(
        __buf: *const __policy_storage,
        __args: *mut Heap,
        __args_2: usize,
        __args_3: usize,
        __args_4: bool,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut Option<unsafe fn(*mut Heap, usize, usize, bool)>;
        __invoke_r_void_4::<
            Option<unsafe fn(*mut Heap, usize, usize, bool)>,
            *mut Heap,
            usize,
            usize,
            bool,
            Option<unsafe fn(*mut Heap, usize, usize, bool)>,
        >(*func, __args, __args_2, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn construct_from_fn_10(this: *mut Self, __f: Option<unsafe fn(*mut Heap, usize, usize, bool)>) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_fn_heap);
        (*this).__policy = __policy::__create::<Option<unsafe fn(*mut Heap, usize, usize, bool)>>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut Option<unsafe fn(*mut Heap, usize, usize, bool)>, __f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<Option<unsafe fn(*mut Heap, usize, usize, bool)>>())
                    as *mut Option<unsafe fn(*mut Heap, usize, usize, bool)>,
                __f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_254(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut PromiseHandler)> {
    pub unsafe fn __call_func_plain_on_exception_closure(p0: *const __policy_storage, p1: *mut PromiseHandler) {
        Self::__call_func_3::<PromiseHandler, OnExceptionClosure, PromiseHandler, ()>(p0, *p1)
    }

    #[inline]
    pub unsafe fn construct_from_on_exception_closure(this: *mut Self, __f: *mut OnExceptionClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const OnExceptionClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_on_exception_closure);
        (*this).__policy = __policy::__create::<OnExceptionClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut OnExceptionClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<OnExceptionClosure>()) as *mut OnExceptionClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_256(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Label, u32)> {
    pub unsafe fn __call_func_plain_visit_to_boolean_logical_not_closure(
        p0: *const __policy_storage,
        p1: *mut Label,
        p2: u32,
    ) {
        Self::__call_func_5::<*mut Label, LabelDistance, VisitToBooleanLogicalNotClosure>(
            p0,
            p1,
            LabelDistance::from_raw(p2),
        )
    }

    pub unsafe fn __call_func_plain_visit_logical_not_closure(p0: *const __policy_storage, p1: *mut Label, p2: u32) {
        Self::__call_func_5::<*mut Label, LabelDistance, VisitLogicalNotClosure>(p0, p1, LabelDistance::from_raw(p2))
    }

    pub unsafe fn __call_func_plain_try_emit_inline_smi_compare_closure_5(
        p0: *const __policy_storage,
        p1: *mut Label,
        p2: u32,
    ) {
        Self::__call_func_7::<
            *mut Label,
            LabelDistance,
            TryEmitInlineSmiCompareClosure_2<
                { Operation::Equal as u8 },
                { builtin::Equal_SignedSmall_Baseline },
                { builtin::Equal_Generic_Baseline },
            >,
        >(p0, p1, LabelDistance::from_raw(p2))
    }

    pub unsafe fn __call_func_plain_try_emit_inline_smi_compare_closure_2(
        p0: *const __policy_storage,
        p1: *mut Label,
        p2: u32,
    ) {
        Self::__call_func_5::<
            *mut Label,
            LabelDistance,
            TryEmitInlineSmiCompareClosure<
                { Operation::GreaterThanOrEqual as u8 },
                { builtin::GreaterThanOrEqual_SignedSmall_Baseline },
                { builtin::GreaterThanOrEqual_Generic_Baseline },
            >,
        >(p0, p1, LabelDistance::from_raw(p2))
    }

    pub unsafe fn __call_func_plain_try_emit_inline_smi_compare_closure_6(
        p0: *const __policy_storage,
        p1: *mut Label,
        p2: u32,
    ) {
        Self::__call_func_5::<
            *mut Label,
            LabelDistance,
            TryEmitInlineSmiCompareClosure<
                { Operation::LessThan as u8 },
                { builtin::LessThan_SignedSmall_Baseline },
                { builtin::LessThan_Generic_Baseline },
            >,
        >(p0, p1, LabelDistance::from_raw(p2))
    }

    pub unsafe fn __call_func_plain_try_emit_inline_smi_compare_closure(
        p0: *const __policy_storage,
        p1: *mut Label,
        p2: u32,
    ) {
        Self::__call_func_5::<
            *mut Label,
            LabelDistance,
            TryEmitInlineSmiCompareClosure<
                { Operation::GreaterThan as u8 },
                { builtin::GreaterThan_SignedSmall_Baseline },
                { builtin::GreaterThan_Generic_Baseline },
            >,
        >(p0, p1, LabelDistance::from_raw(p2))
    }

    pub unsafe fn __call_func_plain_try_emit_inline_smi_compare_closure_4(
        p0: *const __policy_storage,
        p1: *mut Label,
        p2: u32,
    ) {
        Self::__call_func_5::<
            *mut Label,
            LabelDistance,
            TryEmitInlineSmiCompareClosure<
                { Operation::LessThanOrEqual as u8 },
                { builtin::LessThanOrEqual_SignedSmall_Baseline },
                { builtin::LessThanOrEqual_Generic_Baseline },
            >,
        >(p0, p1, LabelDistance::from_raw(p2))
    }

    pub unsafe fn __call_func_plain_try_emit_inline_smi_compare_closure_3(
        p0: *const __policy_storage,
        p1: *mut Label,
        p2: u32,
    ) {
        Self::__call_func_7::<
            *mut Label,
            LabelDistance,
            TryEmitInlineSmiCompareClosure_2<
                { Operation::StrictEqual as u8 },
                { builtin::StrictEqual_SignedSmall_Baseline },
                { builtin::StrictEqual_Generic_Baseline },
            >,
        >(p0, p1, LabelDistance::from_raw(p2))
    }

    pub unsafe fn __call_func_plain_visit_test_reference_equal_closure(
        p0: *const __policy_storage,
        p1: *mut Label,
        p2: u32,
    ) {
        Self::__call_func_5::<*mut Label, LabelDistance, VisitTestReferenceEqualClosure>(
            p0,
            p1,
            LabelDistance::from_raw(p2),
        )
    }

    pub unsafe fn __call_func_plain_visit_test_null_closure(p0: *const __policy_storage, p1: *mut Label, p2: u32) {
        Self::__call_func_5::<*mut Label, LabelDistance, VisitTestNullClosure>(p0, p1, LabelDistance::from_raw(p2))
    }

    pub unsafe fn __call_func_plain_visit_test_undefined_closure(p0: *const __policy_storage, p1: *mut Label, p2: u32) {
        Self::__call_func_5::<*mut Label, LabelDistance, VisitTestUndefinedClosure>(p0, p1, LabelDistance::from_raw(p2))
    }

    #[inline]
    pub unsafe fn construct_from_visit_to_boolean_logical_not_closure(
        this: *mut Self,
        __f: *mut VisitToBooleanLogicalNotClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const VisitToBooleanLogicalNotClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_visit_to_boolean_logical_not_closure);
        (*this).__policy = __policy::__create::<VisitToBooleanLogicalNotClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut VisitToBooleanLogicalNotClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<VisitToBooleanLogicalNotClosure>()) as *mut VisitToBooleanLogicalNotClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_visit_logical_not_closure(this: *mut Self, __f: *mut VisitLogicalNotClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const VisitLogicalNotClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_visit_logical_not_closure);
        (*this).__policy = __policy::__create::<VisitLogicalNotClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut VisitLogicalNotClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<VisitLogicalNotClosure>()) as *mut VisitLogicalNotClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_try_emit_inline_smi_compare_closure(
        this: *mut Self,
        __f: *mut TryEmitInlineSmiCompareClosure_2<
            { Operation::Equal as u8 },
            { builtin::Equal_SignedSmall_Baseline },
            { builtin::Equal_Generic_Baseline },
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const TryEmitInlineSmiCompareClosure_2<
                { Operation::Equal as u8 },
                { builtin::Equal_SignedSmall_Baseline },
                { builtin::Equal_Generic_Baseline },
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_try_emit_inline_smi_compare_closure_5);
        (*this).__policy = __policy::__create::<
            TryEmitInlineSmiCompareClosure_2<
                { Operation::Equal as u8 },
                { builtin::Equal_SignedSmall_Baseline },
                { builtin::Equal_Generic_Baseline },
            >,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TryEmitInlineSmiCompareClosure_2<
                        { Operation::Equal as u8 },
                        { builtin::Equal_SignedSmall_Baseline },
                        { builtin::Equal_Generic_Baseline },
                    >,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    TryEmitInlineSmiCompareClosure_2<
                        { Operation::Equal as u8 },
                        { builtin::Equal_SignedSmall_Baseline },
                        { builtin::Equal_Generic_Baseline },
                    >,
                >())
                    as *mut TryEmitInlineSmiCompareClosure_2<
                        { Operation::Equal as u8 },
                        { builtin::Equal_SignedSmall_Baseline },
                        { builtin::Equal_Generic_Baseline },
                    >,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_try_emit_inline_smi_compare_closure_4(
        this: *mut Self,
        __f: *mut TryEmitInlineSmiCompareClosure<
            { Operation::LessThanOrEqual as u8 },
            { builtin::LessThanOrEqual_SignedSmall_Baseline },
            { builtin::LessThanOrEqual_Generic_Baseline },
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const TryEmitInlineSmiCompareClosure<
                { Operation::LessThanOrEqual as u8 },
                { builtin::LessThanOrEqual_SignedSmall_Baseline },
                { builtin::LessThanOrEqual_Generic_Baseline },
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_try_emit_inline_smi_compare_closure_4);
        (*this).__policy = __policy::__create::<
            TryEmitInlineSmiCompareClosure<
                { Operation::LessThanOrEqual as u8 },
                { builtin::LessThanOrEqual_SignedSmall_Baseline },
                { builtin::LessThanOrEqual_Generic_Baseline },
            >,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TryEmitInlineSmiCompareClosure<
                        { Operation::LessThanOrEqual as u8 },
                        { builtin::LessThanOrEqual_SignedSmall_Baseline },
                        { builtin::LessThanOrEqual_Generic_Baseline },
                    >,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    TryEmitInlineSmiCompareClosure<
                        { Operation::LessThanOrEqual as u8 },
                        { builtin::LessThanOrEqual_SignedSmall_Baseline },
                        { builtin::LessThanOrEqual_Generic_Baseline },
                    >,
                >())
                    as *mut TryEmitInlineSmiCompareClosure<
                        { Operation::LessThanOrEqual as u8 },
                        { builtin::LessThanOrEqual_SignedSmall_Baseline },
                        { builtin::LessThanOrEqual_Generic_Baseline },
                    >,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_try_emit_inline_smi_compare_closure_3(
        this: *mut Self,
        __f: *mut TryEmitInlineSmiCompareClosure<
            { Operation::LessThan as u8 },
            { builtin::LessThan_SignedSmall_Baseline },
            { builtin::LessThan_Generic_Baseline },
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const TryEmitInlineSmiCompareClosure<
                { Operation::LessThan as u8 },
                { builtin::LessThan_SignedSmall_Baseline },
                { builtin::LessThan_Generic_Baseline },
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_try_emit_inline_smi_compare_closure_6);
        (*this).__policy = __policy::__create::<
            TryEmitInlineSmiCompareClosure<
                { Operation::LessThan as u8 },
                { builtin::LessThan_SignedSmall_Baseline },
                { builtin::LessThan_Generic_Baseline },
            >,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TryEmitInlineSmiCompareClosure<
                        { Operation::LessThan as u8 },
                        { builtin::LessThan_SignedSmall_Baseline },
                        { builtin::LessThan_Generic_Baseline },
                    >,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    TryEmitInlineSmiCompareClosure<
                        { Operation::LessThan as u8 },
                        { builtin::LessThan_SignedSmall_Baseline },
                        { builtin::LessThan_Generic_Baseline },
                    >,
                >())
                    as *mut TryEmitInlineSmiCompareClosure<
                        { Operation::LessThan as u8 },
                        { builtin::LessThan_SignedSmall_Baseline },
                        { builtin::LessThan_Generic_Baseline },
                    >,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_try_emit_inline_smi_compare_closure_6(
        this: *mut Self,
        __f: *mut TryEmitInlineSmiCompareClosure<
            { Operation::GreaterThanOrEqual as u8 },
            { builtin::GreaterThanOrEqual_SignedSmall_Baseline },
            { builtin::GreaterThanOrEqual_Generic_Baseline },
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const TryEmitInlineSmiCompareClosure<
                { Operation::GreaterThanOrEqual as u8 },
                { builtin::GreaterThanOrEqual_SignedSmall_Baseline },
                { builtin::GreaterThanOrEqual_Generic_Baseline },
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_try_emit_inline_smi_compare_closure_2);
        (*this).__policy = __policy::__create::<
            TryEmitInlineSmiCompareClosure<
                { Operation::GreaterThanOrEqual as u8 },
                { builtin::GreaterThanOrEqual_SignedSmall_Baseline },
                { builtin::GreaterThanOrEqual_Generic_Baseline },
            >,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TryEmitInlineSmiCompareClosure<
                        { Operation::GreaterThanOrEqual as u8 },
                        { builtin::GreaterThanOrEqual_SignedSmall_Baseline },
                        { builtin::GreaterThanOrEqual_Generic_Baseline },
                    >,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    TryEmitInlineSmiCompareClosure<
                        { Operation::GreaterThanOrEqual as u8 },
                        { builtin::GreaterThanOrEqual_SignedSmall_Baseline },
                        { builtin::GreaterThanOrEqual_Generic_Baseline },
                    >,
                >())
                    as *mut TryEmitInlineSmiCompareClosure<
                        { Operation::GreaterThanOrEqual as u8 },
                        { builtin::GreaterThanOrEqual_SignedSmall_Baseline },
                        { builtin::GreaterThanOrEqual_Generic_Baseline },
                    >,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_try_emit_inline_smi_compare_closure_2(
        this: *mut Self,
        __f: *mut TryEmitInlineSmiCompareClosure_2<
            { Operation::StrictEqual as u8 },
            { builtin::StrictEqual_SignedSmall_Baseline },
            { builtin::StrictEqual_Generic_Baseline },
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const TryEmitInlineSmiCompareClosure_2<
                { Operation::StrictEqual as u8 },
                { builtin::StrictEqual_SignedSmall_Baseline },
                { builtin::StrictEqual_Generic_Baseline },
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_try_emit_inline_smi_compare_closure_3);
        (*this).__policy = __policy::__create::<
            TryEmitInlineSmiCompareClosure_2<
                { Operation::StrictEqual as u8 },
                { builtin::StrictEqual_SignedSmall_Baseline },
                { builtin::StrictEqual_Generic_Baseline },
            >,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TryEmitInlineSmiCompareClosure_2<
                        { Operation::StrictEqual as u8 },
                        { builtin::StrictEqual_SignedSmall_Baseline },
                        { builtin::StrictEqual_Generic_Baseline },
                    >,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    TryEmitInlineSmiCompareClosure_2<
                        { Operation::StrictEqual as u8 },
                        { builtin::StrictEqual_SignedSmall_Baseline },
                        { builtin::StrictEqual_Generic_Baseline },
                    >,
                >())
                    as *mut TryEmitInlineSmiCompareClosure_2<
                        { Operation::StrictEqual as u8 },
                        { builtin::StrictEqual_SignedSmall_Baseline },
                        { builtin::StrictEqual_Generic_Baseline },
                    >,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_try_emit_inline_smi_compare_closure_5(
        this: *mut Self,
        __f: *mut TryEmitInlineSmiCompareClosure<
            { Operation::GreaterThan as u8 },
            { builtin::GreaterThan_SignedSmall_Baseline },
            { builtin::GreaterThan_Generic_Baseline },
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const TryEmitInlineSmiCompareClosure<
                { Operation::GreaterThan as u8 },
                { builtin::GreaterThan_SignedSmall_Baseline },
                { builtin::GreaterThan_Generic_Baseline },
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_try_emit_inline_smi_compare_closure);
        (*this).__policy = __policy::__create::<
            TryEmitInlineSmiCompareClosure<
                { Operation::GreaterThan as u8 },
                { builtin::GreaterThan_SignedSmall_Baseline },
                { builtin::GreaterThan_Generic_Baseline },
            >,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TryEmitInlineSmiCompareClosure<
                        { Operation::GreaterThan as u8 },
                        { builtin::GreaterThan_SignedSmall_Baseline },
                        { builtin::GreaterThan_Generic_Baseline },
                    >,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    TryEmitInlineSmiCompareClosure<
                        { Operation::GreaterThan as u8 },
                        { builtin::GreaterThan_SignedSmall_Baseline },
                        { builtin::GreaterThan_Generic_Baseline },
                    >,
                >())
                    as *mut TryEmitInlineSmiCompareClosure<
                        { Operation::GreaterThan as u8 },
                        { builtin::GreaterThan_SignedSmall_Baseline },
                        { builtin::GreaterThan_Generic_Baseline },
                    >,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_visit_test_reference_equal_closure(
        this: *mut Self,
        __f: *mut VisitTestReferenceEqualClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const VisitTestReferenceEqualClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_visit_test_reference_equal_closure);
        (*this).__policy = __policy::__create::<VisitTestReferenceEqualClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut VisitTestReferenceEqualClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<VisitTestReferenceEqualClosure>()) as *mut VisitTestReferenceEqualClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_visit_test_null_closure(this: *mut Self, __f: *mut VisitTestNullClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const VisitTestNullClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_visit_test_null_closure);
        (*this).__policy = __policy::__create::<VisitTestNullClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut VisitTestNullClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<VisitTestNullClosure>()) as *mut VisitTestNullClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_visit_test_undefined_closure(this: *mut Self, __f: *mut VisitTestUndefinedClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const VisitTestUndefinedClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_visit_test_undefined_closure);
        (*this).__policy = __policy::__create::<VisitTestUndefinedClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut VisitTestUndefinedClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<VisitTestUndefinedClosure>()) as *mut VisitTestUndefinedClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_257(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn call_label(this: *const Self, __args: *mut Label, __args_2: LabelDistance) {
        rt::known((*this).__func)(&raw const (*this).__buf, __args, __args_2 as u32);
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TNode<Object>)> {
    pub unsafe fn __call_func_plain_reduce_promise_constructor_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
    ) {
        Self::__call_func_3::<
            TNode<Object>,
            PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_3,
            TNode<Object>,
            (),
        >(p0, *p1)
    }

    #[inline]
    pub unsafe fn construct_from_reduce_promise_constructor_closure_3(
        this: *mut Self,
        __f: *mut PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_reduce_promise_constructor_closure);
        (*this).__policy = __policy::__create::<PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_3>())
                    as *mut PromiseBuiltinReducerAssemblerReducePromiseConstructorClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_265(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TNode<Number>)> {
    pub unsafe fn __call_func_plain_reduce_string_prototype_starts_with_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Number>,
    ) {
        Self::__call_func_3::<TNode<Number>, ReduceStringPrototypeStartsWithClosure, TNode<Number>, ()>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_reduce_string_prototype_ends_with_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Number>,
    ) {
        Self::__call_func_3::<
            TNode<Number>,
            JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_5,
            TNode<Number>,
            (),
        >(p0, *p1)
    }

    pub unsafe fn __call_func_plain_reduce_array_prototype_for_each_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Number>,
    ) {
        Self::__call_func_3::<TNode<Number>, ReduceArrayPrototypeForEachClosure, TNode<Number>, ()>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_reduce_array_prototype_sort_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Number>,
    ) {
        Self::__call_func_3::<
            TNode<Number>,
            IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_2,
            TNode<Number>,
            (),
        >(p0, *p1)
    }

    pub unsafe fn __call_func_plain_reduce_array_prototype_sort_closure_2(
        p0: *const __policy_storage,
        p1: *mut TNode<Number>,
    ) {
        Self::__call_func_3::<
            TNode<Number>,
            IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_3,
            TNode<Number>,
            (),
        >(p0, *p1)
    }

    pub unsafe fn __call_func_plain_reduce_array_prototype_reduce_closure_5(
        p0: *const __policy_storage,
        p1: *mut TNode<Number>,
    ) {
        Self::__call_func_3::<
            TNode<Number>,
            IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure,
            TNode<Number>,
            (),
        >(p0, *p1)
    }

    pub unsafe fn __call_func_plain_reduce_array_prototype_map_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Number>,
    ) {
        Self::__call_func_3::<TNode<Number>, ReduceArrayPrototypeMapClosure, TNode<Number>, ()>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_reduce_array_prototype_find_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Number>,
    ) {
        Self::__call_func_3::<TNode<Number>, ReduceArrayPrototypeFindClosure, TNode<Number>, ()>(p0, *p1)
    }

    pub unsafe fn __call_func_plain_reduce_array_prototype_every_some_closure(
        p0: *const __policy_storage,
        p1: *mut TNode<Number>,
    ) {
        Self::__call_func_3::<TNode<Number>, ReduceArrayPrototypeEverySomeClosure, TNode<Number>, ()>(p0, *p1)
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_prototype_starts_with_closure(
        this: *mut Self,
        __f: *mut ReduceStringPrototypeStartsWithClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ReduceStringPrototypeStartsWithClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_reduce_string_prototype_starts_with_closure);
        (*this).__policy = __policy::__create::<ReduceStringPrototypeStartsWithClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ReduceStringPrototypeStartsWithClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ReduceStringPrototypeStartsWithClosure>())
                    as *mut ReduceStringPrototypeStartsWithClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_string_prototype_ends_with_closure_5(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_5,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_5>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_reduce_string_prototype_ends_with_closure);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_5>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_5,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_5>())
                    as *mut JSCallReducerAssemblerReduceStringPrototypeEndsWithClosure_5,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_array_prototype_for_each_closure(
        this: *mut Self,
        __f: *mut ReduceArrayPrototypeForEachClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ReduceArrayPrototypeForEachClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_reduce_array_prototype_for_each_closure);
        (*this).__policy = __policy::__create::<ReduceArrayPrototypeForEachClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ReduceArrayPrototypeForEachClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ReduceArrayPrototypeForEachClosure>())
                    as *mut ReduceArrayPrototypeForEachClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_array_prototype_sort_closure_2(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_reduce_array_prototype_sort_closure);
        (*this).__policy =
            __policy::__create::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_2>())
                    as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_array_prototype_sort_closure_3(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_reduce_array_prototype_sort_closure_2);
        (*this).__policy =
            __policy::__create::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_3>())
                    as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeSortClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_array_prototype_reduce_closure_5(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_reduce_array_prototype_reduce_closure_5);
        (*this).__policy =
            __policy::__create::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure>())
                    as *mut IteratingArrayBuiltinReducerAssemblerReduceArrayPrototypeReduceClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_array_prototype_map_closure(
        this: *mut Self,
        __f: *mut ReduceArrayPrototypeMapClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ReduceArrayPrototypeMapClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_reduce_array_prototype_map_closure);
        (*this).__policy = __policy::__create::<ReduceArrayPrototypeMapClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ReduceArrayPrototypeMapClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ReduceArrayPrototypeMapClosure>()) as *mut ReduceArrayPrototypeMapClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_array_prototype_find_closure(
        this: *mut Self,
        __f: *mut ReduceArrayPrototypeFindClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ReduceArrayPrototypeFindClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_reduce_array_prototype_find_closure);
        (*this).__policy = __policy::__create::<ReduceArrayPrototypeFindClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ReduceArrayPrototypeFindClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ReduceArrayPrototypeFindClosure>()) as *mut ReduceArrayPrototypeFindClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reduce_array_prototype_every_some_closure(
        this: *mut Self,
        __f: *mut ReduceArrayPrototypeEverySomeClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ReduceArrayPrototypeEverySomeClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_reduce_array_prototype_every_some_closure);
        (*this).__policy = __policy::__create::<ReduceArrayPrototypeEverySomeClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ReduceArrayPrototypeEverySomeClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ReduceArrayPrototypeEverySomeClosure>())
                    as *mut ReduceArrayPrototypeEverySomeClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_277(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl
    __policy_func<
        unsafe fn(*const __policy_storage, *mut TaggedHeapObject, *mut CompressedObjectSlot, *mut TaggedHeapObject),
    >
{
    pub unsafe fn __call_func_plain_run_internal_closure(
        p0: *const __policy_storage,
        p1: *mut TaggedHeapObject,
        p2: *mut CompressedObjectSlot,
        p3: *mut TaggedHeapObject,
    ) {
        Self::__call_func_heap_object(p0, *p1, *p2, *p3)
    }

    pub unsafe fn __call_func_plain_flush_bytecode_from_sfi_closure(
        p0: *const __policy_storage,
        p1: *mut TaggedHeapObject,
        p2: *mut CompressedObjectSlot,
        p3: *mut TaggedHeapObject,
    ) {
        Self::__call_func_6::<
            TaggedHeapObject,
            CompressedObjectSlot,
            TaggedHeapObject,
            MarkCompactCollectorFlushBytecodeFromSFIClosure,
        >(p0, *p1, *p2, *p3)
    }

    pub unsafe fn __call_func_plain_flush_bytecode_from_sfi_closure_2(
        p0: *const __policy_storage,
        p1: *mut TaggedHeapObject,
        p2: *mut CompressedObjectSlot,
        p3: *mut TaggedHeapObject,
    ) {
        Self::__call_func_6::<
            TaggedHeapObject,
            CompressedObjectSlot,
            TaggedHeapObject,
            MarkCompactCollectorFlushBytecodeFromSFIClosure_2,
        >(p0, *p1, *p2, *p3)
    }

    pub unsafe fn __call_func_plain_flush_sfi_closure(
        p0: *const __policy_storage,
        p1: *mut TaggedHeapObject,
        p2: *mut CompressedObjectSlot,
        p3: *mut TaggedHeapObject,
    ) {
        Self::__call_func_6::<TaggedHeapObject, CompressedObjectSlot, TaggedHeapObject, FlushSFIClosure>(
            p0, *p1, *p2, *p3,
        )
    }

    #[inline]
    pub unsafe fn __call_func_clear_flushed_js_functions_closure(
        __buf: *const __policy_storage,
        __args: TaggedHeapObject,
        __args_2: CompressedObjectSlot,
        __args_3: TaggedHeapObject,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ClearFlushedJsFunctionsClosure;
        type_traits::__invoke_r_void(func, __args, __args_2, __args_3);
    }

    pub unsafe fn __call_func_plain_clear_flushed_js_functions_closure(
        p0: *const __policy_storage,
        p1: *mut TaggedHeapObject,
        p2: *mut CompressedObjectSlot,
        p3: *mut TaggedHeapObject,
    ) {
        Self::__call_func_clear_flushed_js_functions_closure(p0, *p1, *p2, *p3)
    }

    pub unsafe fn __call_func_plain_process_js_weak_refs_closure(
        p0: *const __policy_storage,
        p1: *mut TaggedHeapObject,
        p2: *mut CompressedObjectSlot,
        p3: *mut TaggedHeapObject,
    ) {
        Self::__call_func_6::<TaggedHeapObject, CompressedObjectSlot, TaggedHeapObject, ProcessJSWeakRefsClosure>(
            p0, *p1, *p2, *p3,
        )
    }

    pub unsafe fn __call_func_plain_process_weak_cells_closure(
        p0: *const __policy_storage,
        p1: *mut TaggedHeapObject,
        p2: *mut CompressedObjectSlot,
        p3: *mut TaggedHeapObject,
    ) {
        Self::__call_func_6::<TaggedHeapObject, CompressedObjectSlot, TaggedHeapObject, ProcessWeakCellsClosure>(
            p0, *p1, *p2, *p3,
        )
    }

    pub unsafe fn __call_func_plain_shared_function_info_closure(
        p0: *const __policy_storage,
        p1: *mut TaggedHeapObject,
        p2: *mut CompressedObjectSlot,
        p3: *mut TaggedHeapObject,
    ) {
        Self::__call_func_heap_object(p0, *p1, *p2, *p3)
    }

    #[inline]
    pub unsafe fn construct_from_run_internal_closure(this: *mut Self, __f: *mut RunInternalClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const RunInternalClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_run_internal_closure);
        (*this).__policy = __policy::__create::<RunInternalClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut RunInternalClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<RunInternalClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_flush_bytecode_from_sfi_closure(
        this: *mut Self,
        __f: *mut MarkCompactCollectorFlushBytecodeFromSFIClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MarkCompactCollectorFlushBytecodeFromSFIClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_flush_bytecode_from_sfi_closure);
        (*this).__policy = __policy::__create::<MarkCompactCollectorFlushBytecodeFromSFIClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut MarkCompactCollectorFlushBytecodeFromSFIClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<MarkCompactCollectorFlushBytecodeFromSFIClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_flush_bytecode_from_sfi_closure_2(
        this: *mut Self,
        __f: *mut MarkCompactCollectorFlushBytecodeFromSFIClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const MarkCompactCollectorFlushBytecodeFromSFIClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_flush_bytecode_from_sfi_closure_2);
        (*this).__policy = __policy::__create::<MarkCompactCollectorFlushBytecodeFromSFIClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut MarkCompactCollectorFlushBytecodeFromSFIClosure_2;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<MarkCompactCollectorFlushBytecodeFromSFIClosure_2>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_flush_sfi_closure(this: *mut Self, __f: *mut FlushSFIClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const FlushSFIClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_flush_sfi_closure);
        (*this).__policy = __policy::__create::<FlushSFIClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut FlushSFIClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<FlushSFIClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_clear_flushed_js_functions_closure(
        this: *mut Self,
        __f: *mut ClearFlushedJsFunctionsClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ClearFlushedJsFunctionsClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_clear_flushed_js_functions_closure);
        (*this).__policy = __policy::__create::<ClearFlushedJsFunctionsClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ClearFlushedJsFunctionsClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ClearFlushedJsFunctionsClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_process_js_weak_refs_closure(this: *mut Self, __f: *mut ProcessJSWeakRefsClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ProcessJSWeakRefsClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_process_js_weak_refs_closure);
        (*this).__policy = __policy::__create::<ProcessJSWeakRefsClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ProcessJSWeakRefsClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ProcessJSWeakRefsClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_process_weak_cells_closure(this: *mut Self, __f: *mut ProcessWeakCellsClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ProcessWeakCellsClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_process_weak_cells_closure);
        (*this).__policy = __policy::__create::<ProcessWeakCellsClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ProcessWeakCellsClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ProcessWeakCellsClosure>()) as *mut ProcessWeakCellsClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_shared_function_info_closure(this: *mut Self, __f: *mut SharedFunctionInfoClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const SharedFunctionInfoClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_shared_function_info_closure);
        (*this).__policy = __policy::__create::<SharedFunctionInfoClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut SharedFunctionInfoClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<SharedFunctionInfoClosure>());
        }
    }

    #[inline]
    pub unsafe fn new_copy_159(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_279(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_118 {
    pub unsafe fn __call_func_plain_get_private_members_closure_variable_mode(
        p0: *const __policy_storage,
        p1: u8,
        p2: *mut Handle<String>,
        p3: *mut Handle<Object>,
    ) {
        Self::__call_func_get_private_members_closure::<GetPrivateMembersClosure_3>(
            p0,
            VariableMode::from_raw(p1),
            *p2,
            *p3,
        )
    }

    pub unsafe fn __call_func_plain_get_private_members_closure_variable_mode_2(
        p0: *const __policy_storage,
        p1: u8,
        p2: *mut Handle<String>,
        p3: *mut Handle<Object>,
    ) {
        Self::__call_func_get_private_members_closure::<GetPrivateMembersClosure_4>(
            p0,
            VariableMode::from_raw(p1),
            *p2,
            *p3,
        )
    }

    #[inline]
    pub unsafe fn construct_from_get_private_members_closure_3(this: *mut Self, __f: *mut GetPrivateMembersClosure_3) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GetPrivateMembersClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_get_private_members_closure_variable_mode);
        (*this).__policy = __policy::__create::<GetPrivateMembersClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GetPrivateMembersClosure_3, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GetPrivateMembersClosure_3>()) as *mut GetPrivateMembersClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_get_private_members_closure_4(this: *mut Self, __f: *mut GetPrivateMembersClosure_4) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const GetPrivateMembersClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_get_private_members_closure_variable_mode_2);
        (*this).__policy = __policy::__create::<GetPrivateMembersClosure_4>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut GetPrivateMembersClosure_4, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<GetPrivateMembersClosure_4>()) as *mut GetPrivateMembersClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_281(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn call_variable_mode_string(
        this: *const Self,
        __args: VariableMode,
        __args_2: *mut Handle<String>,
        __args_3: *mut Handle<Object>,
    ) {
        rt::known((*this).__func)(&raw const (*this).__buf, __args as u8, __args_2, __args_3);
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut LiveRange)> {
    #[inline]
    pub unsafe fn __call_func_update_deferred_fixed_ranges_closure(
        __buf: *const __policy_storage,
        __args: *mut LiveRange,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut LinearScanAllocatorUpdateDeferredFixedRangesClosure;
        __invoke_r_void::<
            *mut LinearScanAllocatorUpdateDeferredFixedRangesClosure,
            *mut LiveRange,
            LinearScanAllocatorUpdateDeferredFixedRangesClosure,
            *mut LiveRange,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_update_deferred_fixed_ranges_closure_2(
        __buf: *const __policy_storage,
        __args: *mut LiveRange,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut LinearScanAllocatorUpdateDeferredFixedRangesClosure_2;
        __invoke_r_void::<
            *mut LinearScanAllocatorUpdateDeferredFixedRangesClosure_2,
            *mut LiveRange,
            LinearScanAllocatorUpdateDeferredFixedRangesClosure_2,
            *mut LiveRange,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn construct_from_update_deferred_fixed_ranges_closure(
        this: *mut Self,
        __f: *mut LinearScanAllocatorUpdateDeferredFixedRangesClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const LinearScanAllocatorUpdateDeferredFixedRangesClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_update_deferred_fixed_ranges_closure);
        (*this).__policy = __policy::__create::<LinearScanAllocatorUpdateDeferredFixedRangesClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut LinearScanAllocatorUpdateDeferredFixedRangesClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<LinearScanAllocatorUpdateDeferredFixedRangesClosure>())
                    as *mut LinearScanAllocatorUpdateDeferredFixedRangesClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_update_deferred_fixed_ranges_closure_2(
        this: *mut Self,
        __f: *mut LinearScanAllocatorUpdateDeferredFixedRangesClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const LinearScanAllocatorUpdateDeferredFixedRangesClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_update_deferred_fixed_ranges_closure_2);
        (*this).__policy = __policy::__create::<LinearScanAllocatorUpdateDeferredFixedRangesClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut LinearScanAllocatorUpdateDeferredFixedRangesClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<LinearScanAllocatorUpdateDeferredFixedRangesClosure_2>())
                    as *mut LinearScanAllocatorUpdateDeferredFixedRangesClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_284(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Node)> {
    #[inline]
    pub unsafe fn __call_func_js_call_reducer_assembler_closure(__buf: *const __policy_storage, __args: *mut Node) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut JSCallReducerAssemblerClosure;
        __invoke_r_void::<*mut JSCallReducerAssemblerClosure, *mut Node, JSCallReducerAssemblerClosure, *mut Node, ()>(
            func, __args,
        );
    }

    #[inline]
    pub unsafe fn __call_func_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_node(
        __buf: *const __policy_storage,
        __args: *mut Node,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure;
        __invoke_r_void::<
            *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure,
            *mut Node,
            JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure,
            *mut Node,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_node_2(
        __buf: *const __policy_storage,
        __args: *mut Node,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2;
        __invoke_r_void::<
            *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2,
            *mut Node,
            JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2,
            *mut Node,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_node_3(
        __buf: *const __policy_storage,
        __args: *mut Node,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3;
        __invoke_r_void::<
            *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3,
            *mut Node,
            JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3,
            *mut Node,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_node_4(
        __buf: *const __policy_storage,
        __args: *mut Node,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4;
        __invoke_r_void::<
            *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4,
            *mut Node,
            JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4,
            *mut Node,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn construct_from_js_call_reducer_assembler_closure(
        this: *mut Self,
        __f: *mut JSCallReducerAssemblerClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const JSCallReducerAssemblerClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_js_call_reducer_assembler_closure);
        (*this).__policy = __policy::__create::<JSCallReducerAssemblerClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut JSCallReducerAssemblerClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssemblerClosure>()) as *mut JSCallReducerAssemblerClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_3(
        this: *mut Self,
        __f: *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure,
        >(__f)
        {
            return;
        }
        (*this).__func =
            Some(Self::__call_func_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_node);
        (*this).__policy = __policy::__create::<
            JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure,
                >())
                    as *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_4(
        this: *mut Self,
        __f: *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2,
        >(__f)
        {
            return;
        }
        (*this).__func =
            Some(Self::__call_func_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_node_2);
        (*this).__policy = __policy::__create::<
            JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2,
                >())
                    as *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_5(
        this: *mut Self,
        __f: *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3,
        >(__f)
        {
            return;
        }
        (*this).__func =
            Some(Self::__call_func_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_node_3);
        (*this).__policy = __policy::__create::<
            JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3,
                >())
                    as *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_6(
        this: *mut Self,
        __f: *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4,
        >(__f)
        {
            return;
        }
        (*this).__func =
            Some(Self::__call_func_build_element_access_for_typed_array_or_rab_gsab_typed_array_closure_node_4);
        (*this).__policy = __policy::__create::<
            JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4,
                >())
                    as *mut JSNativeContextSpecializationBuildElementAccessForTypedArrayOrRabGsabTypedArrayClosure_4,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_161(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_285(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Node, *mut EffectGraphReducerReduction)> {
    #[inline]
    pub unsafe fn __call_func_escape_analysis_closure(
        __buf: *const __policy_storage,
        __args: *mut Node,
        __args_2: *mut EffectGraphReducerReduction,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut EscapeAnalysisClosure;
        __invoke_r_void_5::<EscapeAnalysisClosure, *mut Node, *mut EffectGraphReducerReduction>(func, __args, __args_2);
    }

    #[inline]
    pub unsafe fn construct_from_escape_analysis_closure(this: *mut Self, __f: *mut EscapeAnalysisClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const EscapeAnalysisClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_escape_analysis_closure);
        (*this).__policy = __policy::__create::<EscapeAnalysisClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut EscapeAnalysisClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<EscapeAnalysisClosure>()) as *mut EscapeAnalysisClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_move_113(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_286(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut OpIndex, *const Type)> {
    pub unsafe fn __call_func_plain_refine_types_after_branch_closure_type(
        p0: *const __policy_storage,
        p1: *mut OpIndex,
        p2: *const Type,
    ) {
        Self::__call_func_7::<OpIndex, *const Type, TypeInferenceAnalysisRefineTypesAfterBranchClosure>(p0, *p1, p2)
    }

    pub unsafe fn __call_func_plain_refine_types_after_branch_closure_type_2(
        p0: *const __policy_storage,
        p1: *mut OpIndex,
        p2: *const Type,
    ) {
        Self::__call_func_7::<
            OpIndex,
            *const Type,
            TypeInferenceReducerRefineTypesAfterBranchClosure<AssemblerOpInterfaceAssertTypesReducer>,
        >(p0, *p1, p2)
    }

    pub unsafe fn __call_func_plain_refine_types_after_branch_closure_type_3(
        p0: *const __policy_storage,
        p1: *mut OpIndex,
        p2: *const Type,
    ) {
        Self::__call_func_7::<
            OpIndex,
            *const Type,
            TypeInferenceReducerRefineTypesAfterBranchClosure<
                EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
            >,
        >(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn construct_from_refine_types_after_branch_closure_4(
        this: *mut Self,
        __f: *mut TypeInferenceAnalysisRefineTypesAfterBranchClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const TypeInferenceAnalysisRefineTypesAfterBranchClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_refine_types_after_branch_closure_type);
        (*this).__policy = __policy::__create::<TypeInferenceAnalysisRefineTypesAfterBranchClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut TypeInferenceAnalysisRefineTypesAfterBranchClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<TypeInferenceAnalysisRefineTypesAfterBranchClosure>())
                    as *mut TypeInferenceAnalysisRefineTypesAfterBranchClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_refine_types_after_branch_closure_6(
        this: *mut Self,
        __f: *mut TypeInferenceReducerRefineTypesAfterBranchClosure<AssemblerOpInterfaceAssertTypesReducer>,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const TypeInferenceReducerRefineTypesAfterBranchClosure<AssemblerOpInterfaceAssertTypesReducer>,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_refine_types_after_branch_closure_type_2);
        (*this).__policy = __policy::__create::<
            TypeInferenceReducerRefineTypesAfterBranchClosure<AssemblerOpInterfaceAssertTypesReducer>,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TypeInferenceReducerRefineTypesAfterBranchClosure<AssemblerOpInterfaceAssertTypesReducer>,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    TypeInferenceReducerRefineTypesAfterBranchClosure<AssemblerOpInterfaceAssertTypesReducer>,
                >())
                    as *mut TypeInferenceReducerRefineTypesAfterBranchClosure<AssemblerOpInterfaceAssertTypesReducer>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_refine_types_after_branch_closure_5(
        this: *mut Self,
        __f: *mut TypeInferenceReducerRefineTypesAfterBranchClosure<
            EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
        >,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<
            *const TypeInferenceReducerRefineTypesAfterBranchClosure<
                EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
            >,
        >(__f)
        {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_refine_types_after_branch_closure_type_3);
        (*this).__policy = __policy::__create::<
            TypeInferenceReducerRefineTypesAfterBranchClosure<
                EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
            >,
        >();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf.__small
                    as *mut TypeInferenceReducerRefineTypesAfterBranchClosure<
                        EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
                    >,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    TypeInferenceReducerRefineTypesAfterBranchClosure<
                        EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
                    >,
                >())
                    as *mut TypeInferenceReducerRefineTypesAfterBranchClosure<
                        EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
                    >,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_165(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_290(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, u8, u8)> {
    pub unsafe fn __call_func_plain_initialize_closure(p0: *const __policy_storage, p1: u8, p2: OperandScale) {
        Self::__call_func_5::<Bytecode, OperandScale, InitializeClosure>(p0, Bytecode::from_raw(p1), p2)
    }

    #[inline]
    pub unsafe fn construct_from_initialize_closure(this: *mut Self, __f: *mut InitializeClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const InitializeClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_plain_initialize_closure);
        (*this).__policy = __policy::__create::<InitializeClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut InitializeClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<InitializeClosure>()) as *mut InitializeClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_292(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn call_bytecode(this: *const Self, __args: Bytecode, __args_2: OperandScale) {
        rt::known((*this).__func)(&raw const (*this).__buf, __args as u8, __args_2);
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut InspectedContext)> {
    #[inline]
    pub unsafe fn __call_func_discard_injected_scripts_closure(
        __buf: *const __policy_storage,
        __args: *mut InspectedContext,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut DiscardInjectedScriptsClosure;
        __invoke_r_void::<
            *mut DiscardInjectedScriptsClosure,
            *mut InspectedContext,
            DiscardInjectedScriptsClosure,
            *mut InspectedContext,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_release_object_group_closure(
        __buf: *const __policy_storage,
        __args: *mut InspectedContext,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ReleaseObjectGroupClosure;
        __invoke_r_void::<
            *mut ReleaseObjectGroupClosure,
            *mut InspectedContext,
            ReleaseObjectGroupClosure,
            *mut InspectedContext,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_set_custom_object_formatter_enabled_closure(
        __buf: *const __policy_storage,
        __args: *mut InspectedContext,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut SetCustomObjectFormatterEnabledClosure;
        __invoke_r_void::<
            *mut SetCustomObjectFormatterEnabledClosure,
            *mut InspectedContext,
            SetCustomObjectFormatterEnabledClosure,
            *mut InspectedContext,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_report_all_contexts_closure(
        __buf: *const __policy_storage,
        __args: *mut InspectedContext,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ReportAllContextsClosure;
        __invoke_r_void::<
            *mut ReportAllContextsClosure,
            *mut InspectedContext,
            ReportAllContextsClosure,
            *mut InspectedContext,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_add_binding_closure(__buf: *const __policy_storage, __args: *mut InspectedContext) {
        let func = *(*__buf).__large() as *mut AddBindingClosure;
        __invoke_r_void::<*mut AddBindingClosure, *mut InspectedContext, AddBindingClosure, *mut InspectedContext, ()>(
            func, __args,
        );
    }

    #[inline]
    pub unsafe fn __call_func_restore_closure(__buf: *const __policy_storage, __args: *mut InspectedContext) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut RestoreClosure;
        __invoke_r_void::<*mut RestoreClosure, *mut InspectedContext, RestoreClosure, *mut InspectedContext, ()>(
            func, __args,
        );
    }

    #[inline]
    pub unsafe fn __call_func_reset_closure(__buf: *const __policy_storage, __args: *mut InspectedContext) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ResetClosure;
        __invoke_r_void::<*mut ResetClosure, *mut InspectedContext, ResetClosure, *mut InspectedContext, ()>(
            func, __args,
        );
    }

    #[inline]
    pub unsafe fn construct_from_discard_injected_scripts_closure(
        this: *mut Self,
        __f: *mut DiscardInjectedScriptsClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const DiscardInjectedScriptsClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_discard_injected_scripts_closure);
        (*this).__policy = __policy::__create::<DiscardInjectedScriptsClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut DiscardInjectedScriptsClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<DiscardInjectedScriptsClosure>()) as *mut DiscardInjectedScriptsClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_release_object_group_closure(this: *mut Self, __f: *mut ReleaseObjectGroupClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ReleaseObjectGroupClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_release_object_group_closure);
        (*this).__policy = __policy::__create::<ReleaseObjectGroupClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ReleaseObjectGroupClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ReleaseObjectGroupClosure>()) as *mut ReleaseObjectGroupClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_set_custom_object_formatter_enabled_closure(
        this: *mut Self,
        __f: *mut SetCustomObjectFormatterEnabledClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const SetCustomObjectFormatterEnabledClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_set_custom_object_formatter_enabled_closure);
        (*this).__policy = __policy::__create::<SetCustomObjectFormatterEnabledClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut SetCustomObjectFormatterEnabledClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<SetCustomObjectFormatterEnabledClosure>())
                    as *mut SetCustomObjectFormatterEnabledClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_report_all_contexts_closure(this: *mut Self, __f: *mut ReportAllContextsClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ReportAllContextsClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_report_all_contexts_closure);
        (*this).__policy = __policy::__create::<ReportAllContextsClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ReportAllContextsClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ReportAllContextsClosure>()) as *mut ReportAllContextsClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_add_binding_closure(this: *mut Self, __f: *mut AddBindingClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AddBindingClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_add_binding_closure);
        (*this).__policy = __policy::__create::<AddBindingClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AddBindingClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<AddBindingClosure>()) as *mut AddBindingClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_restore_closure(this: *mut Self, __f: *mut RestoreClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const RestoreClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_restore_closure);
        (*this).__policy = __policy::__create::<RestoreClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut RestoreClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<RestoreClosure>()) as *mut RestoreClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reset_closure(this: *mut Self, __f: *mut ResetClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ResetClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reset_closure);
        (*this).__policy = __policy::__create::<ResetClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ResetClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<ResetClosure>()) as *mut ResetClosure, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_298(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)> {
    #[inline]
    pub unsafe fn __call_func_add_message_closure(__buf: *const __policy_storage, __args: *mut V8InspectorSessionImpl) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AddMessageClosure;
        __invoke_r_void::<
            *mut AddMessageClosure,
            *mut V8InspectorSessionImpl,
            AddMessageClosure,
            *mut V8InspectorSessionImpl,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_clear_closure(__buf: *const __policy_storage, __args: *mut V8InspectorSessionImpl) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ClearClosure;
        __invoke_r_void::<*mut ClearClosure, *mut V8InspectorSessionImpl, ClearClosure, *mut V8InspectorSessionImpl, ()>(
            func, __args,
        );
    }

    #[inline]
    pub unsafe fn __call_func_profile_closure(__buf: *const __policy_storage, __args: *mut V8InspectorSessionImpl) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ProfileClosure;
        __invoke_r_void::<
            *mut ProfileClosure,
            *mut V8InspectorSessionImpl,
            ProfileClosure,
            *mut V8InspectorSessionImpl,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_profile_end_closure(__buf: *const __policy_storage, __args: *mut V8InspectorSessionImpl) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ProfileEndClosure;
        __invoke_r_void::<
            *mut ProfileEndClosure,
            *mut V8InspectorSessionImpl,
            ProfileEndClosure,
            *mut V8InspectorSessionImpl,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_disable_closure(__buf: *const __policy_storage, __args: *mut V8InspectorSessionImpl) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut DisableClosure;
        __invoke_r_void::<
            *mut DisableClosure,
            *mut V8InspectorSessionImpl,
            DisableClosure,
            *mut V8InspectorSessionImpl,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_capture_stack_trace_closure(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CaptureStackTraceClosure;
        __invoke_r_void::<
            *mut CaptureStackTraceClosure,
            *mut V8InspectorSessionImpl,
            CaptureStackTraceClosure,
            *mut V8InspectorSessionImpl,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_quit_message_loop_if_agents_finished_instrumentation_closure(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut QuitMessageLoopIfAgentsFinishedInstrumentationClosure;
        __invoke_r_void::<
            *mut QuitMessageLoopIfAgentsFinishedInstrumentationClosure,
            *mut V8InspectorSessionImpl,
            QuitMessageLoopIfAgentsFinishedInstrumentationClosure,
            *mut V8InspectorSessionImpl,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_handle_program_break_closure(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut V8DebuggerHandleProgramBreakClosure_2;
        __invoke_r_void::<
            *mut V8DebuggerHandleProgramBreakClosure_2,
            *mut V8InspectorSessionImpl,
            V8DebuggerHandleProgramBreakClosure_2,
            *mut V8InspectorSessionImpl,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_handle_program_break_closure_2(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func = *(*__buf).__large() as *mut V8DebuggerHandleProgramBreakClosure;
        __invoke_r_void::<
            *mut V8DebuggerHandleProgramBreakClosure,
            *mut V8InspectorSessionImpl,
            V8DebuggerHandleProgramBreakClosure,
            *mut V8InspectorSessionImpl,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_handle_program_break_closure_3(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut V8DebuggerHandleProgramBreakClosure_3;
        __invoke_r_void::<
            *mut V8DebuggerHandleProgramBreakClosure_3,
            *mut V8InspectorSessionImpl,
            V8DebuggerHandleProgramBreakClosure_3,
            *mut V8InspectorSessionImpl,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_handle_program_break_closure_4(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut V8DebuggerHandleProgramBreakClosure_4;
        __invoke_r_void::<
            *mut V8DebuggerHandleProgramBreakClosure_4,
            *mut V8InspectorSessionImpl,
            V8DebuggerHandleProgramBreakClosure_4,
            *mut V8InspectorSessionImpl,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_script_compiled_closure(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func = *(*__buf).__large() as *mut ScriptCompiledClosure;
        __invoke_r_void::<
            *mut ScriptCompiledClosure,
            *mut V8InspectorSessionImpl,
            ScriptCompiledClosure,
            *mut V8InspectorSessionImpl,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_break_on_instrumentation_closure(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut V8DebuggerBreakOnInstrumentationClosure;
        __invoke_r_void::<
            *mut V8DebuggerBreakOnInstrumentationClosure,
            *mut V8InspectorSessionImpl,
            V8DebuggerBreakOnInstrumentationClosure,
            *mut V8InspectorSessionImpl,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_break_on_instrumentation_closure_2(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut V8DebuggerBreakOnInstrumentationClosure_2;
        __invoke_r_void::<
            *mut V8DebuggerBreakOnInstrumentationClosure_2,
            *mut V8InspectorSessionImpl,
            V8DebuggerBreakOnInstrumentationClosure_2,
            *mut V8InspectorSessionImpl,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_break_on_instrumentation_closure_3(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut V8DebuggerBreakOnInstrumentationClosure_3;
        __invoke_r_void::<
            *mut V8DebuggerBreakOnInstrumentationClosure_3,
            *mut V8InspectorSessionImpl,
            V8DebuggerBreakOnInstrumentationClosure_3,
            *mut V8InspectorSessionImpl,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_is_function_blackboxed_closure(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func = *(*__buf).__large() as *mut IsFunctionBlackboxedClosure;
        __invoke_r_void::<
            *mut IsFunctionBlackboxedClosure,
            *mut V8InspectorSessionImpl,
            IsFunctionBlackboxedClosure,
            *mut V8InspectorSessionImpl,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_should_be_skipped_closure(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func = *(*__buf).__large() as *mut ShouldBeSkippedClosure;
        __invoke_r_void::<
            *mut ShouldBeSkippedClosure,
            *mut V8InspectorSessionImpl,
            ShouldBeSkippedClosure,
            *mut V8InspectorSessionImpl,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_should_enter_function_closure(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func = *(*__buf).__large() as *mut ShouldEnterFunctionClosure;
        __invoke_r_void::<
            *mut ShouldEnterFunctionClosure,
            *mut V8InspectorSessionImpl,
            ShouldEnterFunctionClosure,
            *mut V8InspectorSessionImpl,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_context_created_closure(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func = *(*__buf).__large() as *mut ContextCreatedClosure;
        __invoke_r_void::<
            *mut ContextCreatedClosure,
            *mut V8InspectorSessionImpl,
            ContextCreatedClosure,
            *mut V8InspectorSessionImpl,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_context_collected_closure(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ContextCollectedClosure;
        __invoke_r_void::<
            *mut ContextCollectedClosure,
            *mut V8InspectorSessionImpl,
            ContextCollectedClosure,
            *mut V8InspectorSessionImpl,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_reset_context_group_closure_3(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut V8InspectorImplResetContextGroupClosure;
        __invoke_r_void::<
            *mut V8InspectorImplResetContextGroupClosure,
            *mut V8InspectorSessionImpl,
            V8InspectorImplResetContextGroupClosure,
            *mut V8InspectorSessionImpl,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn __call_func_binding_callback_closure(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func = *(*__buf).__large() as *mut BindingCallbackClosure;
        __invoke_r_void::<
            *mut BindingCallbackClosure,
            *mut V8InspectorSessionImpl,
            BindingCallbackClosure,
            *mut V8InspectorSessionImpl,
            (),
        >(func, __args);
    }

    #[inline]
    pub unsafe fn construct_from_add_message_closure(this: *mut Self, __f: *mut AddMessageClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AddMessageClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_add_message_closure);
        (*this).__policy = __policy::__create::<AddMessageClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AddMessageClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<AddMessageClosure>()) as *mut AddMessageClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_clear_closure(this: *mut Self, __f: *mut ClearClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ClearClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_clear_closure);
        (*this).__policy = __policy::__create::<ClearClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut ClearClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<ClearClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_profile_closure(this: *mut Self, __f: *mut ProfileClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ProfileClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_profile_closure);
        (*this).__policy = __policy::__create::<ProfileClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ProfileClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<ProfileClosure>()) as *mut ProfileClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_profile_end_closure(this: *mut Self, __f: *mut ProfileEndClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ProfileEndClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_profile_end_closure);
        (*this).__policy = __policy::__create::<ProfileEndClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ProfileEndClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<ProfileEndClosure>()) as *mut ProfileEndClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_disable_closure(this: *mut Self, __f: *mut DisableClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const DisableClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_disable_closure);
        (*this).__policy = __policy::__create::<DisableClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut DisableClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<DisableClosure>()) as *mut DisableClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_capture_stack_trace_closure(this: *mut Self, __f: *mut CaptureStackTraceClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const CaptureStackTraceClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_capture_stack_trace_closure);
        (*this).__policy = __policy::__create::<CaptureStackTraceClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut CaptureStackTraceClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<CaptureStackTraceClosure>()) as *mut CaptureStackTraceClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_quit_message_loop_if_agents_finished_instrumentation_closure(
        this: *mut Self,
        __f: *mut QuitMessageLoopIfAgentsFinishedInstrumentationClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const QuitMessageLoopIfAgentsFinishedInstrumentationClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_quit_message_loop_if_agents_finished_instrumentation_closure);
        (*this).__policy = __policy::__create::<QuitMessageLoopIfAgentsFinishedInstrumentationClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf.__small as *mut QuitMessageLoopIfAgentsFinishedInstrumentationClosure,
                *__f,
            );
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<QuitMessageLoopIfAgentsFinishedInstrumentationClosure>())
                    as *mut QuitMessageLoopIfAgentsFinishedInstrumentationClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_handle_program_break_closure(
        this: *mut Self,
        __f: *mut V8DebuggerHandleProgramBreakClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const V8DebuggerHandleProgramBreakClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_handle_program_break_closure);
        (*this).__policy = __policy::__create::<V8DebuggerHandleProgramBreakClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut V8DebuggerHandleProgramBreakClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<V8DebuggerHandleProgramBreakClosure_2>())
                    as *mut V8DebuggerHandleProgramBreakClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_handle_program_break_closure_2(
        this: *mut Self,
        __f: *mut V8DebuggerHandleProgramBreakClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const V8DebuggerHandleProgramBreakClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_handle_program_break_closure_2);
        (*this).__policy = __policy::__create::<V8DebuggerHandleProgramBreakClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut V8DebuggerHandleProgramBreakClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<V8DebuggerHandleProgramBreakClosure>())
                    as *mut V8DebuggerHandleProgramBreakClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_handle_program_break_closure_3(
        this: *mut Self,
        __f: *mut V8DebuggerHandleProgramBreakClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const V8DebuggerHandleProgramBreakClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_handle_program_break_closure_3);
        (*this).__policy = __policy::__create::<V8DebuggerHandleProgramBreakClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut V8DebuggerHandleProgramBreakClosure_3;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<V8DebuggerHandleProgramBreakClosure_3>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_handle_program_break_closure_4(
        this: *mut Self,
        __f: *mut V8DebuggerHandleProgramBreakClosure_4,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const V8DebuggerHandleProgramBreakClosure_4>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_handle_program_break_closure_4);
        (*this).__policy = __policy::__create::<V8DebuggerHandleProgramBreakClosure_4>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut V8DebuggerHandleProgramBreakClosure_4;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<V8DebuggerHandleProgramBreakClosure_4>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_script_compiled_closure(this: *mut Self, __f: *mut ScriptCompiledClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ScriptCompiledClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_script_compiled_closure);
        (*this).__policy = __policy::__create::<ScriptCompiledClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ScriptCompiledClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<ScriptCompiledClosure>()) as *mut ScriptCompiledClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_break_on_instrumentation_closure(
        this: *mut Self,
        __f: *mut V8DebuggerBreakOnInstrumentationClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const V8DebuggerBreakOnInstrumentationClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_break_on_instrumentation_closure);
        (*this).__policy = __policy::__create::<V8DebuggerBreakOnInstrumentationClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut V8DebuggerBreakOnInstrumentationClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<V8DebuggerBreakOnInstrumentationClosure>())
                    as *mut V8DebuggerBreakOnInstrumentationClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_break_on_instrumentation_closure_2(
        this: *mut Self,
        __f: *mut V8DebuggerBreakOnInstrumentationClosure_2,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const V8DebuggerBreakOnInstrumentationClosure_2>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_break_on_instrumentation_closure_2);
        (*this).__policy = __policy::__create::<V8DebuggerBreakOnInstrumentationClosure_2>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut V8DebuggerBreakOnInstrumentationClosure_2, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<V8DebuggerBreakOnInstrumentationClosure_2>())
                    as *mut V8DebuggerBreakOnInstrumentationClosure_2,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_break_on_instrumentation_closure_3(
        this: *mut Self,
        __f: *mut V8DebuggerBreakOnInstrumentationClosure_3,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const V8DebuggerBreakOnInstrumentationClosure_3>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_break_on_instrumentation_closure_3);
        (*this).__policy = __policy::__create::<V8DebuggerBreakOnInstrumentationClosure_3>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut V8DebuggerBreakOnInstrumentationClosure_3, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<V8DebuggerBreakOnInstrumentationClosure_3>())
                    as *mut V8DebuggerBreakOnInstrumentationClosure_3,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_is_function_blackboxed_closure(
        this: *mut Self,
        __f: *mut IsFunctionBlackboxedClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const IsFunctionBlackboxedClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_is_function_blackboxed_closure);
        (*this).__policy = __policy::__create::<IsFunctionBlackboxedClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut IsFunctionBlackboxedClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<IsFunctionBlackboxedClosure>()) as *mut IsFunctionBlackboxedClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_should_be_skipped_closure(this: *mut Self, __f: *mut ShouldBeSkippedClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ShouldBeSkippedClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_should_be_skipped_closure);
        (*this).__policy = __policy::__create::<ShouldBeSkippedClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ShouldBeSkippedClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<ShouldBeSkippedClosure>()) as *mut ShouldBeSkippedClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_should_enter_function_closure(this: *mut Self, __f: *mut ShouldEnterFunctionClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ShouldEnterFunctionClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_should_enter_function_closure);
        (*this).__policy = __policy::__create::<ShouldEnterFunctionClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ShouldEnterFunctionClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ShouldEnterFunctionClosure>()) as *mut ShouldEnterFunctionClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_context_created_closure(this: *mut Self, __f: *mut ContextCreatedClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ContextCreatedClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_context_created_closure);
        (*this).__policy = __policy::__create::<ContextCreatedClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ContextCreatedClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<ContextCreatedClosure>()) as *mut ContextCreatedClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_context_collected_closure(this: *mut Self, __f: *mut ContextCollectedClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const ContextCollectedClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_context_collected_closure);
        (*this).__policy = __policy::__create::<ContextCollectedClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut ContextCollectedClosure, *__f);
        } else {
            *(*this).__buf.__large() = rt::new_at(
                rt::operator_new(size_of::<ContextCollectedClosure>()) as *mut ContextCollectedClosure,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn construct_from_reset_context_group_closure_3(
        this: *mut Self,
        __f: *mut V8InspectorImplResetContextGroupClosure,
    ) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const V8InspectorImplResetContextGroupClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_reset_context_group_closure_3);
        (*this).__policy = __policy::__create::<V8InspectorImplResetContextGroupClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf.__small as *mut V8InspectorImplResetContextGroupClosure;
        } else {
            *(*this).__buf.__large() = rt::operator_new(size_of::<V8InspectorImplResetContextGroupClosure>());
        }
    }

    #[inline]
    pub unsafe fn construct_from_binding_callback_closure(this: *mut Self, __f: *mut BindingCallbackClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const BindingCallbackClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_binding_callback_closure);
        (*this).__policy = __policy::__create::<BindingCallbackClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut BindingCallbackClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<BindingCallbackClosure>()) as *mut BindingCallbackClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_299(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, usize) -> *mut rt::c_void> {
    #[inline]
    pub unsafe fn __call_func_allocate_closure(__buf: *const __policy_storage, __args: usize) -> *mut rt::c_void {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AllocateClosure;
        __invoke_r_2::<*mut AllocateClosure, usize, *mut rt::c_void, AllocateClosure, usize, 0>(func, __args)
    }

    #[inline]
    pub unsafe fn construct_from_allocate_closure(this: *mut Self, __f: *mut AllocateClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if functional::__is_null::<*const AllocateClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_allocate_closure);
        (*this).__policy = __policy::__create::<AllocateClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut AllocateClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<AllocateClosure>()) as *mut AllocateClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn destroy_303(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl __policy_func<unsafe fn(*const __policy_storage, *mut CompiledWasmModule)> {
    #[inline]
    pub unsafe fn new_copy_150(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_110(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_241(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, Builtin, *mut Handle<Code>)> {
    #[inline]
    pub unsafe fn new_copy_154(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_248(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)> {
    #[inline]
    pub unsafe fn new_copy_160(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_283(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl __policy_func_120 {
    #[inline]
    pub unsafe fn new_copy_166(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_291(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl __policy_func<unsafe fn(*const __policy_storage) -> bool> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct function {
    pub __f: __policy_func<unsafe fn(*const __policy_storage, u8) -> bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct function_2 {
    pub __f: __policy_func<unsafe fn(*const __policy_storage, u8, u8)>,
}

impl function_6 {
    /// construct/copy/destroy:
    #[inline]
    pub unsafe fn new() -> Self { Self { __f: __policy_func::<unsafe fn(*const __policy_storage)>::new_117() } }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { __f: __policy_func::<unsafe fn(*const __policy_storage)>::new_copy_137(&raw const (*other).__f) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { __f: __policy_func::<unsafe fn(*const __policy_storage)>::new_move_104(&raw mut (*other).__f) }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, __f: *const Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::new_copy(__f)).0, this);
        this
    }

    #[inline]
    pub unsafe fn assign_mutrtcvoid(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        __policy_func::<unsafe fn(*const __policy_storage)>::assign_90(
            &raw mut (*this).__f,
            std::ptr::null_mut::<rt::c_void>(),
        );
        this
    }

    /// function modifiers:
    #[inline]
    pub unsafe fn swap(this: *mut Self, __f: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage)>::swap(&raw mut (*this).__f, &raw mut (*__f).__f);
    }

    /// function capacity:
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __policy_func::<unsafe fn(*const __policy_storage)>::to_bool(&raw const (*this).__f)
    }
}

impl function_3<*const i8> {
    #[inline]
    pub unsafe fn from_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __f: __policy_func::<unsafe fn(*const __policy_storage, *const i8) -> bool>::new_2() }
    }
}

impl function_8<*mut ostream, *const Graph, *mut OpIndex> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { __f: __policy_func_4::new_copy_5(&raw const (*other).__f) }
    }
}

impl function_28 {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { __f: __policy_func_100::new_move_108(&raw mut (*other).__f) }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        __policy_func_100::assign_93(&raw mut (*this).__f, std::ptr::null_mut::<rt::c_void>());
        this
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __f: *mut Self) {
        __policy_func_100::swap(&raw mut (*this).__f, &raw mut (*__f).__f);
    }

    /// function invocation:
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __args: i32,
        mut __args_2: span<u8, *const u8>,
        mut __args_3: span<u8, *const u8>,
        mut __args_4: string_view,
    ) {
        __policy_func_100::call_move_move(
            &raw const (*this).__f,
            __args,
            &raw mut __args_2,
            &raw mut __args_3,
            &raw mut __args_4,
        );
    }
}

impl function {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __f: Option<unsafe fn(u8) -> bool>) {
        __policy_func::<unsafe fn(*const __policy_storage, u8) -> bool>::construct_from_fn_4(&raw mut (*this).__f, __f);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage, u8) -> bool>::destroy_22(&raw mut (*this).__f);
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __args: VariableMode) -> bool {
        __policy_func::<unsafe fn(*const __policy_storage, u8) -> bool>::call_variable_mode(
            &raw const (*this).__f,
            __args,
        )
    }
}

impl function_9<*mut Heap, usize, usize, bool> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __f: Option<unsafe fn(*mut Heap, usize, usize, bool)>) {
        __policy_func_105::construct_from_fn_10(&raw mut (*this).__f, __f);
    }
}

impl function_2 {
    #[inline]
    pub unsafe fn construct(this: *mut Self, mut __f: InitializeClosure) {
        __policy_func::<unsafe fn(*const __policy_storage, u8, u8)>::construct_from_initialize_closure(
            &raw mut (*this).__f,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage, u8, u8)>::destroy_292(&raw mut (*this).__f);
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __args: Bytecode, __args_2: OperandScale) {
        __policy_func::<unsafe fn(*const __policy_storage, u8, u8)>::call_bytecode(
            &raw const (*this).__f,
            __args,
            __args_2,
        );
    }
}

impl function_3<u8> {
    #[inline]
    pub unsafe fn call_fn(this: *const Self, __args: IsStaticFlag) -> bool {
        __policy_func::<unsafe fn(*const __policy_storage, u8) -> bool>::call_is_static_flag(
            &raw const (*this).__f,
            __args,
        )
    }
}

impl function_5<*mut string, *const __policy_storage, *const i8> {
    #[inline]
    pub unsafe fn call(ret: *mut string, this: *const Self, __args: *const i8) {
        __policy_func::<unsafe fn(*mut string, *const __policy_storage, *const i8)>::call_move(
            ret,
            &raw const (*this).__f,
            __args,
        );
    }
}

impl function_5<*const __policy_storage, *mut Label, u32> {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *mut Label, __args_2: LabelDistance) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut Label, u32)>::call_label(
            &raw const (*this).__f,
            __args,
            __args_2,
        );
    }
}

impl function_41 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __args: VariableMode,
        mut __args_2: Handle<String>,
        mut __args_3: Handle<Object>,
    ) {
        __policy_func_118::call_variable_mode_string(
            &raw const (*this).__f,
            __args,
            &raw mut __args_2,
            &raw mut __args_3,
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
impl function_4<*const i8, i32, *mut rt::c_void> {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *const i8, __args_2: CrashKeySize) -> *mut rt::c_void {
        __policy_func::<unsafe fn(*const __policy_storage, *const i8, i32) -> *mut rt::c_void>::call_str_crash_key_size(
            &raw const (*this).__f,
            __args,
            __args_2,
        )
    }
}

impl rt::Destroy for function {
    #[inline(always)]
    unsafe fn destroy(this: *mut function) { function::destroy(this) }
}

impl rt::Destroy for functional::function<*const __policy_storage, *const shared_ptr<NativeModule>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*const __policy_storage, *const shared_ptr<NativeModule>>) {
        functional::function::<*const __policy_storage, *const shared_ptr<NativeModule>>::destroy(this)
    }
}

impl rt::Destroy for functional::function<*const __policy_storage, f64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*const __policy_storage, f64>) {
        functional::function::<*const __policy_storage, f64>::destroy(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for functional::function<*const __policy_storage, *mut VariantWasmModuleObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*const __policy_storage, *mut VariantWasmModuleObject>) {
        functional::function::<*const __policy_storage, *mut VariantWasmModuleObject>::destroy(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for functional::function<*const __policy_storage, *mut CompiledWasmModule> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*const __policy_storage, *mut CompiledWasmModule>) {
        functional::function::<*const __policy_storage, *mut CompiledWasmModule>::destroy(this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl rt::Destroy for functional::function<*const __policy_storage, *mut ModuleCachingInterface> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*const __policy_storage, *mut ModuleCachingInterface>) {
        functional::function::<*const __policy_storage, *mut ModuleCachingInterface>::destroy(this)
    }
}

impl rt::Destroy for functional::function<*const __policy_storage, *mut Handle<DebugInfo>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*const __policy_storage, *mut Handle<DebugInfo>>) {
        functional::function::<*const __policy_storage, *mut Handle<DebugInfo>>::destroy(this)
    }
}

impl rt::Destroy for functional::function<*const __policy_storage, *mut Handle<NativeContext>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*const __policy_storage, *mut Handle<NativeContext>>) {
        functional::function::<*const __policy_storage, *mut Handle<NativeContext>>::destroy(this)
    }
}

impl rt::Destroy for functional::function<*const __policy_storage, *mut PromiseHandler> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*const __policy_storage, *mut PromiseHandler>) {
        functional::function::<*const __policy_storage, *mut PromiseHandler>::destroy(this)
    }
}

impl rt::Destroy for functional::function<*const __policy_storage, *mut TNode<Object>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*const __policy_storage, *mut TNode<Object>>) {
        functional::function::<*const __policy_storage, *mut TNode<Object>>::destroy(this)
    }
}

impl rt::Destroy for functional::function<*const __policy_storage, *mut TNode<Number>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*const __policy_storage, *mut TNode<Number>>) {
        functional::function::<*const __policy_storage, *mut TNode<Number>>::destroy(this)
    }
}

impl rt::Destroy for functional::function<*const __policy_storage, *mut Tagged<Map>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*const __policy_storage, *mut Tagged<Map>>) {
        functional::function::<*const __policy_storage, *mut Tagged<Map>>::destroy(this)
    }
}

impl rt::Destroy for functional::function<*const __policy_storage, *mut CodeAssemblerState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*const __policy_storage, *mut CodeAssemblerState>) {
        functional::function::<*const __policy_storage, *mut CodeAssemblerState>::destroy(this)
    }
}

impl rt::Destroy for functional::function<*const __policy_storage, *mut LiveRange> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*const __policy_storage, *mut LiveRange>) {
        functional::function::<*const __policy_storage, *mut LiveRange>::destroy(this)
    }
}

impl rt::Destroy for function_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut function_2) { function_2::destroy(this) }
}

impl rt::Destroy for functional::function<*const __policy_storage, *mut InspectedContext> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*const __policy_storage, *mut InspectedContext>) {
        functional::function::<*const __policy_storage, *mut InspectedContext>::destroy(this)
    }
}

impl rt::Destroy for functional::function<*const __policy_storage, *mut V8InspectorSessionImpl> {
    #[inline(always)]
    unsafe fn destroy(this: *mut functional::function<*const __policy_storage, *mut V8InspectorSessionImpl>) {
        functional::function::<*const __policy_storage, *mut V8InspectorSessionImpl>::destroy(this)
    }
}

impl HashPtr<*mut TraceStateObserver> {
    #[inline]
    pub unsafe fn assign(this: *mut Self, other: Self) -> *mut Self { this }
}

impl HashPtr<*mut NativeModule> {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: Self) -> *mut Self { this }
}

impl __hash_impl_2<Builtin> {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn call(self, __v: Builtin) -> usize {
        __hash_impl::<i32> { _empty: 0, _of: std::marker::PhantomData }.call(__v)
    }
}

impl __hash_impl_2<InstanceType> {
    #[inline]
    pub unsafe fn call(self, __v: InstanceType) -> usize {
        __hash_impl::<u16> { _empty: 0, _of: std::marker::PhantomData }.call(__v)
    }
}

impl __hash_impl_2<regexp_bytecodes::Bytecode> {
    #[inline]
    pub unsafe fn call(self, __v: regexp_bytecodes::Bytecode) -> usize {
        __hash_impl::<u8> { _empty: 0, _of: std::marker::PhantomData }.call(__v as u8)
    }
}

impl __hash_impl<bool> {
    #[inline]
    pub unsafe fn call(self, __v: bool) -> usize { __v as usize }
}

impl __hash_impl<i32> {
    #[inline]
    pub unsafe fn call(self, __v: i32) -> usize { __v as usize }
}

impl __hash_impl<u8> {
    #[inline]
    pub unsafe fn call(self, __v: u8) -> usize { __v as usize }
}

impl __hash_impl<u32> {
    #[inline]
    pub unsafe fn call(self, __v: u32) -> usize { __v as usize }
}

impl __hash_impl<u16> {
    #[inline]
    pub unsafe fn call(self, __v: u16) -> usize { __v as usize }
}

impl hash<i32> {
    #[inline]
    pub unsafe fn assign_move_builtin(this: *mut Self, other: Self) -> *mut Self {
        __hash_impl_2::<Builtin>::assign_move(
            this as *mut __hash_impl_2<Builtin>,
            __hash_impl_2::<Builtin> { _empty: 0, _of: std::marker::PhantomData },
        );
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct bit_or {
    pub _empty: u8,
}

impl bit_or {
    #[inline]
    pub unsafe fn call(self, __x: usize, __y: usize) -> usize { __x | __y }
}

impl equal_to<bool> {
    #[inline]
    pub unsafe fn call(self, __x: bool, __y: bool) -> bool { __x == __y }
}

impl equal_to<isize> {
    #[inline]
    pub unsafe fn call(self, __x: isize, __y: isize) -> bool { __x == __y }
}

impl equal_to<TupleValueNode> {
    #[inline]
    pub unsafe fn call(self, __x: *const TupleValueNode, __y: *const TupleValueNode) -> bool { eq_i32(__x, __y) }
}

impl equal_to<ThreadId> {
    #[inline]
    pub unsafe fn call(self, __x: ThreadId, __y: ThreadId) -> bool { __x.eq(__y) }
}

impl equal_to<BranchHint> {
    #[inline]
    pub unsafe fn call(self, __x: BranchHint, __y: BranchHint) -> bool { __x == __y }
}

impl equal_to<ConvertReceiverMode> {
    #[inline]
    pub unsafe fn call(self, __x: ConvertReceiverMode, __y: ConvertReceiverMode) -> bool { __x == __y }
}

impl equal_to<CreateArgumentsType> {
    #[inline]
    pub unsafe fn call(self, __x: CreateArgumentsType, __y: CreateArgumentsType) -> bool { __x == __y }
}

impl equal_to<ElementsKind> {
    #[inline]
    pub unsafe fn call(self, __x: ElementsKind, __y: ElementsKind) -> bool { __x == __y }
}

impl equal_to<ExternalReference> {
    #[inline]
    pub unsafe fn call(self, __x: ExternalReference, __y: ExternalReference) -> bool { eq(__x, __y) }
}

impl equal_to<Float64> {
    #[inline]
    pub unsafe fn call(self, __x: Float64, __y: Float64) -> bool { __x.eq(__y) }
}

impl equal_to<MachineRepresentation> {
    #[inline]
    pub unsafe fn call(self, __x: MachineRepresentation, __y: MachineRepresentation) -> bool { __x == __y }
}

impl equal_to<MachineType> {
    #[inline]
    pub unsafe fn call(self, __x: MachineType, __y: MachineType) -> bool { __x.eq(__y) }
}

impl equal_to<SilenceNanMode> {
    #[inline]
    pub unsafe fn call(self, __x: SilenceNanMode, __y: SilenceNanMode) -> bool { __x == __y }
}

impl equal_to<TaggedHeapObject> {
    #[inline]
    pub unsafe fn call(self, __x: TaggedHeapObject, __y: TaggedHeapObject) -> bool { __x.base.eq(__y.base) }
}

impl equal_to<TaggedObject> {
    #[inline]
    pub unsafe fn call(self, __x: TaggedObject, __y: TaggedObject) -> bool { __x.base.eq(__y.base) }
}

impl equal_to<WasmCodePointer> {
    #[inline]
    pub unsafe fn call(self, __x: WasmCodePointer, __y: WasmCodePointer) -> bool { __x.eq(__y) }
}

impl equal_to<TransitionAndStoreElementParameters> {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const TransitionAndStoreElementParameters,
        __y: *const TransitionAndStoreElementParameters,
    ) -> bool {
        eq_transition_and_store_element_parameters(__x, __y)
    }
}

impl equal_to<TransitionAndStoreNonNumberElementParameters> {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const TransitionAndStoreNonNumberElementParameters,
        __y: *const TransitionAndStoreNonNumberElementParameters,
    ) -> bool {
        eq_transition_and_store_non_number_element_parameters(__x, __y)
    }
}

impl equal_to<TransitionAndStoreNumberElementParameters> {
    #[inline]
    pub unsafe fn call(
        self,
        __x: TransitionAndStoreNumberElementParameters,
        __y: TransitionAndStoreNumberElementParameters,
    ) -> bool {
        eq_transition_and_store_number_element_parameters(__x, __y)
    }
}

impl equal_to<AllocateParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const AllocateParameters, __y: *const AllocateParameters) -> bool {
        eq_allocate_parameters(__x, __y)
    }
}

impl equal_to<AssertNotNullParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const AssertNotNullParameters, __y: *const AssertNotNullParameters) -> bool {
        eq_assert_not_null_parameters(__x, __y)
    }
}

impl equal_to<AssertParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const AssertParameters, __y: *const AssertParameters) -> bool {
        eq_assert_parameters(__x, __y)
    }
}

impl equal_to<AtomicLoadParameters> {
    #[inline]
    pub unsafe fn call(self, __x: AtomicLoadParameters, __y: AtomicLoadParameters) -> bool {
        eq_atomic_load_parameters(__x, __y)
    }
}

impl equal_to<AtomicOpParameters> {
    #[inline]
    pub unsafe fn call(self, __x: AtomicOpParameters, __y: AtomicOpParameters) -> bool {
        eq_atomic_op_parameters(__x, __y)
    }
}

impl equal_to<AtomicStoreParameters> {
    #[inline]
    pub unsafe fn call(self, __x: AtomicStoreParameters, __y: AtomicStoreParameters) -> bool {
        eq_atomic_store_parameters(__x, __y)
    }
}

impl equal_to<BigIntOperationHint> {
    #[inline]
    pub unsafe fn call(self, __x: BigIntOperationHint, __y: BigIntOperationHint) -> bool { __x == __y }
}

impl equal_to<BigIntOperationParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const BigIntOperationParameters, __y: *const BigIntOperationParameters) -> bool {
        eq_bigint_operation_parameters(__x, __y)
    }
}

impl equal_to<BranchParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const BranchParameters, __y: *const BranchParameters) -> bool {
        common_operator::eq(__x, __y)
    }
}

impl equal_to<CallForwardVarargsParameters> {
    #[inline]
    pub unsafe fn call(self, __x: CallForwardVarargsParameters, __y: CallForwardVarargsParameters) -> bool {
        __x.eq(__y)
    }
}

impl equal_to<CallRuntimeParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const CallRuntimeParameters, __y: *const CallRuntimeParameters) -> bool {
        eq_call_runtime_parameters(__x, __y)
    }
}

impl equal_to<CheckBoundsParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const CheckBoundsParameters, __y: *const CheckBoundsParameters) -> bool {
        eq_check_bounds_parameters(__x, __y)
    }
}

impl equal_to<CheckFloat64HoleParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const CheckFloat64HoleParameters, __y: *const CheckFloat64HoleParameters) -> bool {
        eq_check_float64_hole_parameters(__x, __y)
    }
}

impl equal_to<CheckForMinusZeroMode> {
    #[inline]
    pub unsafe fn call(self, __x: CheckForMinusZeroMode, __y: CheckForMinusZeroMode) -> bool { __x == __y }
}

impl equal_to<CheckHomomorphicParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const CheckHomomorphicParameters, __y: *const CheckHomomorphicParameters) -> bool {
        eq_check_homomorphic_parameters(__x, __y)
    }
}

impl equal_to<CheckIfParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const CheckIfParameters, __y: *const CheckIfParameters) -> bool {
        eq_check_if_parameters(__x, __y)
    }
}

impl equal_to<CheckMapsParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const CheckMapsParameters, __y: *const CheckMapsParameters) -> bool {
        eq_check_maps_parameters(__x, __y)
    }
}

impl equal_to<CheckMinusZeroParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const CheckMinusZeroParameters, __y: *const CheckMinusZeroParameters) -> bool {
        eq_check_minus_zero_parameters(__x, __y)
    }
}

impl equal_to<CheckParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const CheckParameters, __y: *const CheckParameters) -> bool {
        eq_check_parameters(__x, __y)
    }
}

impl equal_to<CheckTaggedInputParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const CheckTaggedInputParameters, __y: *const CheckTaggedInputParameters) -> bool {
        eq_check_tagged_input_parameters(__x, __y)
    }
}

impl equal_to<CloneObjectParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const CloneObjectParameters, __y: *const CloneObjectParameters) -> bool {
        eq_clone_object_parameters(__x, __y)
    }
}

impl equal_to<ConstructForwardVarargsParameters> {
    #[inline]
    pub unsafe fn call(self, __x: ConstructForwardVarargsParameters, __y: ConstructForwardVarargsParameters) -> bool {
        __x.eq(__y)
    }
}

impl equal_to<ConstructParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const ConstructParameters, __y: *const ConstructParameters) -> bool {
        js_operator::eq(__x, __y)
    }
}

impl equal_to<ContextAccess> {
    #[inline]
    pub unsafe fn call(self, __x: *const ContextAccess, __y: *const ContextAccess) -> bool {
        eq_context_access(__x, __y)
    }
}

impl equal_to<CreateArrayIteratorParameters> {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const CreateArrayIteratorParameters,
        __y: *const CreateArrayIteratorParameters,
    ) -> bool {
        eq_create_array_iterator_parameters(__x, __y)
    }
}

impl equal_to<CreateArrayParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const CreateArrayParameters, __y: *const CreateArrayParameters) -> bool {
        eq_create_array_parameters(__x, __y)
    }
}

impl equal_to<CreateBoundFunctionParameters> {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const CreateBoundFunctionParameters,
        __y: *const CreateBoundFunctionParameters,
    ) -> bool {
        eq_create_bound_function_parameters(__x, __y)
    }
}

impl equal_to<CreateCollectionIteratorParameters> {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const CreateCollectionIteratorParameters,
        __y: *const CreateCollectionIteratorParameters,
    ) -> bool {
        eq_create_collection_iterator_parameters(__x, __y)
    }
}

impl equal_to<CreateFunctionContextParameters> {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const CreateFunctionContextParameters,
        __y: *const CreateFunctionContextParameters,
    ) -> bool {
        eq_create_function_context_parameters(__x, __y)
    }
}

impl equal_to<CreateGeneratorObjectParameters> {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const CreateGeneratorObjectParameters,
        __y: *const CreateGeneratorObjectParameters,
    ) -> bool {
        eq_create_generator_object_parameters(__x, __y)
    }
}

impl equal_to<CreateLiteralParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const CreateLiteralParameters, __y: *const CreateLiteralParameters) -> bool {
        eq_create_literal_parameters(__x, __y)
    }
}

impl equal_to<DefineNamedOwnPropertyParameters> {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const DefineNamedOwnPropertyParameters,
        __y: *const DefineNamedOwnPropertyParameters,
    ) -> bool {
        eq_define_named_own_property_parameters(__x, __y)
    }
}

impl equal_to<DeoptimizeParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const DeoptimizeParameters, __y: *const DeoptimizeParameters) -> bool {
        eq_deoptimize_parameters(*__x, *__y)
    }
}

impl equal_to<ElementAccess> {
    #[inline]
    pub unsafe fn call(self, __x: *const ElementAccess, __y: *const ElementAccess) -> bool {
        eq_element_access(__x, __y)
    }
}

impl equal_to<ElementsTransition> {
    #[inline]
    pub unsafe fn call(self, __x: *const ElementsTransition, __y: *const ElementsTransition) -> bool {
        eq_elements_transition(__x, __y)
    }
}

impl equal_to<ElementsTransitionWithMultipleSources> {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const ElementsTransitionWithMultipleSources,
        __y: *const ElementsTransitionWithMultipleSources,
    ) -> bool {
        eq_elements_transition_with_multiple_sources(__x, __y)
    }
}

impl equal_to<EmbeddedHintParameter> {
    #[inline]
    pub unsafe fn call(self, __x: *const EmbeddedHintParameter, __y: *const EmbeddedHintParameter) -> bool {
        eq_embedded_hint_parameter(__x, __y)
    }
}

impl equal_to<ExitMachineGraphParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const ExitMachineGraphParameters, __y: *const ExitMachineGraphParameters) -> bool {
        eq_exit_machine_graph_parameters(__x, __y)
    }
}

impl equal_to<FastApiCallParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const FastApiCallParameters, __y: *const FastApiCallParameters) -> bool {
        eq_fast_api_call_parameters(__x, __y)
    }
}

impl equal_to<FeedbackParameter> {
    #[inline]
    pub unsafe fn call(self, __x: *const FeedbackParameter, __y: *const FeedbackParameter) -> bool {
        eq_feedback_parameter(__x, __y)
    }
}

impl equal_to<FeedbackSource> {
    #[inline]
    pub unsafe fn call(self, __x: FeedbackSource, __y: FeedbackSource) -> bool { feedback_source::eq(__x, __y) }
}

impl equal_to<FieldAccess> {
    #[inline]
    pub unsafe fn call(self, __x: *const FieldAccess, __y: *const FieldAccess) -> bool { eq_field_access(__x, __y) }
}

impl equal_to<ForInParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const ForInParameters, __y: *const ForInParameters) -> bool {
        eq_for_in_parameters(__x, __y)
    }
}

impl equal_to<ForOfNextParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const ForOfNextParameters, __y: *const ForOfNextParameters) -> bool {
        eq_for_of_next_parameters(__x, __y)
    }
}

impl equal_to<FrameStateInfo> {
    #[inline]
    pub unsafe fn call(self, __x: *const FrameStateInfo, __y: *const FrameStateInfo) -> bool {
        eq_frame_state_info(__x, __y)
    }
}

impl equal_to<GetIteratorParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const GetIteratorParameters, __y: *const GetIteratorParameters) -> bool {
        eq_get_iterator_parameters(__x, __y)
    }
}

impl equal_to<GetTemplateObjectParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const GetTemplateObjectParameters, __y: *const GetTemplateObjectParameters) -> bool {
        eq_get_template_object_parameters(__x, __y)
    }
}

impl equal_to<GrowFastElementsParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const GrowFastElementsParameters, __y: *const GrowFastElementsParameters) -> bool {
        eq_grow_fast_elements_parameters(__x, __y)
    }
}

impl equal_to<IfValueParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const IfValueParameters, __y: *const IfValueParameters) -> bool {
        eq_if_value_parameters(__x, __y)
    }
}

impl equal_to<JSWasmCallParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const JSWasmCallParameters, __y: *const JSWasmCallParameters) -> bool {
        eq_js_wasm_call_parameters(__x, __y)
    }
}

impl equal_to<LoadDictionaryFieldParameters> {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const LoadDictionaryFieldParameters,
        __y: *const LoadDictionaryFieldParameters,
    ) -> bool {
        eq_load_dictionary_field_parameters(__x, __y)
    }
}

impl equal_to<LoadGlobalParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const LoadGlobalParameters, __y: *const LoadGlobalParameters) -> bool {
        eq_load_global_parameters(__x, __y)
    }
}

impl equal_to<LoadLaneParameters> {
    #[inline]
    pub unsafe fn call(self, __x: LoadLaneParameters, __y: LoadLaneParameters) -> bool {
        eq_load_lane_parameters(__x, __y)
    }
}

impl equal_to<LoadTransformParameters> {
    #[inline]
    pub unsafe fn call(self, __x: LoadTransformParameters, __y: LoadTransformParameters) -> bool {
        eq_load_transform_parameters(__x, __y)
    }
}

impl equal_to<LoadTrustedPointerParameters> {
    #[inline]
    pub unsafe fn call(self, __x: LoadTrustedPointerParameters, __y: LoadTrustedPointerParameters) -> bool {
        __x.eq(__y)
    }
}

impl equal_to<NamedAccess> {
    #[inline]
    pub unsafe fn call(self, __x: *const NamedAccess, __y: *const NamedAccess) -> bool { eq_named_access(__x, __y) }
}

impl equal_to<NewArgumentsElementsParameters> {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const NewArgumentsElementsParameters,
        __y: *const NewArgumentsElementsParameters,
    ) -> bool {
        eq_new_arguments_elements_parameters(__x, __y)
    }
}

impl equal_to<NumberOperationHint> {
    #[inline]
    pub unsafe fn call(self, __x: NumberOperationHint, __y: NumberOperationHint) -> bool { __x == __y }
}

impl equal_to<NumberOperationParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const NumberOperationParameters, __y: *const NumberOperationParameters) -> bool {
        eq_number_operation_parameters(__x, __y)
    }
}

impl equal_to<ObjectAccess> {
    #[inline]
    pub unsafe fn call(self, __x: *const ObjectAccess, __y: *const ObjectAccess) -> bool { eq_object_access(__x, __y) }
}

impl equal_to<ObjectStateInfo> {
    #[inline]
    pub unsafe fn call(self, __x: ObjectStateInfo, __y: ObjectStateInfo) -> bool { eq_u32_i32(__x.base, __y.base) }
}

impl equal_to<ParameterInfo> {
    #[inline]
    pub unsafe fn call(self, __x: *const ParameterInfo, __y: *const ParameterInfo) -> bool {
        eq_parameter_info(__x, __y)
    }
}

impl equal_to<PropertyAccess> {
    #[inline]
    pub unsafe fn call(self, __x: *const PropertyAccess, __y: *const PropertyAccess) -> bool {
        eq_property_access(__x, __y)
    }
}

impl equal_to<RegionObservability> {
    #[inline]
    pub unsafe fn call(self, __x: RegionObservability, __y: RegionObservability) -> bool { __x == __y }
}

impl equal_to<RelocatablePtrConstantInfo> {
    #[inline]
    pub unsafe fn call(self, __x: *const RelocatablePtrConstantInfo, __y: *const RelocatablePtrConstantInfo) -> bool {
        eq_relocatable_ptr_constant_info(__x, __y)
    }
}

impl equal_to<RpoNumber> {
    #[inline]
    pub unsafe fn call(self, __x: RpoNumber, __y: RpoNumber) -> bool { __x.eq(__y) }
}

impl equal_to<SLVerifierHintParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const SLVerifierHintParameters, __y: *const SLVerifierHintParameters) -> bool {
        eq_sl_verifier_hint_parameters(__x, __y)
    }
}

impl equal_to<ScopeInfoRef> {
    #[inline]
    pub unsafe fn call(self, __x: ScopeInfoRef, __y: ScopeInfoRef) -> bool { eq_scope_info_ref(__x, __y) }
}

impl equal_to<SelectParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const SelectParameters, __y: *const SelectParameters) -> bool {
        eq_select_parameters(__x, __y)
    }
}

impl equal_to<SetPrototypePropertiesParameters> {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const SetPrototypePropertiesParameters,
        __y: *const SetPrototypePropertiesParameters,
    ) -> bool {
        eq_set_prototype_properties_parameters(__x, __y)
    }
}

impl equal_to<SharedFunctionInfoRef> {
    #[inline]
    pub unsafe fn call(self, __x: SharedFunctionInfoRef, __y: SharedFunctionInfoRef) -> bool {
        eq_object_ref(__x.base.base, __y.base.base)
    }
}

impl equal_to<ShiftKind> {
    #[inline]
    pub unsafe fn call(self, __x: ShiftKind, __y: ShiftKind) -> bool { __x == __y }
}

impl equal_to<S128ImmediateParameter> {
    #[inline]
    pub unsafe fn call(self, __x: *const S128ImmediateParameter, __y: *const S128ImmediateParameter) -> bool {
        machine_operator::eq(__x, __y)
    }
}

impl equal_to<SparseInputMask> {
    #[inline]
    pub unsafe fn call(self, __x: *const SparseInputMask, __y: *const SparseInputMask) -> bool {
        eq_sparse_input_mask(__x, __y)
    }
}

impl equal_to<SpeculativeBigIntAsNParameters> {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const SpeculativeBigIntAsNParameters,
        __y: *const SpeculativeBigIntAsNParameters,
    ) -> bool {
        eq_speculative_bigint_as_n_parameters(__x, __y)
    }
}

impl equal_to<StackCheckKind> {
    #[inline]
    pub unsafe fn call(self, __x: StackCheckKind, __y: StackCheckKind) -> bool { __x == __y }
}

impl equal_to<StackSlotRepresentation> {
    #[inline]
    pub unsafe fn call(self, __x: StackSlotRepresentation, __y: StackSlotRepresentation) -> bool {
        eq_stack_slot_representation(__x, __y)
    }
}

impl equal_to<StoreGlobalParameters> {
    #[inline]
    pub unsafe fn call(self, __x: *const StoreGlobalParameters, __y: *const StoreGlobalParameters) -> bool {
        eq_store_global_parameters(__x, __y)
    }
}

impl equal_to<StoreLaneParameters> {
    #[inline]
    pub unsafe fn call(self, __x: StoreLaneParameters, __y: StoreLaneParameters) -> bool {
        eq_store_lane_parameters(__x, __y)
    }
}

impl equal_to<StorePairRepresentation> {
    #[inline]
    pub unsafe fn call(self, __x: *const StorePairRepresentation, __y: *const StorePairRepresentation) -> bool {
        eq_store_representation(
            __x as *const pair<StoreRepresentation, StoreRepresentation>,
            __y as *const pair<StoreRepresentation, StoreRepresentation>,
        )
    }
}

impl equal_to<StoreRepresentation> {
    #[inline]
    pub unsafe fn call(self, __x: StoreRepresentation, __y: StoreRepresentation) -> bool {
        machine_operator::eq_store_representation(__x, __y)
    }
}

impl equal_to<ToObjectMode> {
    #[inline]
    pub unsafe fn call(self, __x: ToObjectMode, __y: ToObjectMode) -> bool { __x == __y }
}

impl equal_to<TruncateKind> {
    #[inline]
    pub unsafe fn call(self, __x: TruncateKind, __y: TruncateKind) -> bool { __x == __y }
}

impl equal_to<turbofan_types::Type> {
    #[inline]
    pub unsafe fn call(self, __x: turbofan_types::Type, __y: turbofan_types::Type) -> bool { __x.eq(__y) }
}

impl equal_to<TypedObjectStateInfo> {
    #[inline]
    pub unsafe fn call(self, __x: TypedObjectStateInfo, __y: TypedObjectStateInfo) -> bool {
        eq_u32_machine_type(__x.base, __y.base)
    }
}

impl equal_to<TypedStateValueInfo> {
    #[inline]
    pub unsafe fn call(self, __x: *const TypedStateValueInfo, __y: *const TypedStateValueInfo) -> bool {
        eq_typed_state_value_info(__x, __y)
    }
}

impl equal_to<UseInfo> {
    #[inline]
    pub unsafe fn call(self, __x: *const UseInfo, __y: *const UseInfo) -> bool { use_info::eq(__x, __y) }
}

impl equal_to<WasmElementInfo> {
    #[inline]
    pub unsafe fn call(self, __x: *const WasmElementInfo, __y: *const WasmElementInfo) -> bool {
        eq_wasm_element_info(__x, __y)
    }
}

impl equal_to<WasmFieldInfo> {
    #[inline]
    pub unsafe fn call(self, __x: *const WasmFieldInfo, __y: *const WasmFieldInfo) -> bool {
        eq_wasm_field_info(__x, __y)
    }
}

impl equal_to<WasmTypeCheckConfig> {
    #[inline]
    pub unsafe fn call(self, __x: WasmTypeCheckConfig, __y: WasmTypeCheckConfig) -> bool {
        wasm_compiler_definitions::eq(__x, __y)
    }
}

impl equal_to<BlockIndex> {
    #[inline]
    pub unsafe fn call(self, __x: BlockIndex, __y: BlockIndex) -> bool { __x.eq(__y) }
}

impl equal_to<MemoryAddress> {
    #[inline]
    pub unsafe fn call(self, __x: MemoryAddress, __y: MemoryAddress) -> bool { __x.eq(__y) }
}

impl equal_to<OpIndex> {
    #[inline]
    pub unsafe fn call(self, __x: OpIndex, __y: OpIndex) -> bool { __x.eq(__y) }
}

impl equal_to<WasmMemoryAddress> {
    #[inline]
    pub unsafe fn call(self, __x: WasmMemoryAddress, __y: WasmMemoryAddress) -> bool { __x.eq(__y) }
}

impl equal_to<ObjectField> {
    #[inline]
    pub unsafe fn call(self, __x: ObjectField, __y: ObjectField) -> bool { __x.eq(__y) }
}

impl equal_to<regexp_bytecodes::Bytecode> {
    #[inline]
    pub unsafe fn call(self, __x: regexp_bytecodes::Bytecode, __y: regexp_bytecodes::Bytecode) -> bool { __x == __y }
}

impl equal_to<StackEntryWrapperCacheKey> {
    #[inline]
    pub unsafe fn call(self, __x: StackEntryWrapperCacheKey, __y: StackEntryWrapperCacheKey) -> bool { __x.eq(__y) }
}

impl equal_to<ValueType> {
    #[inline]
    pub unsafe fn call(self, __x: ValueType, __y: ValueType) -> bool { __x.eq(__y) }
}

impl EqualToVoid {
    #[inline]
    pub unsafe fn call_monostate(self, __t: monostate, __u: monostate) -> bool { variant::eq(__t, __u) }

    #[inline]
    pub unsafe fn call_binary_operation_hint(self, __t: BinaryOperationHint, __u: BinaryOperationHint) -> bool {
        __t == __u
    }

    #[inline]
    pub unsafe fn call_compare_operation_hint(self, __t: CompareOperationHint, __u: CompareOperationHint) -> bool {
        __t == __u
    }
}

impl less<u16> {
    #[inline]
    pub unsafe fn call(self, __x: u16, __y: u16) -> bool { __x < __y }
}

impl less<f64> {
    #[inline]
    pub unsafe fn call(self, __x: f64, __y: f64) -> bool { __x < __y }
}

impl less<string> {
    #[inline]
    pub unsafe fn call_string(self, __x: *const string, __y: *const string) -> bool {
        lt_strong_ordering_2(cmp(__x, __y), CmpUnspecifiedParam { _empty: 0 })
    }
}

impl less<string_view> {
    #[inline]
    pub unsafe fn call(self, __x: string_view, __y: string_view) -> bool {
        lt_strong_ordering_2(
            crate::lib::string_view::cmp::<i8, CharTraitsI8>(__x, __y),
            CmpUnspecifiedParam { _empty: 0 },
        )
    }
}

impl less<TupleValueNode> {
    #[inline]
    pub unsafe fn call(self, __x: *const TupleValueNode, __y: *const TupleValueNode) -> bool {
        lt_strong_ordering_2(cmp_value_node(__x, __y), CmpUnspecifiedParam { _empty: 0 })
    }
}

impl less<u32> {
    #[inline]
    pub unsafe fn call(self, __x: u32, __y: u32) -> bool { __x < __y }
}

impl less<usize> {
    #[inline]
    pub unsafe fn call(self, __x: usize, __y: usize) -> bool { __x < __y }
}

impl less<i32> {
    #[inline]
    pub unsafe fn call_builtin(self, __x: Builtin, __y: Builtin) -> bool { lt(__x, __y) }
}

impl less<ElementsKind> {
    #[inline]
    pub unsafe fn call(self, __x: ElementsKind, __y: ElementsKind) -> bool { (__x as i32) < __y as i32 }
}

impl less<OpIndex> {
    #[inline]
    pub unsafe fn call(self, __x: OpIndex, __y: OpIndex) -> bool { __x.lt(__y) }
}

impl less<PropertyKey> {
    #[inline]
    pub unsafe fn call(self, __x: PropertyKey, __y: PropertyKey) -> bool { __x.lt(__y) }
}

impl less<BigUnit> {
    #[inline]
    pub unsafe fn call(self, __x: BigUnit, __y: BigUnit) -> bool { __x.lt(__y) }
}

impl less<NonblockingPriorityUnit> {
    #[inline]
    pub unsafe fn call(self, __x: NonblockingPriorityUnit, __y: NonblockingPriorityUnit) -> bool { __x.lt(__y) }
}

impl LessVoid {
    #[inline]
    pub unsafe fn call_elements_kind(self, __t: ElementsKind, __u: ElementsKind) -> bool { (__t as i32) < __u as i32 }

    #[inline]
    pub unsafe fn call_accessor_pair(self, __t: Tagged<AccessorPair>, __u: Tagged<AccessorPair>) -> bool {
        __t.base.base.lt(__u.base.base)
    }

    #[inline]
    pub unsafe fn call_smi(self, __t: TaggedSmi, __u: TaggedSmi) -> bool { __t.base.lt(__u.base) }

    #[inline]
    pub unsafe fn call_heap_object_ref(self, __t: HeapObjectRef, __u: HeapObjectRef) -> bool {
        heap_refs::lt(__t.base, __u.base)
    }

    #[inline]
    pub unsafe fn call_map_ref(self, __t: MapRef, __u: MapRef) -> bool { heap_refs::lt(__t.base.base, __u.base.base) }

    #[inline]
    pub unsafe fn call_rpo_number(self, __t: RpoNumber, __u: RpoNumber) -> bool { __t.lt(__u) }

    #[inline]
    pub unsafe fn call_variable(self, __t: Variable, __u: Variable) -> bool { __t.lt(__u) }

    #[inline]
    pub unsafe fn call_op_index(self, __t: OpIndex, __u: OpIndex) -> bool { __t.lt(__u) }

    #[inline]
    pub unsafe fn call_property_key(self, __t: PropertyKey, __u: PropertyKey) -> bool { __t.lt(__u) }

    #[inline]
    pub unsafe fn call_u32(self, __t: u32, __u: u32) -> bool { __t < __u }
}

impl greater<i32> {
    #[inline]
    pub unsafe fn call(self, __x: i32, __y: i32) -> bool { __x > __y }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct logical_not {
    pub _empty: u8,
}

impl logical_not {
    #[inline]
    pub unsafe fn call(self, __x: usize) -> bool { __x == 0 }
}

impl RangesLess {
    #[inline]
    pub unsafe fn call_isize(self, __t: isize, __u: isize) -> bool { __t < __u }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reference_wrapper {
    pub __f: *mut Provider,
}

impl reference_wrapper {
    #[inline]
    pub unsafe fn new(__u: *mut Provider) -> Self {
        let f = __u;
        Self { __f: f }
    }

    /// access
    #[inline]
    pub unsafe fn to_provider_ref(self) -> *mut Provider { self.__f }
}

#[inline]
pub unsafe fn ref_(__t: *mut Provider) -> reference_wrapper { reference_wrapper::new(__t) }

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/copies/lib/functional.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
