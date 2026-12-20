// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/invoke.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::v8_inspector::V8StackTraceId;
use crate::include::v8_local_handle::MaybeLocal;
use crate::include::v8_platform::JobDelegate;
use crate::include::v8_unwinder::MemoryRange;
use crate::include::v8_value::Value;
use crate::lib::__algorithm::all_of::{
    __all_of_3e0a_Lambda, __all_of_6fb8_Lambda, __all_of_7852_Lambda, __all_of_7e2e_Lambda, __all_of_Lambda,
    __all_of_e494_Lambda,
};
use crate::lib::__algorithm::comp::{__Cr___less_9257e, __equal_to};
use crate::lib::__algorithm::find::{__find_generic_288f_Lambda, __find_generic_715b_Lambda, __find_generic_Lambda};
use crate::lib::__algorithm::ranges_max_element::__max_element_call_isize_array_ref_identity_less_Lambda;
use crate::lib::__algorithm::ranges_upper_bound::__upper_bound_call_7e34_Lambda;
use crate::lib::__functional::bind_front::__bind_front_t;
use crate::lib::__functional::operations::{__Cr_equal_to_ba65a, __Cr_less_8c751};
use crate::lib::__functional::perfect_forward::__perfect_forward_impl;
use crate::lib::__functional::ranges_operations::less;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    unique_ptr_CompilationEventCallback, unique_ptr_CpuProfile, unique_ptr_DictionaryValue, unique_ptr_HeapSnapshot,
    unique_ptr_array_PersistentNode_256,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__ranges::transform_view::{ranges_transform_view_iota_view_i32_i32_Lambda_7d220, transform_view};
use crate::lib::__string::char_traits::{char_traits_i8, char_traits_u16};
use crate::lib::__tree::{__tree_const_iterator_const_Block_ptr_9e07, __tree_const_iterator_u8_7503};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__type_traits::invoke::{
    __invoke_fn_ref_T_T_T_T_88, __invoke_void_return_wrapper, __invoke_void_return_wrapper_V_Word32_0,
    __invoke_void_return_wrapper_void_1,
};
use crate::lib::__utility::pair::{pair, pair_Node_ptr_ZoneCompactSet_MapRef};
use crate::lib::__variant::monostate::monostate;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{result_03af,
result_OwnedRelativeTo_TemporalError, result_a136, result_a482, result_c981, result_d01c, result_unique_ptr_Instant_TemporalError};
use crate::lib::tuple::{
    __Cr___tuple_impl_03b83, __Cr_tuple_39ed7, tuple_Block_ptr_ref_Block_ptr_ref, tuple_ConstOrV_Smi_Tagged_Smi,
    tuple_Label_ptr_ZoneVector_u8, tuple_MapRef_ref_OptionalObjectRef_ref, tuple_StandardCharacterSet_Label_ptr,
    tuple_V_Float64, tuple_V_Object_0ee8, tuple_V_Object_7238, tuple_V_Object_V_Word32_V_Word32,
    tuple_V_Object_V_Word64_V_Word32, tuple_V_Word32, tuple_V_Word32_V_Word32, tuple_V_Word64, tuple_ValueNode_ptr_i32,
    tuple_c903, tuple_i16_i16_586d, tuple_i16_i16_8909, tuple_i16_i16_u16_50c0, tuple_i16_i16_u16_i32_318b,
    tuple_i16_i16_u16_u16_381b, tuple_i16_i16_u16_u32_186c, tuple_i16_i16_u32_u32_35e8, tuple_u16_StackCheckFlag,
    tuple_u16_i32, tuple_u16_u16, tuple_u16_u16_u16_Label_ptr,
};
use crate::lib::variant::{
    __alt, __alt_0_Ok__OwnedRelativeTo, __alt_0_Ok__string, __alt_0_Ok__unique_ptr_Duration,
    __alt_0_Ok__unique_ptr_Instant, __alt_0_Ok__unique_ptr_ParsedDate, __alt_0_Ok__unique_ptr_ParsedDateTime,
    __alt_0_Ok__unique_ptr_PlainDate, __alt_0_Ok__unique_ptr_PlainDateTime, __alt_0_Ok__unique_ptr_PlainMonthDay,
    __alt_0_Ok__unique_ptr_PlainTime, __alt_0_Ok__unique_ptr_PlainYearMonth, __alt_0_Ok__unique_ptr_Provider,
    __alt_0_Ok__unique_ptr_ZonedDateTime, __alt_0_cfa0, __convert_to_bool, __dtor___destroy_Lambda, __traits_271a,
    __traits_2af9, __traits_35c4, __traits_5836, __traits_6db2, __traits_72b8, __traits_75ce, __traits_83c0,
    __traits_93c5, __traits_96c0, __traits_Ok__string_Err__TemporalError, __traits_a032, __traits_b1dd, __traits_d2d6,
    __variant___value_visitor,
};
use crate::src::api::api::Isolate_RetryCustomAllocate_Lambda;
use crate::src::base::container_utils::{
    all_equal_Uses_Node_ptr_Lambda, all_equal_Vector_const_OpIndex_Lambda, all_of_Vector_const_bool_Lambda,
};
use crate::src::base::iterator::{
    TupleIterator_const_MapRef_ptr_33e1_op_deref_Lambda, TupleIterator_const_MapRef_ptr_33e1_op_inc_Lambda,
    TupleIterator_op_deref_Lambda, TupleIterator_op_inc_Lambda,
};
use crate::src::baseline::baseline_compiler::{
    BaselineCompiler_VisitLogicalNot_Lambda, BaselineCompiler_VisitTestNull_Lambda,
    BaselineCompiler_VisitTestReferenceEqual_Lambda, BaselineCompiler_VisitTestUndefined_Lambda,
    BaselineCompiler_VisitToBooleanLogicalNot_Lambda,
};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::compiler::TurbofanCompilationJob;
use crate::src::codegen::interface_descriptors::Construct_WithFeedbackDescriptor;
use crate::src::codegen::label::{Label, Label_Distance};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{TNode, TNode_Number, UintPtrT, Word32T};
use crate::src::codegen::x64::register_x64::Register;
use crate::src::common::globals::{ExternalArrayType, IsStaticFlag, VariableMode};
use crate::src::common::operation::Operation;
use crate::src::compiler::access_info::AccessInfoFactory_ComputeAccessorDescriptorAccessInfo_Lambda;
use crate::src::compiler::backend::instruction::{
    Instruction, InstructionOperand, InstructionSequence_ComputeAssemblyOrder_Lambda, RpoNumber,
};
use crate::src::compiler::backend::instruction_scheduler::{
    InstructionScheduler_Schedule_Lambda_332, InstructionScheduler_Schedule_Lambda_338,
    InstructionScheduler_Schedule_Lambda_350,
};
use crate::src::compiler::backend::register_allocator::{
    AreUseIntervalsIntersectingVector_Lambda, LifetimePosition,
    LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3366,
    LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3369, LinearScanAllocator_InactiveLiveRangeOrdering,
    LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3439,
    LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3452, LiveRange, LiveRangeOrdering,
    LiveRange_FirstSearchIntervalForPosition_Lambda, LiveRange_NextEndAfter_Lambda,
    LiveRange_NextRegisterPosition_Lambda, LiveRange_NextStartAfter_Lambda,
    LiveRange_NextUsePositionRegisterIsBeneficial_Lambda, LiveRange_NextUsePositionSpillDetrimental_Lambda,
    LiveRange_NextUsePosition_Lambda, LiveRange_SplitAt_Lambda_405, LiveRange_SplitAt_Lambda_433,
    LiveRange_SplitAt_Lambda_439, OperandAssigner_AssignSpillSlots_Lambda, SpillRange, TopLevelLiveRange,
    TopLevelLiveRange_AddUsePosition_Lambda, TopLevelLiveRange_GetChildCovers_Lambda, UseInterval, UsePosition,
};
use crate::src::compiler::backend::simd_shuffle::SimdSwizzle_AllInRangeOrTopBitSet_Lambda;
use crate::src::compiler::backend::x64::code_generator_x64::SetupSimd256ImmediateInRegister_Lambda;
use crate::src::compiler::backend::x64::instruction_selector_x64::{
    InstructionSelector_VisitS256Const_Lambda_1226, InstructionSelector_VisitS256Const_Lambda_1231,
};
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::compiler::escape_analysis::{EffectGraphReducer_Reduction, EscapeAnalysis_ctor_Lambda};
use crate::src::compiler::graph_assembler::{
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_773, ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_800,
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_837, ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_860,
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_887, ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_893,
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_814,
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_815,
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_850,
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_854,
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_877,
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_881,
    ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_927,
    ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_939,
    ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_958,
    ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_964,
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_629, ArrayBufferViewAccessBuilder_BuildLength_Lambda_678,
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_700, ArrayBufferViewAccessBuilder_BuildLength_Lambda_724,
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_752, ArrayBufferViewAccessBuilder_BuildLength_Lambda_758,
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_693,
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_694,
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_713,
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_718,
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_741,
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_746,
    ArrayBufferViewAccessBuilder_TryComputeStaticElementShift_Lambda,
    ArrayBufferViewAccessBuilder_TryComputeStaticElementSize_Lambda,
    ArrayBufferViewAccessBuilder_maybe_rab_gsab_Lambda, JSGraphAssembler_JSCallRuntime1_Lambda,
    JSGraphAssembler_JSCallRuntime2_Lambda,
};
use crate::src::compiler::heap_refs::{
    AnyMapIsHeapNumber_Lambda, HeapObjectRef, InstanceSizeWithMinSlack_Lambda, InternalizedStringRef, JSFunctionRef,
    MapRef, NameRef, ObjectRef, OptionalRef,
};
use crate::src::compiler::js_call_reducer::{
    IteratingArrayBuiltinHelper_ctor_Lambda, IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1451,
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1452,
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1497,
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeEverySome_Lambda,
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFilter_Lambda,
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFind_Lambda,
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeForEach_Lambda,
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2762,
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2766,
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeMap_Lambda,
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2119,
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2120,
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2123,
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2124,
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2143,
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2168,
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1842,
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1982,
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_2011, JSCallReducerAssembler_CopyNode_Lambda,
    JSCallReducerAssembler_For1ZeroUntil_Lambda_389, JSCallReducerAssembler_For1ZeroUntil_Lambda_392,
    JSCallReducerAssembler_ForZeroUntil_Lambda_305, JSCallReducerAssembler_ForZeroUntil_Lambda_308,
    JSCallReducerAssembler_Forever_Lambda, JSCallReducerAssembler_JSCall2_Lambda,
    JSCallReducerAssembler_JSCall3_Lambda, JSCallReducerAssembler_JSCall4_Lambda,
    JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5892,
    JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5901,
    JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1252,
    JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1253,
    JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1255,
    JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1261,
    JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1286,
    JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1287,
    JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1289,
    JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1293,
    JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1129,
    JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1130,
    JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1176,
    JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1177,
    JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1190,
    JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1326,
    JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1327,
    JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1341,
    JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1342,
    JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1349,
    JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1350,
    JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1359,
    JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1360,
    JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1368,
    JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1369,
    JSCallReducerAssembler_ReduceStringPrototypeStartsWith_Lambda,
    JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1008,
    JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1009,
    JSCallReducerAssembler_ThrowIfNotCallable_Lambda, JSCallReducerAssembler_ctor_Lambda,
    JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8729,
    JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8730,
    JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8819,
    JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8820,
    PromiseBuiltinReducerAssembler_CallPromiseExecutor_Lambda, PromiseBuiltinReducerAssembler_CallPromiseReject_Lambda,
    PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2887,
    PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2932,
    PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2934,
};
use crate::src::compiler::js_native_context_specialization::{
    JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4063,
    JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4085,
    JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4169,
    JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4336,
    JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4339,
    JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4340,
    JSNativeContextSpecialization_RemoveImpossibleMaps_Lambda,
};
use crate::src::compiler::js_operator::{hash_value_Lambda, op_shl_Lambda};
use crate::src::compiler::js_type_hint_lowering::JSTypeHintLowering_BuildDeoptIfFeedbackIsInsufficient_Lambda;
use crate::src::compiler::js_typed_lowering::{
    JSTypedLowering_ReduceJSLoadContext_Lambda_1665, JSTypedLowering_ReduceJSLoadContext_Lambda_1666,
    JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1670,
    JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1703,
    JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1680,
    JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1685,
    JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1689,
    JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1694,
    JSTypedLowering_ReduceJSStoreContext_Lambda_1759, JSTypedLowering_ReduceJSStoreContext_Lambda_1763,
    JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1767,
    JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1772,
};
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::load_elimination::LoadElimination_FieldInfo;
use crate::src::compiler::map_inference::{
    MapInference_AllOfInstanceTypesAre_Lambda, MapInference_AllOfInstanceTypesUnsafe_Lambda,
    MapInference_AnyOfInstanceTypesAre_Lambda, MapInference_AnyOfInstanceTypesUnsafe_Lambda,
    MapInference_RelyOnMapsHelper_Lambda,
};
use crate::src::compiler::node::{Node, Node_Uses_const_iterator};
use crate::src::compiler::pipeline::{
    Pipeline_NewBytecodeHandlerCompilationJobTSA_Lambda, Pipeline_NewBytecodeHandlerCompilationJob_Lambda,
    Pipeline_NewCSLinkageCodeStubBuiltinCompilationJob_Lambda,
    Pipeline_NewJSLinkageCodeStubBuiltinCompilationJob_Lambda,
};
use crate::src::compiler::property_access_builder::PropertyAccessBuilder_TryFoldLoadConstantDataField_Lambda;
use crate::src::compiler::turboshaft::assembler::{
    Assembler_728f, Assembler_728f_SplitEdge_Lambda, Assembler_GraphVisitor_46d9_SplitEdge_Lambda,
    Assembler_GraphVisitor_5b86_SplitEdge_Lambda, Assembler_GraphVisitor_bef9,
    Assembler_GraphVisitor_bef9_SplitEdge_Lambda, Assembler_GraphVisitor_c47c, EmitProjectionReducer_511d,
    ResolveAll_4247_Lambda, ResolveAll_4e1a_Lambda, ResolveAll_508f_Lambda, ResolveAll_6626_Lambda,
    ResolveAll_8ce9_Lambda, ResolveAll_929e_Lambda, ResolveAll_Lambda, ResolveAll_ba01_Lambda, ResolveAll_baf8_Lambda,
    ResolveAll_dc3b_Lambda, ResolveAll_f399_Lambda,
};
use crate::src::compiler::turboshaft::graph::{Block, Graph, Graph_BlockOf_Lambda_686, Graph_BlockOf_Lambda_691};
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_256;
use crate::src::compiler::turboshaft::index::{
    ConstOrV, ConstOrV_Float64_f64, ConstOrV_Word32_u32, ConstOrV_Word64_usize, OpIndex, V, WordWithBits,
};
use crate::src::compiler::turboshaft::machine_lowering_reducer::{
    MachineLoweringReducer_d739_CreateSubstring_Lambda_2904, MachineLoweringReducer_d739_CreateSubstring_Lambda_2915,
    MachineLoweringReducer_d739_ReduceDoubleArrayMinMax_Lambda, MachineLoweringReducer_d739_ReduceNewArray_Lambda,
    MachineLoweringReducer_d739_ReduceStringLocaleCompareIntl_Lambda_3259,
};
use crate::src::compiler::turboshaft::memory_optimization_reducer::ValueNeedsWriteBarrier_Lambda;
use crate::src::compiler::turboshaft::operations::{EffectHandler, IsUnlikelySuccessor_Lambda, SwitchOp_Case};
use crate::src::compiler::turboshaft::phase::{
    PrintTurboshaftGraphForTurbolizer_Lambda_101, PrintTurboshaftGraphForTurbolizer_Lambda_74,
    PrintTurboshaftGraphForTurbolizer_Lambda_82, PrintTurboshaftGraphForTurbolizer_Lambda_93,
};
use crate::src::compiler::turboshaft::turbolev_frontend_pipeline::NormalizePhaseName_Lambda_61;
use crate::src::compiler::turboshaft::type_inference_analysis::{
    TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_414, TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_415,
};
use crate::src::compiler::turboshaft::type_inference_reducer::{
    TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_245, TypeInferenceReducer_RefineTypesAfterBranch_Lambda_245,
};
use crate::src::compiler::turboshaft::typer::{
    FloatOperationTyper_Add_Lambda, FloatOperationTyper_Divide_Lambda, FloatOperationTyper_Max_Lambda,
    FloatOperationTyper_Min_Lambda, FloatOperationTyper_Multiply_Lambda, FloatOperationTyper_Power_Lambda,
    FloatOperationTyper_ProductSet_Lambda_496, FloatOperationTyper_ProductSet_Lambda_499,
    FloatOperationTyper_Set_Lambda_427, FloatOperationTyper_Set_Lambda_430, FloatOperationTyper_Subtract_Lambda,
};
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::GetWindows_Lambda;
use crate::src::compiler::turboshaft::wasm_wrappers::{
    WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_675,
    WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_695,
};
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher_ScheduleIdleTaskFromAnyThread_Lambda;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::{
    OptimizingCompileInputQueue_FlushJobsForIsolate_Lambda, OptimizingCompileInputQueue_HasJobForIsolate_Lambda,
    OptimizingCompileInputQueue_Prioritize_Lambda_397, OptimizingCompileInputQueue_Prioritize_Lambda_407,
};
use crate::src::copies::base::once::{CallOnce_1bec_Lambda, CallOnce_Lambda};
use crate::src::copies::lib::__functional::operations::logical_not_usize;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::HashtableFreeFunctionsAccess_EraseIf_Lambda_5511_Lambda;
use crate::src::debug::debug::{
    Debug_ClearAllBreakPoints_Lambda, Debug_ClearAllDebuggerHints_Lambda, Debug_OnException_Lambda,
    Debug_RemoveAllCoverageInfos_Lambda,
};
use crate::src::debug::debug_interface::{
    GetPrivateMembers_Lambda_292, GetPrivateMembers_Lambda_295, GetPrivateMembers_Lambda_314,
    GetPrivateMembers_Lambda_359,
};
use crate::src::debug::debug_scopes::{
    ScopeIterator_DeclaresLocals_Lambda, ScopeIterator_GetVariableInfo_Lambda, ScopeIterator_ScopeObject_Lambda,
    ScopeIterator_ScopeType,
};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::diagnostics::basic_block_profiler::op_shl_Lambda_286;
use crate::src::diagnostics::unwinder::PCIsInCodePages_Lambda;
use crate::src::execution::isolate::{Isolate, Isolate_CompactMicrotaskQueues_Lambda, Isolate_PromiseHandler};
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::flags::flags::{FindFlagByPointer_Lambda, GetFlagByName_Lambda};
use crate::src::flags::flags_impl::Flag;
use crate::src::handles::global_handles::GlobalHandles_PostGarbageCollectionProcessing_Lambda;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::handles::traced_handles::ConservativeTracedHandlesNodeScanner_TryFindNode_Lambda;
use crate::src::heap::allocation_observer::{
    AllocationCounter_AllocationObserverCounter, AllocationCounter_InvokeAllocationObservers_Lambda,
    AllocationCounter_RemoveAllocationObserver_Lambda,
};
use crate::src::heap::base::worklist::Worklist_Local;
use crate::src::heap::cppgc_internal::free_list::{FreeList_Entry, FreeList_IsEmpty_Lambda};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::object_allocator::{
    ObjectAllocator_OutOfLineAllocateImpl_Lambda_184, ObjectAllocator_OutOfLineAllocateImpl_Lambda_221,
};
use crate::src::heap::cppgc_internal::persistent_node::PersistentRegionBase_Iterate_Lambda;
use crate::src::heap::cppgc_internal::prefinalizer_handler::{PreFinalizer, PreFinalizerHandler_InvokePreFinalizers_Lambda};
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSet_RememberedInConstructionObjects_Reset_Lambda;
use crate::src::heap::cppgc_internal::stats_collector::StatsCollector_AllocationObserver;
use crate::src::heap::cppgc_internal::sweeper::{
    PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_932, Sweeper_SweeperImpl_FinishIfOutOfWork_Lambda, SweepingState,
};
use crate::src::heap::gc_callbacks::{
    GCCallbacksInSafepoint_CallbackData, GCCallbacksInSafepoint_FindCallback_Lambda, GCCallbacks_CallbackData,
    GCCallbacks_FindCallback_Lambda,
};
use crate::src::heap::heap::{Heap, Heap_AllocateExternalBackingStore_Lambda, Heap_CollectGarbageWithRetry_Lambda};
use crate::src::heap::heap_allocator::HeapAllocator_AllocateRawSlowPath_Lambda;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::mark_compact::{
    MarkCompactCollector_ClearFlushedJsFunctions_Lambda, MarkCompactCollector_ClearNonLiveReferences_Lambda_2835,
    MarkCompactCollector_ClearNonLiveReferences_Lambda_2864, MarkCompactCollector_ClearNonLiveReferences_Lambda_2875,
    MarkCompactCollector_ClearNonLiveReferences_Lambda_2896, MarkCompactCollector_ClearNonLiveReferences_Lambda_2911,
    MarkCompactCollector_ClearNonLiveReferences_Lambda_2925, MarkCompactCollector_ClearNonLiveReferences_Lambda_2968,
    MarkCompactCollector_ClearNonLiveReferences_Lambda_2976, MarkCompactCollector_ClearNonLiveReferences_Lambda_2988,
    MarkCompactCollector_ClearNonLiveReferences_Lambda_3000, MarkCompactCollector_ClearNonLiveReferences_Lambda_3021,
    MarkCompactCollector_ClearNonLiveReferences_Lambda_3042, MarkCompactCollector_ClearNonLiveReferences_Lambda_3063,
    MarkCompactCollector_ClearNonLiveReferences_Lambda_3102, MarkCompactCollector_ClearNonLiveReferences_Lambda_3121,
    MarkCompactCollector_ClearNonLiveReferences_Lambda_3130, MarkCompactCollector_ClearNonLiveReferences_Lambda_3138,
    MarkCompactCollector_EvacuatePrologue_Lambda, MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3301,
    MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3372, MarkCompactCollector_FlushSFI_Lambda,
    MarkCompactCollector_ProcessJSWeakRefs_Lambda, ParallelItem,
};
use crate::src::heap::marking_worklist::{
    ContextWorklistPair, MarkingWorklists_IsEmpty_Lambda, MarkingWorklists_Local_PopContext_Lambda_228,
    MarkingWorklists_Local_PopContext_Lambda_246, MarkingWorklists_Local_ShareWork_Lambda,
    MarkingWorklists_Local_ctor_Lambda, MarkingWorklists_Print_Lambda,
};
use crate::src::heap::memory_measurement::{
    MemoryMeasurement_ScheduleGCTask_Lambda, MemoryMeasurement_ScheduleReportingTask_Lambda,
};
use crate::src::heap::memory_pool::{
    MemoryPool_LargePagePoolImpl_Add_Lambda, MemoryPool_LargePagePoolImpl_ReleaseUpTo_Lambda,
    MemoryPool_PoolImpl_ReleaseUpTo_Lambda, MemoryPool_PooledVirtualMemory, PooledPage,
};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::scavenger::{
    ScavengerCollector_CollectGarbage_Lambda_1873, ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222,
};
use crate::src::ic::ic::KeyedStoreIC_UpdateStoreElement_Lambda;
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_console::{V8Console_ProfileEnd_Lambda, V8Console_Profile_Lambda};
use crate::src::inspector::v8_console_message::{
    V8ConsoleMessageStorage_addMessage_Lambda, V8ConsoleMessageStorage_clear_Lambda,
};
use crate::src::inspector::v8_debugger::{
    V8Debugger_BreakOnInstrumentation_Lambda_670, V8Debugger_BreakOnInstrumentation_Lambda_680,
    V8Debugger_BreakOnInstrumentation_Lambda_699, V8Debugger_IsFunctionBlackboxed_Lambda,
    V8Debugger_ScriptCompiled_Lambda, V8Debugger_ShouldBeSkipped_Lambda, V8Debugger_ShouldEnterFunction_Lambda,
    V8Debugger_asyncParentFor_Lambda, V8Debugger_captureStackTrace_Lambda, V8Debugger_disable_Lambda,
    V8Debugger_handleProgramBreak_Lambda_528, V8Debugger_handleProgramBreak_Lambda_552,
    V8Debugger_handleProgramBreak_Lambda_564, V8Debugger_handleProgramBreak_Lambda_574,
    V8Debugger_quitMessageLoopIfAgentsFinishedInstrumentation_Lambda,
};
use crate::src::inspector::v8_debugger_agent_impl::{
    V8DebuggerAgentImpl_CachedScript, V8DebuggerAgentImpl_disassembleWasmModule_Lambda,
    V8DebuggerAgentImpl_getScriptSource_Lambda,
};
use crate::src::inspector::v8_inspector_impl::{
    V8InspectorImpl_contextCollected_Lambda, V8InspectorImpl_contextCreated_Lambda,
    V8InspectorImpl_resetContextGroup_Lambda,
};
use crate::src::inspector::v8_inspector_session_impl::{
    V8InspectorSessionImpl, V8InspectorSessionImpl_discardInjectedScripts_Lambda,
    V8InspectorSessionImpl_releaseObjectGroup_Lambda, V8InspectorSessionImpl_reportAllContexts_Lambda,
    V8InspectorSessionImpl_setCustomObjectFormatterEnabled_Lambda,
};
use crate::src::inspector::v8_runtime_agent_impl::{
    V8RuntimeAgentImpl_addBinding_Lambda, V8RuntimeAgentImpl_bindingCallback_Lambda, V8RuntimeAgentImpl_reset_Lambda,
    V8RuntimeAgentImpl_restore_Lambda,
};
use crate::src::interpreter::bytecode_flags_and_tokens::TestTypeOfFlags_LiteralFlag;
use crate::src::interpreter::bytecode_operands::OperandScale;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::interpreter::interpreter::Interpreter_Initialize_Lambda;
use crate::src::json::json_parser::{JsonParser_GetNextNonWhitespaceToken_Lambda, JsonParser_ScanJsonPropertyKey_Lambda};
use crate::src::maglev::maglev_assembler::{
    MaglevAssembler, MaglevAssembler_ValueIsCompressed, MapCompare, PushArgumentsForBuiltin_41fe_Lambda,
    PushArgumentsForBuiltin_8678_Lambda, PushArgumentsForBuiltin_Lambda, ZoneLabelRef,
};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_cse::HashNode_Lambda;
use crate::src::maglev::maglev_graph::MaglevLoopPeelInfo;
use crate::src::maglev::maglev_graph_builder::{
    AllOfInstanceTypesAre_Lambda, AllOfInstanceTypesUnsafe_Lambda, MaglevGraphBuilder,
    MaglevGraphBuilder_BuildCallKnownJSFunction_Lambda_11115, MaglevGraphBuilder_BuildCallKnownJSFunction_Lambda_11137,
    MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11233,
    MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11238,
    MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11242,
    MaglevGraphBuilder_BuildCollectionIteratorStep_Lambda_call_Lambda,
    MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5284,
    MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5333,
    MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5337, MaglevGraphBuilder_Lambda_1172,
    MaglevGraphBuilder_Lambda_1182, MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4926,
    MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4938,
    MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4942,
    MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5167,
    MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5189,
    MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5194,
    MaglevGraphBuilder_TryBuildNewConsString_Lambda_1950, MaglevGraphBuilder_TryBuildNewConsString_Lambda_1955,
    MaglevGraphBuilder_TryBuildNewConsString_Lambda_1956,
    MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1958,
    MaglevGraphBuilder_TryReduceArrayForEach_Lambda_7844, MaglevGraphBuilder_TryReduceArrayForEach_Lambda_7855,
    MaglevGraphBuilder_TryReduceArrayIteratingBuiltin_Lambda_call_Lambda_call_Lambda,
    MaglevGraphBuilder_TryReduceArrayMap_Lambda_7908, MaglevGraphBuilder_TryReduceArrayMap_Lambda_7922,
    MaglevGraphBuilder_TryReduceArrayMap_Lambda_7929, MaglevGraphBuilder_TryReduceArrayMap_Lambda_7943,
    MaglevGraphBuilder_TryReduceArrayPrototypeSort_Lambda_9693,
    MaglevGraphBuilder_TryReduceCollectionIteratorPrototypeNext_Lambda,
    MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12952,
    MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12957,
    MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12964,
    MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11479,
    MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11487,
    MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11496,
    MaglevGraphBuilder_TryReduceGetIterator_Lambda_15920, MaglevGraphBuilder_TryReduceGetIterator_Lambda_15926,
    MaglevGraphBuilder_TryReduceGetIterator_Lambda_15929, MaglevGraphBuilder_TryReduceGetIterator_Lambda_15960,
    MaglevGraphBuilder_TryReduceGetIterator_Lambda_call_Lambda_15953,
    MaglevGraphBuilder_TryReduceGetIterator_Lambda_call_Lambda_15956,
    MaglevGraphBuilder_TryReduceReflectGet_Lambda_10595, MaglevGraphBuilder_TryReduceReflectGet_Lambda_10598,
    MaglevGraphBuilder_TryReduceReflectGet_Lambda_10611, MaglevGraphBuilder_TryReduceReflectHas_Lambda_10628,
    MaglevGraphBuilder_TryReduceReflectHas_Lambda_10631, MaglevGraphBuilder_TryReduceReflectHas_Lambda_10635,
    MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3169, MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3172,
    MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3176, MaglevGraphBuilder_VisitDefineKeyedOwnProperty_Lambda,
    MaglevGraphBuilder_VisitJumpLoop_Lambda, MaglevGraphBuilder_VisitSetKeyedProperty_Lambda,
    MaglevGraphBuilder_VisitSetPrivateField_Lambda, Subgraph_MaglevGraphBuilder,
    maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_45e06,
    maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_b30ee,
    maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_f07b9,
    maglev_MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1964_23bda,
    maglev_MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1964_59f3d,
    maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_2d407,
    maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_d8846,
    maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_edef0,
    maglev_MaglevGraphBuilder_TryReduceArrayPrototypeSort_Lambda_call_Lambda_9772_a28de,
};
use crate::src::maglev::maglev_graph_optimizer::{
    MaglevGraphOptimizer, MaglevGraphOptimizer_VisitCall_Lambda_1724, Subgraph_MaglevGraphOptimizer,
};
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects_WritesContextSlotOffset_Lambda;
use crate::src::maglev::maglev_ir::{
    AssertCondition, AssertInt32, AssertPeeled, BigIntBinaryOperation, BigIntCompare,
    BuiltinStringPrototypeCharCodeOrCodePointAt_Mode, CallBuiltin_stack_args_Lambda,
    CallWithSpread_args_no_spread_Lambda, CheckDetectableCallable, CheckDynamicValue, CheckFloat64SameValue,
    CheckInstanceType, CheckInt32Condition, CheckJSDataViewBounds, CheckJSReceiverOrNullOrUndefined,
    CheckMapsWithMigration, CheckMapsWithMigrationAndDeopt, CheckNumber, CheckString, CheckStringOrOddball,
    CheckStringOrStringWrapper, CheckSymbol, CheckType, CheckValue, CheckValueEqualsInt32, CheckValueEqualsString,
    CheckedInternalizedString, CheckedNumberOrOddballToFloat64, CheckedNumberOrOddballToHoleyFloat64,
    CheckedObjectToIndex, ConstInput, ConstructWithSpread_args_no_spread_Lambda, Float64Compare, Float64Ieee754Binary,
    Float64Ieee754Binary_Ieee754Function, Float64Ieee754Unary, Float64Ieee754Unary_Ieee754Function, Float64Round,
    Float64Round_Kind, Float64ToBoolean, Float64ToSilencedFloat64, Float64ToTagged, FunctionEntryStackCheck,
    HasInPrototypeChain, HoleyFloat64ToTagged, Input, Int32Compare, Int32ToBoolean, Int32ToNumber, IntPtrToBoolean,
    LoadContextSlot, MigrateMapIfNeeded, NewConsString, NodeBase_inputs_Lambda_2206, NodeBase_inputs_Lambda_2212,
    NumberConversionMode, RegisterSnapshot, RootConstant, StoreContextSlotWithWriteBarrier, StringEqual,
    StringEqualInputMode, TestTypeOf, TestUndetectable, ThrowReferenceErrorIfTdzHole, ToBoolean, ToBooleanLogicalNot,
    ToNumberOrNumeric, TruncateCheckedNumberOrOddballToInt32, TruncateUnsafeNumberOrOddballToInt32,
    UnsafeNumberOrOddballToFloat64, UnsafeNumberOrOddballToHoleyFloat64, ValueNode,
};
use crate::src::maglev::maglev_known_node_aspects::KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_680;
use crate::src::maglev::maglev_loop_peeler::{
    MaglevLoopPeeler_ExitEdge, MaglevLoopPeeler_RemovePeeledBodyValuesFromBackedgeKNAs_Lambda,
    MaglevLoopPeeler_ResolveLoopHeader_Lambda, MaglevLoopPeeler_RewireLoopConnections_Lambda,
};
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::maglev::maglev_post_hoc_optimizations_processors::{
    CommonSubexpressionEliminationProcessor_f600_TryCSE_67e9_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_7d63_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_8785_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_AssertInt32_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_AssertPeeled_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_BigIntBinaryOperation_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_BigIntCompare_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckDetectableCallable_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckDynamicValue_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckFloat64SameValue_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckInstanceType_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckInt32Condition_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckJSDataViewBounds_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckJSReceiverOrNullOrUndefined_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckNumber_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckStringOrOddball_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckStringOrStringWrapper_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckString_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckSymbol_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckValueEqualsInt32_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckValueEqualsString_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckValue_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedInternalizedString_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedNumberOrOddballToFloat64_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedObjectToIndex_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Compare_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Ieee754Binary_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Ieee754Unary_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Round_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToBoolean_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToSilencedFloat64_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToTagged_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_HoleyFloat64ToTagged_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Compare_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ToBoolean_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ToNumber_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_IntPtrToBoolean_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_NewConsString_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_StringEqual_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_TestTypeOf_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_TestUndetectable_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ThrowReferenceErrorIfTdzHole_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ToBooleanLogicalNot_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ToBoolean_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeNumberOrOddballToFloat64_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_e766_Lambda,
};
use crate::src::maglev::maglev_reducer::{
    BranchResult, IsSmallFunction_Lambda, MaglevReducer_BuildFloat64Sign_Lambda_4547,
    MaglevReducer_BuildInt32Sign_Lambda_4528, MaglevReducer_EagerDeoptFrameScope, MaglevReducer_LazyDeoptFrameScope,
    MaglevReducer_MaglevGraphBuilder_BranchBuilder, MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1329,
    MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1335,
    MaglevReducer_TryReduceStringPrototypeCharAt_Lambda_6767,
    MaglevReducer_TryReduceStringPrototypeCharCodeAt_Lambda_6824,
    MaglevReducer_TryReduceStringPrototypeCodePointAt_Lambda_6873,
    MaglevReducer_TryReduceStringPrototypeSlice_Lambda_6908, ReduceResult,
    maglev_MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_ca113,
};
use crate::src::maglev::maglev_regalloc::{
    StraightForwardRegisterAllocator_AllocateSpillSlot_Lambda, StraightForwardRegisterAllocator_SpillSlotInfo,
};
use crate::src::maglev::x64::maglev_ir_x64::ReduceInterruptBudgetType;
use crate::src::objects::backing_store::{
    BackingStore, BackingStore_Allocate_Lambda, BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_366,
    BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_386,
};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::deoptimization_data::DeoptimizationLiteral_Read_Lambda_142;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::intl_objects::{
    AvailableCollations_Lambda, AvailableNumberingSystems_Lambda_2345, AvailableNumberingSystems_Lambda_2349,
};
use crate::src::objects::js_plural_rules_internal::ICU4CPluralRulesBackend_PopulateResolvedOptions_Lambda;
use crate::src::objects::js_temporal_objects::{
    GetTemporalRelativeToOptionHandleUndefined_Lambda_3399, GetTemporalRelativeToOptionHandleUndefined_Lambda_3404,
    ToTemporalDateTime_Lambda_2760, ToTemporalDateTime_Lambda_2764, ToTemporalDate_Lambda_2640,
    ToTemporalDate_Lambda_2644, ToTemporalDurationRust_Lambda_2305, ToTemporalDurationRust_Lambda_2309,
    ToTemporalInstant_Lambda_2402, ToTemporalInstant_Lambda_2406, ToTemporalMonthDay_Lambda_3138,
    ToTemporalMonthDay_Lambda_3142, ToTemporalTime_Lambda_2508, ToTemporalTime_Lambda_2512,
    ToTemporalYearMonth_Lambda_2861, ToTemporalYearMonth_Lambda_2865, ToTemporalZonedDateTime_Lambda_3024,
    ToTemporalZonedDateTime_Lambda_3029,
};
use crate::src::objects::map::{Map, Map_ComputeMinObjectSlack_Lambda};
use crate::src::objects::map_updater::{
    MapUpdater_CompleteInobjectSlackTracking_Lambda_475, MapUpdater_CompleteInobjectSlackTracking_Lambda_493,
};
use crate::src::objects::objects::{Object, Object_Conversion};
use crate::src::objects::oddball::Boolean;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, Tagged_Smi, internal_Tagged_c3d49};
use crate::src::objects::templates::DictionaryTemplateInfo_NewInstance_Lambda;
use crate::src::objects::transitions::TransitionArray_BinarySearchName_Lambda;
use crate::src::objects::type_hints::{BinaryOperationHint, CompareOperationHint};
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::parsing::scanner::{
    Scanner_ScanIdentifierOrKeywordInner_Lambda_286, Scanner_ScanIdentifierOrKeywordInner_Lambda_300,
    Scanner_ScanString_Lambda_576, Scanner_ScanString_Lambda_580, Scanner_SkipMultiLineComment_Lambda_392,
    Scanner_SkipMultiLineComment_Lambda_417, Scanner_SkipSingleLineComment_Lambda, Scanner_SkipWhiteSpace_Lambda,
    Utf16CharacterStream_AdvanceUntilRange_Lambda, Utf16CharacterStream_AdvanceUntil_Lambda,
};
use crate::src::profiler::heap_profiler::HeapProfiler_RemoveSnapshot_Lambda;
use crate::src::profiler::heap_snapshot_generator::V8HeapExplorer_CollectTemporaryNativeContextTags_Lambda;
use crate::src::profiler::profile_generator::{
    CpuProfile_SampleInfo, CpuProfile_StreamPendingTraceEvents_Lambda, CpuProfilesCollection_Lookup_Lambda,
    CpuProfilesCollection_RemoveProfile_Lambda, CpuProfilesCollection_StopProfiling_Lambda,
    SourcePositionTable_SourcePositionTuple,
};
use crate::src::regexp::regexp_ast::Tree;
use crate::src::regexp::regexp_bytecodes::{
    BytecodeOperandsBase_11_7_8_ForEachOperand_Lambda_Lambda, BytecodeOperandsBase_12_7_ForEachOperand_Lambda_Lambda,
    BytecodeOperandsBase_15_5_ForEachOperand_Lambda_Lambda,
    BytecodeOperandsBase_24_3_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    BytecodeOperandsBase_35_5_ForEachOperand_Lambda_Lambda, BytecodeOperandsBase_36_0_ForEachOperand_Lambda_Lambda,
    BytecodeOperandsBase_37_5_ForEachOperand_Lambda_Lambda, BytecodeOperandsBase_3_7_5_ForEachOperand_Lambda_Lambda,
    BytecodeOperandsBase_40_5_ForEachOperand_Lambda_Lambda, BytecodeOperandsBase_42_5_ForEachOperand_Lambda_Lambda,
    BytecodeOperandsBase_4_7_ForEachOperand_Lambda_Lambda,
    BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    BytecodeOperandsBase_5_7_ForEachOperand_Lambda_Lambda,
    BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandOfType_4_Lambda_ref_Lambda,
    BytecodeOperandsBase_6_7_ForEachOperand_Lambda_Lambda, BytecodeOperandsBase_7_7_1_ForEachOperand_Lambda_Lambda,
    BytecodeOperandsBase_8_7_7_ForEachOperand_Lambda_Lambda, BytecodeOperandsBase_9_7_5_ForEachOperand_Lambda_Lambda,
    BytecodeOperands_11, BytecodeOperands_19, BytecodeOperands_24, BytecodeOperands_38, BytecodeOperands_54,
    BytecodeOperands_55, BytecodeOperands_56, BytecodeOperands_57, BytecodeOperands_58, BytecodeOperands_59,
    BytecodeOperands_60, BytecodeOperands_7, BytecodeOperands_8, RegExpBytecodeDisassembleSingle_Lambda_call_Lambda,
    detail_BytecodeOperandsBase_16_4_ForEachOperand_Lambda_Lambda_216_75eb1,
    detail_BytecodeOperandsBase_17_5_6_4_ForEachOperand_Lambda_Lambda_216_6d504,
    detail_BytecodeOperandsBase_18_5_4_ForEachOperand_Lambda_Lambda_216_27a16,
    detail_BytecodeOperandsBase_19_9_4_ForEachOperand_Lambda_Lambda_216_16cb4,
    detail_BytecodeOperandsBase_20_3_4_ForEachOperand_Lambda_Lambda_216_cf77f,
    detail_BytecodeOperandsBase_21_3_4_ForEachOperand_Lambda_Lambda_216_858d2,
    detail_BytecodeOperandsBase_22_3_2_4_ForEachOperand_Lambda_Lambda_216_20992,
    detail_BytecodeOperandsBase_23_3_2_4_ForEachOperand_Lambda_Lambda_216_f7692,
    detail_BytecodeOperandsBase_25_3_3_4_ForEachOperand_Lambda_Lambda_216_56914,
    detail_BytecodeOperandsBase_26_3_3_4_ForEachOperand_Lambda_Lambda_216_6b009,
    detail_BytecodeOperandsBase_27_3_4_ForEachOperand_Lambda_Lambda_216_386c1,
    detail_BytecodeOperandsBase_28_3_4_ForEachOperand_Lambda_Lambda_216_e4d96,
    detail_BytecodeOperandsBase_29_7_1_4_ForEachOperand_Lambda_Lambda_216_8cb99,
    detail_BytecodeOperandsBase_2_4_ForEachOperand_Lambda_Lambda_216_5e204,
    detail_BytecodeOperandsBase_2_4_ForEachOperand_Lambda_Lambda_216_e6a9e,
    detail_BytecodeOperandsBase_30_7_1_4_ForEachOperand_Lambda_Lambda_216_c6a24,
    detail_BytecodeOperandsBase_31_7_4_ForEachOperand_Lambda_Lambda_216_7ccca,
    detail_BytecodeOperandsBase_32_5_4_ForEachOperand_Lambda_Lambda_216_06d27,
    detail_BytecodeOperandsBase_33_5_4_ForEachOperand_Lambda_Lambda_216_b982a,
    detail_BytecodeOperandsBase_34_4_ForEachOperand_Lambda_Lambda_216_cf0cb,
    detail_BytecodeOperandsBase_38_4_10_ForEachOperand_Lambda_Lambda_216_45295,
    detail_BytecodeOperandsBase_39_5_6_4_ForEachOperand_Lambda_Lambda_216_fb118,
    detail_BytecodeOperandsBase_41_5_6_4_ForEachOperand_Lambda_Lambda_216_6fcdf,
    detail_BytecodeOperandsBase_43_2_4_ForEachOperand_Lambda_Lambda_216_610a0,
    detail_BytecodeOperandsBase_44_2_4_ForEachOperand_Lambda_Lambda_216_633a0,
    detail_BytecodeOperandsBase_45_2_2_4_ForEachOperand_Lambda_Lambda_216_7935a,
    detail_BytecodeOperandsBase_46_2_2_4_ForEachOperand_Lambda_Lambda_216_04163,
    detail_BytecodeOperandsBase_47_5_4_ForEachOperand_Lambda_Lambda_216_a0529,
    detail_BytecodeOperandsBase_48_7_4_ForEachOperand_Lambda_Lambda_216_660d0,
    detail_BytecodeOperandsBase_49_7_4_ForEachOperand_Lambda_Lambda_216_d2c4c,
    detail_BytecodeOperandsBase_50_7_4_ForEachOperand_Lambda_Lambda_216_e3eb6,
    detail_BytecodeOperandsBase_51_7_4_ForEachOperand_Lambda_Lambda_216_069bb,
    detail_BytecodeOperandsBase_52_7_4_ForEachOperand_Lambda_Lambda_216_a7d04,
    detail_BytecodeOperandsBase_53_7_4_ForEachOperand_Lambda_Lambda_216_053c2,
    detail_BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperand_Lambda_Lambda_216_e15f2,
    detail_BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperand_Lambda_Lambda_216_89bad,
    detail_BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperand_Lambda_Lambda_216_5c59f,
    detail_BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperand_Lambda_Lambda_216_5df26,
    detail_BytecodeOperandsBase_58_5_5_3_10_6_4_4_ForEachOperand_Lambda_Lambda_216_6b79e,
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_826d1,
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_daf1f,
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_e3981,
};
use crate::src::regexp::regexp_code_generator::CodeGenerator_GetArgumentValuesAsTuple_Lambda;
use crate::src::regexp::regexp_compiler_tonode::Disjunction_SortConsecutiveAtoms_Lambda;
use crate::src::regexp::x64::regexp_macro_assembler_x64::{
    RegExpMacroAssemblerX64_SkipUntilBitInTable_Lambda_756, RegExpMacroAssemblerX64_SkipUntilOneOfMasked3_Lambda,
};
use crate::src::snapshot::embedded::embedded_data::{EmbeddedData_BuiltinLookupEntry, EmbeddedData_TryLookupCode_Lambda};
use crate::src::snapshot::sort_builtins::{BuiltinsSorter_SortClusters_Lambda_150, Cluster};
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::sparse_bit_vector::SparseBitVector_Segment_empty_Lambda;
use crate::src::wasm::baseline::liftoff_compiler::{
    LiftoffCompiler_ReturnImpl_Lambda, LiftoffCompiler_S128Const_Lambda_6114, LiftoffCompiler_S128Const_Lambda_6116,
};
use crate::src::wasm::canonical_types::{TypeCanonicalizer_CanonicalEquality, TypeCanonicalizer_CanonicalType};
use crate::src::wasm::compilation_environment::CompilationEventCallback_ReleaseAfterFinalEvent;
use crate::src::wasm::fuzzing::random_module_generation::{
    BodyGen_GenerateRef_Lambda, BodyGen_new_object_Lambda, GenerateStructNewInitExpr_Lambda,
};
use crate::src::wasm::module_compiler::CompilationStateImpl_TriggerCallbacks_Lambda;
use crate::src::wasm::stacks::{GetBufferSizeAndAlignmentFor_Lambda, StackMemory_IterateWasmFXRoots_Lambda};
use crate::src::wasm::turboshaft_graph_interface::{
    TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5818, TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5837,
    TurboshaftGraphBuildingInterface_ArrayFillImpl_Lambda, TurboshaftGraphBuildingInterface_ContBind_Lambda,
    TurboshaftGraphBuildingInterface_ResumeHandler_Lambda, TurboshaftGraphBuildingInterface_Resume_Lambda,
    TurboshaftGraphBuildingInterface_Suspend_Lambda_4531, TurboshaftGraphBuildingInterface_Suspend_Lambda_4544,
    TurboshaftGraphBuildingInterface_Switch_Lambda, TurboshaftGraphBuildingInterface_UnpackResumeReturns_Lambda,
};
use crate::src::wasm::value_type::{CanonicalValueType, ValueType};
use crate::src::wasm::wasm_code_manager::{NativeModule, WasmCodeManager_NewNativeModule_Lambda};
use crate::src::wasm::wasm_debug::{
    DebugSideTable_Entry, DebugSideTable_EntryPositionLess, DebugSideTable_Entry_FindChangedValue_Lambda,
    DebugSideTable_Entry_Value,
};
use crate::src::wasm::wasm_engine::{
    WasmEngine_GetOrCreateScript_Lambda, WasmEngine_RemoveIsolate_Lambda_call_Lambda, WeakScriptHandle,
};
use crate::src::wasm::wasm_js::{
    WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda,
    WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda,
};
use crate::src::wasm::wasm_module::WasmMemory;
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder_WasmDataSegment, WasmModuleBuilder_WriteTo_Lambda_989};
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData_New_Lambda;
use crate::src::wasm::wasm_serialization::ExternalReferenceList_tag_from_address_Lambda;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet_MapRef_const_iterator;
use crate::src::zone::zone_list::{ZoneList_StableSort_Lambda, ZoneList_Tree_ptr_StableSort_fn_Lambda};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKey_8aa7, HashKey_96a3, HashKey_Hash_023b, HashKey_Hash_0358, HashKey_Hash_05a1, HashKey_Hash_085d,
    HashKey_Hash_08b6, HashKey_Hash_09ae, HashKey_Hash_0ba6, HashKey_Hash_0e9a, HashKey_Hash_0ef8, HashKey_Hash_0f0e,
    HashKey_Hash_0f34, HashKey_Hash_1082, HashKey_Hash_10c6, HashKey_Hash_11e3, HashKey_Hash_1367, HashKey_Hash_1443,
    HashKey_Hash_15de, HashKey_Hash_1650, HashKey_Hash_1817, HashKey_Hash_1a35, HashKey_Hash_1abf, HashKey_Hash_1bc7,
    HashKey_Hash_1d54, HashKey_Hash_1f32, HashKey_Hash_1f99, HashKey_Hash_225d, HashKey_Hash_2283, HashKey_Hash_240e,
    HashKey_Hash_2910, HashKey_Hash_2a64, HashKey_Hash_2a7e, HashKey_Hash_2c09, HashKey_Hash_2cb1, HashKey_Hash_2db9,
    HashKey_Hash_30c5, HashKey_Hash_30d6, HashKey_Hash_30d9, HashKey_Hash_30fa, HashKey_Hash_31ea, HashKey_Hash_3269,
    HashKey_Hash_3710, HashKey_Hash_3c15, HashKey_Hash_3d57, HashKey_Hash_3e90, HashKey_Hash_413b, HashKey_Hash_43ad,
    HashKey_Hash_455f, HashKey_Hash_457d, HashKey_Hash_4743, HashKey_Hash_4871, HashKey_Hash_496f, HashKey_Hash_4a8f,
    HashKey_Hash_4afa, HashKey_Hash_4d49, HashKey_Hash_4d9e, HashKey_Hash_54dd, HashKey_Hash_5519, HashKey_Hash_5624,
    HashKey_Hash_5678, HashKey_Hash_5746, HashKey_Hash_5763, HashKey_Hash_5784, HashKey_Hash_58f8, HashKey_Hash_5958,
    HashKey_Hash_5b5a, HashKey_Hash_5cd2, HashKey_Hash_5db1, HashKey_Hash_6315, HashKey_Hash_6345, HashKey_Hash_659b,
    HashKey_Hash_65c4, HashKey_Hash_680a, HashKey_Hash_6a1f, HashKey_Hash_6a3e, HashKey_Hash_6a83, HashKey_Hash_6b5d,
    HashKey_Hash_6dd0, HashKey_Hash_6f2c, HashKey_Hash_6f70, HashKey_Hash_702c, HashKey_Hash_7145, HashKey_Hash_73c4,
    HashKey_Hash_743b, HashKey_Hash_74d4, HashKey_Hash_75d3, HashKey_Hash_75e8, HashKey_Hash_75ee, HashKey_Hash_760f,
    HashKey_Hash_77aa, HashKey_Hash_77ee, HashKey_Hash_789b, HashKey_Hash_79b9, HashKey_Hash_7a0e, HashKey_Hash_7e5d,
    HashKey_Hash_8271, HashKey_Hash_8377, HashKey_Hash_8440, HashKey_Hash_84d8, HashKey_Hash_876d, HashKey_Hash_88ad,
    HashKey_Hash_89f8, HashKey_Hash_8a1e, HashKey_Hash_8a9a, HashKey_Hash_8bee, HashKey_Hash_8ea2, HashKey_Hash_8f0e,
    HashKey_Hash_8f59, HashKey_Hash_901d, HashKey_Hash_9160, HashKey_Hash_9445, HashKey_Hash_986c, HashKey_Hash_9909,
    HashKey_Hash_9963, HashKey_Hash_9987, HashKey_Hash_9ab0, HashKey_Hash_9b15, HashKey_Hash_9f32,
    HashKey_Hash_Abort_ptr_1_0, HashKey_Hash_AllocationBlock_ptr_1_0, HashKey_Hash_ArgumentsElements_ptr_1_0,
    HashKey_Hash_ArgumentsLength_ptr_1_0, HashKey_Hash_AssertInt32_ptr_1_0, HashKey_Hash_AssertPeeled_ptr_1_0,
    HashKey_Hash_AssertRangeFloat64_ptr_1_0, HashKey_Hash_AssertRangeInt32_ptr_1_0, HashKey_Hash_AssumeMap_ptr_1_0,
    HashKey_Hash_AssumeType_ptr_1_0, HashKey_Hash_BigIntCompare_ptr_1_0, HashKey_Hash_BigIntNegate_ptr_1_0,
    HashKey_Hash_BlockIndex_BlockIndex_1_0, HashKey_Hash_BranchIfJSReceiver_ptr_1_0, HashKey_Hash_BranchIfSmi_ptr_1_0,
    HashKey_Hash_CallBuiltin_ptr_1_0, HashKey_Hash_CallForwardVarargs_ptr_1_0, HashKey_Hash_CallKnownBuiltin_ptr_1_0,
    HashKey_Hash_CallKnownJSFunction_ptr_1_0, HashKey_Hash_CallRuntime_ptr_1_0, HashKey_Hash_CallSelf_ptr_1_0,
    HashKey_Hash_CallWithArrayLike_ptr_1_0, HashKey_Hash_CallWithSpread_ptr_1_0, HashKey_Hash_Call_ptr_1_0,
    HashKey_Hash_CheckDynamicValue_ptr_1_0, HashKey_Hash_CheckFloat64IsSmi_ptr_1_0,
    HashKey_Hash_CheckHeapObject_ptr_1_0, HashKey_Hash_CheckHomomorphicMap_ptr_1_0,
    HashKey_Hash_CheckInstanceType_ptr_1_0, HashKey_Hash_CheckInt32Condition_ptr_1_0,
    HashKey_Hash_CheckInt32IsSmi_ptr_1_0, HashKey_Hash_CheckIntPtrIsSmi_ptr_1_0, HashKey_Hash_CheckMaglevType_ptr_1_0,
    HashKey_Hash_CheckMaps_ptr_1_0, HashKey_Hash_CheckNotHole_ptr_1_0, HashKey_Hash_CheckNotUndefined_ptr_1_0,
    HashKey_Hash_CheckNumber_ptr_1_0, HashKey_Hash_CheckSmi_ptr_1_0, HashKey_Hash_CheckString_ptr_1_0,
    HashKey_Hash_CheckSymbol_ptr_1_0, HashKey_Hash_CheckUint32IsSmi_ptr_1_0, HashKey_Hash_CheckValue_ptr_1_0,
    HashKey_Hash_CheckedSmiDecrement_ptr_1_0, HashKey_Hash_CheckedSmiIncrement_ptr_1_0,
    HashKey_Hash_CheckedSmiTagInt32_ptr_1_0, HashKey_Hash_CheckedSmiTagIntPtr_ptr_1_0,
    HashKey_Hash_CheckedSmiTagUint32_ptr_1_0, HashKey_Hash_CheckedSmiUntag_ptr_1_0,
    HashKey_Hash_CheckpointedJump_ptr_1_0, HashKey_Hash_ConsStringMap_ptr_1_0, HashKey_Hash_ConstantGapMove_ptr_1_0,
    HashKey_Hash_ConstructWithSpread_ptr_1_0, HashKey_Hash_Construct_ptr_1_0, HashKey_Hash_ConvertReceiver_ptr_1_0,
    HashKey_Hash_CreateArrayLiteral_ptr_1_0, HashKey_Hash_CreateClosure_ptr_1_0,
    HashKey_Hash_CreateObjectLiteral_ptr_1_0, HashKey_Hash_CreateRegExpLiteral_ptr_1_0, HashKey_Hash_DeadValue_ptr_1_0,
    HashKey_Hash_Dead_ptr_1_0, HashKey_Hash_DebugBreak_ptr_1_0, HashKey_Hash_DeleteProperty_ptr_1_0,
    HashKey_Hash_Deopt_ptr_1_0, HashKey_Hash_FastCreateClosure_ptr_1_0, HashKey_Hash_Float64Abs_ptr_1_0,
    HashKey_Hash_Float64Add_ptr_1_0, HashKey_Hash_Float64Compare_ptr_1_0, HashKey_Hash_Float64Constant_ptr_1_0,
    HashKey_Hash_Float64Divide_ptr_1_0, HashKey_Hash_Float64Exponentiate_ptr_1_0,
    HashKey_Hash_Float64Ieee754Unary_ptr_1_0, HashKey_Hash_Float64Max_ptr_1_0, HashKey_Hash_Float64Min_ptr_1_0,
    HashKey_Hash_Float64Modulus_ptr_1_0, HashKey_Hash_Float64Multiply_ptr_1_0, HashKey_Hash_Float64Negate_ptr_1_0,
    HashKey_Hash_Float64Round_ptr_1_0, HashKey_Hash_Float64SameValue_ptr_1_0, HashKey_Hash_Float64Sqrt_ptr_1_0,
    HashKey_Hash_Float64Subtract_ptr_1_0, HashKey_Hash_Float64ToBoolean_ptr_1_0, HashKey_Hash_Float64ToString_ptr_1_0,
    HashKey_Hash_Float64ToTagged_ptr_1_0, HashKey_Hash_ForInNext_ptr_1_0, HashKey_Hash_ForInPrepare_ptr_1_0,
    HashKey_Hash_FulfillPromise_ptr_1_0, HashKey_Hash_GapMove_ptr_1_0, HashKey_Hash_GeneratorStore_ptr_1_0,
    HashKey_Hash_GenericAdd_ptr_1_0, HashKey_Hash_GenericBitwiseAnd_ptr_1_0, HashKey_Hash_GenericBitwiseNot_ptr_1_0,
    HashKey_Hash_GenericBitwiseOr_ptr_1_0, HashKey_Hash_GenericBitwiseXor_ptr_1_0,
    HashKey_Hash_GenericDecrement_ptr_1_0, HashKey_Hash_GenericDivide_ptr_1_0, HashKey_Hash_GenericEqual_ptr_1_0,
    HashKey_Hash_GenericExponentiate_ptr_1_0, HashKey_Hash_GenericGreaterThan_ptr_1_0,
    HashKey_Hash_GenericIncrement_ptr_1_0, HashKey_Hash_GenericLessThan_ptr_1_0, HashKey_Hash_GenericModulus_ptr_1_0,
    HashKey_Hash_GenericMultiply_ptr_1_0, HashKey_Hash_GenericNegate_ptr_1_0, HashKey_Hash_GenericShiftLeft_ptr_1_0,
    HashKey_Hash_GenericShiftRight_ptr_1_0, HashKey_Hash_GenericStrictEqual_ptr_1_0,
    HashKey_Hash_GenericSubtract_ptr_1_0, HashKey_Hash_GetIterator_ptr_1_0, HashKey_Hash_GetKeyedGeneric_ptr_1_0,
    HashKey_Hash_GetTemplateObject_ptr_1_0, HashKey_Hash_HasInPrototypeChain_ptr_1_0,
    HashKey_Hash_HeapConstant_ptr_1_0, HashKey_Hash_Identity_ptr_1_0, HashKey_Hash_InitialValue_ptr_1_0,
    HashKey_Hash_Int32Add_ptr_1_0, HashKey_Hash_Int32BitwiseAnd_ptr_1_0, HashKey_Hash_Int32BitwiseNot_ptr_1_0,
    HashKey_Hash_Int32BitwiseOr_ptr_1_0, HashKey_Hash_Int32BitwiseXor_ptr_1_0, HashKey_Hash_Int32Compare_ptr_1_0,
    HashKey_Hash_Int32Constant_ptr_1_0, HashKey_Hash_Int32Decrement_ptr_1_0, HashKey_Hash_Int32Divide_ptr_1_0,
    HashKey_Hash_Int32Increment_ptr_1_0, HashKey_Hash_Int32Multiply_ptr_1_0, HashKey_Hash_Int32ShiftLeft_ptr_1_0,
    HashKey_Hash_Int32ShiftRight_ptr_1_0, HashKey_Hash_Int32Subtract_ptr_1_0, HashKey_Hash_Int32ToBoolean_ptr_1_0,
    HashKey_Hash_Int32ToNumber_ptr_1_0, HashKey_Hash_Int32ToString_ptr_1_0, HashKey_Hash_Int32ToUint8Clamped_ptr_1_0,
    HashKey_Hash_IntPtrConstant_ptr_1_0, HashKey_Hash_IntPtrToBoolean_ptr_1_0, HashKey_Hash_IntPtrToNumber_ptr_1_0,
    HashKey_Hash_JumpLoop_ptr_1_0, HashKey_Hash_Jump_ptr_1_0, HashKey_Hash_LoadContextSlot_ptr_1_0,
    HashKey_Hash_LoadDictionaryField_ptr_1_0, HashKey_Hash_LoadEnumCacheLength_ptr_1_0,
    HashKey_Hash_LoadFloat64_ptr_1_0, HashKey_Hash_LoadGlobal_ptr_1_0, HashKey_Hash_LoadInt32_ptr_1_0,
    HashKey_Hash_LoadNamedGeneric_ptr_1_0, HashKey_Hash_LogicalNot_ptr_1_0, HashKey_Hash_MapPrototypeGet_ptr_1_0,
    HashKey_Hash_MigrateMapIfNeeded_ptr_1_0, HashKey_Hash_NewConsString_ptr_1_0, HashKey_Hash_NumberToString_ptr_1_0,
    HashKey_Hash_ObjectField_ObjectField_1_0, HashKey_Hash_ObjectIsArray_ptr_1_0, HashKey_Hash_OpIndex_OpIndex_1_0,
    HashKey_Hash_ProcessWasmArgument_ptr_1_0, HashKey_Hash_RegisterInput_ptr_1_0, HashKey_Hash_RestLength_ptr_1_0,
    HashKey_Hash_Retain_ptr_1_0, HashKey_Hash_Return_ptr_1_0, HashKey_Hash_ReturnedValue_ptr_1_0,
    HashKey_Hash_RootConstant_ptr_1_0, HashKey_Hash_SetKeyedGeneric_ptr_1_0, HashKey_Hash_SetNamedGeneric_ptr_1_0,
    HashKey_Hash_SetPendingMessage_ptr_1_0, HashKey_Hash_SetPrototypeHas_ptr_1_0, HashKey_Hash_SmiConstant_ptr_1_0,
    HashKey_Hash_SmiToString_ptr_1_0, HashKey_Hash_StoreFloat64_ptr_1_0, HashKey_Hash_StoreGlobal_ptr_1_0,
    HashKey_Hash_StoreInt32_ptr_1_0, HashKey_Hash_StoreMap_ptr_1_0, HashKey_Hash_StoreSmiContextCell_ptr_1_0,
    HashKey_Hash_StringAt_ptr_1_0, HashKey_Hash_StringConcat_ptr_1_0, HashKey_Hash_StringEqual_ptr_1_0,
    HashKey_Hash_StringIndexOf_ptr_1_0, HashKey_Hash_StringLength_ptr_1_0, HashKey_Hash_StringSlice_ptr_1_0,
    HashKey_Hash_StringSubstring_ptr_1_0, HashKey_Hash_Switch_ptr_1_0, HashKey_Hash_TaggedEqual_ptr_1_0,
    HashKey_Hash_TaggedIndexConstant_ptr_1_0, HashKey_Hash_TaggedNotEqual_ptr_1_0, HashKey_Hash_TestInstanceOf_ptr_1_0,
    HashKey_Hash_TestTypeOf_ptr_1_0, HashKey_Hash_TestUndetectable_ptr_1_0, HashKey_Hash_ThrowIfNotCallable_ptr_1_0,
    HashKey_Hash_Throw_ptr_1_0, HashKey_Hash_ToBooleanLogicalNot_ptr_1_0, HashKey_Hash_ToBoolean_ptr_1_0,
    HashKey_Hash_ToName_ptr_1_0, HashKey_Hash_ToNumberOrNumeric_ptr_1_0, HashKey_Hash_ToObject_ptr_1_0,
    HashKey_Hash_ToString_ptr_1_0, HashKey_Hash_Trap_ptr_1_0, HashKey_Hash_TrustedConstant_ptr_1_0,
    HashKey_Hash_Uint32Constant_ptr_1_0, HashKey_Hash_Uint32ToNumber_ptr_1_0, HashKey_Hash_UnsafeInt32ToUint32_ptr_1_0,
    HashKey_Hash_UnsafeSmiTagFloat64_ptr_1_0, HashKey_Hash_UnsafeSmiTagInt32_ptr_1_0,
    HashKey_Hash_UnsafeSmiTagIntPtr_ptr_1_0, HashKey_Hash_UnsafeSmiTagUint32_ptr_1_0,
    HashKey_Hash_UnsafeSmiUntag_ptr_1_0, HashKey_Hash_UnwrapStringWrapper_ptr_1_0,
    HashKey_Hash_UpdateJSArrayLength_ptr_1_0, HashKey_Hash_WeakMapPrototypeGet_ptr_1_0, HashKey_Hash_a21e,
    HashKey_Hash_a3fd, HashKey_Hash_a507, HashKey_Hash_a900, HashKey_Hash_a94a, HashKey_Hash_a9dc, HashKey_Hash_ab4e,
    HashKey_Hash_ae49, HashKey_Hash_b218, HashKey_Hash_b365, HashKey_Hash_b3e4, HashKey_Hash_b739, HashKey_Hash_bfcc,
    HashKey_Hash_c041, HashKey_Hash_c3d4, HashKey_Hash_c614, HashKey_Hash_c6c4, HashKey_Hash_c6f9, HashKey_Hash_c7bb,
    HashKey_Hash_c8af, HashKey_Hash_cbeb, HashKey_Hash_cd65, HashKey_Hash_cde9, HashKey_Hash_cf4b, HashKey_Hash_d36a,
    HashKey_Hash_d3cf, HashKey_Hash_d3ea, HashKey_Hash_d6f9, HashKey_Hash_d7d3, HashKey_Hash_db35, HashKey_Hash_dd00,
    HashKey_Hash_dd82, HashKey_Hash_df4c, HashKey_Hash_e132, HashKey_Hash_e137, HashKey_Hash_e1b1, HashKey_Hash_e2a5,
    HashKey_Hash_e4ff, HashKey_Hash_e533, HashKey_Hash_e8bf, HashKey_Hash_e9e4, HashKey_Hash_ea4a, HashKey_Hash_eade,
    HashKey_Hash_eafa, HashKey_Hash_ecd3, HashKey_Hash_ed95, HashKey_Hash_ef4b, HashKey_Hash_ef65, HashKey_Hash_f08b,
    HashKey_Hash_f44b, HashKey_Hash_f4e9, HashKey_Hash_f6d3, HashKey_Hash_f7a3, HashKey_Hash_f7d6, HashKey_Hash_fa41,
    HashKey_Hash_fb54, HashKey_Hash_ff0f, HashKey_Hash_ff29, HashKey_Hash_i32_i32_1_0, HashKey_Hash_u32_u32_1_0,
    HashKey_Hash_usize_usize_1_0, HashKey_Hasher_Tagged_HeapObject_0_8, HashKey_StringHash_string_view_1_0,
    HashKey_d413, HashKey_d41a, HashKey_e0ec, container_internal_HashKey_Hash_LoadTaggedField_ptr_1_0_1c3a4,
};
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::ctrl_t;
use crate::third_party::inspector_protocol::crdtp::protocol_core::{
    DeserializerDescriptor_DeserializeField_Lambda, DeserializerDescriptor_Field,
};

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_bool_ref_Lambda_ref_bool_ref_88_c8913(
    __args: *mut all_of_Vector_const_bool_Lambda,
    __args_2: bool,
) -> bool {
    all_of_Vector_const_bool_Lambda::call_bool(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_bf6ef(
    __args: *mut all_equal_Vector_const_OpIndex_Lambda,
    __args_2: OpIndex,
) -> bool {
    all_equal_Vector_const_OpIndex_Lambda::call_OpIndex(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_ca92c(
    __args: *mut all_equal_Uses_Node_ptr_Lambda,
    __args_2: *mut Node,
) -> bool {
    all_equal_Uses_Node_ptr_Lambda::call_Node_ptr(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_2313(
    __args: *mut TupleIterator_const_MapRef_ptr_33e1_op_inc_Lambda,
    __args_2: *mut *const MapRef,
    __args_3: *mut *const OptionalRef<ObjectRef>,
) {
    TupleIterator_const_MapRef_ptr_33e1_op_inc_Lambda::call_const_MapRef_ptr_b8a1(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_001f(
    __args: *mut TupleIterator_op_inc_Lambda<__tree_const_iterator_const_Block_ptr_9e07, *mut *mut Block>,
    __args_2: *mut __tree_const_iterator_const_Block_ptr_9e07,
    __args_3: *mut *mut *mut Block,
) {
    TupleIterator_op_inc_Lambda::<__tree_const_iterator_const_Block_ptr_9e07, *mut *mut Block>::call_4f08(
        __args, __args_2, __args_3,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_b0cc(
    __args: *mut TupleIterator_op_deref_Lambda<__tree_const_iterator_const_Block_ptr_9e07, *mut *mut Block>,
    __args_2: *const __tree_const_iterator_const_Block_ptr_9e07,
    __args_3: *mut *mut Block,
) -> tuple_Block_ptr_ref_Block_ptr_ref {
    TupleIterator_op_deref_Lambda::<__tree_const_iterator_const_Block_ptr_9e07, *mut *mut Block>::call_5e10(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_4fd9(
    __args: *mut TupleIterator_const_MapRef_ptr_33e1_op_deref_Lambda,
    __args_2: *const MapRef,
    __args_3: *const OptionalRef<ObjectRef>,
) -> tuple_MapRef_ref_OptionalObjectRef_ref {
    TupleIterator_const_MapRef_ptr_33e1_op_deref_Lambda::call_const_MapRef_ptr_57b5(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_061c1(__args: *mut CallOnce_1bec_Lambda) {
    CallOnce_1bec_Lambda::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_abe29(__args: *mut CallOnce_Lambda) {
    CallOnce_Lambda::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_88_0791a(
    __args: *mut BaselineCompiler_VisitToBooleanLogicalNot_Lambda,
    __args_2: *mut Label,
    __args_3: Label_Distance,
) {
    BaselineCompiler_VisitToBooleanLogicalNot_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_88_968a6(
    __args: *mut BaselineCompiler_VisitLogicalNot_Lambda,
    __args_2: *mut Label,
    __args_3: Label_Distance,
) {
    BaselineCompiler_VisitLogicalNot_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_88_4db3d(
    __args: *mut BaselineCompiler_VisitTestReferenceEqual_Lambda,
    __args_2: *mut Label,
    __args_3: Label_Distance,
) {
    BaselineCompiler_VisitTestReferenceEqual_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_88_3a540(
    __args: *mut BaselineCompiler_VisitTestNull_Lambda,
    __args_2: *mut Label,
    __args_3: Label_Distance,
) {
    BaselineCompiler_VisitTestNull_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_88_f1e5c(
    __args: *mut BaselineCompiler_VisitTestUndefined_Lambda,
    __args_2: *mut Label,
    __args_3: Label_Distance,
) {
    BaselineCompiler_VisitTestUndefined_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_f64(
    __args: *mut LazyCompileDispatcher_ScheduleIdleTaskFromAnyThread_Lambda,
    __args_2: f64,
) {
    LazyCompileDispatcher_ScheduleIdleTaskFromAnyThread_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_4674(
    __args: *mut OptimizingCompileInputQueue_Prioritize_Lambda_397,
    __args_2: *mut TurbofanCompilationJob,
) -> bool {
    OptimizingCompileInputQueue_Prioritize_Lambda_397::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_5d9e(
    __args: *mut OptimizingCompileInputQueue_Prioritize_Lambda_407,
    __args_2: *mut TurbofanCompilationJob,
) -> bool {
    OptimizingCompileInputQueue_Prioritize_Lambda_407::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_44af(
    __args: *mut OptimizingCompileInputQueue_FlushJobsForIsolate_Lambda,
    __args_2: *mut TurbofanCompilationJob,
) -> bool {
    OptimizingCompileInputQueue_FlushJobsForIsolate_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_19b7(
    __args: *mut OptimizingCompileInputQueue_HasJobForIsolate_Lambda,
    __args_2: *mut TurbofanCompilationJob,
) -> bool {
    OptimizingCompileInputQueue_HasJobForIsolate_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_f5ecb(
    __args: *mut AccessInfoFactory_ComputeAccessorDescriptorAccessInfo_Lambda,
) -> Handle<Object> {
    AccessInfoFactory_ComputeAccessorDescriptorAccessInfo_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Instruction_ptr_ref_Lambda_ref_Instruction_ptr_ref_88_92dcf(
    __args: *mut InstructionScheduler_Schedule_Lambda_332,
    __args_2: *mut Instruction,
) {
    InstructionScheduler_Schedule_Lambda_332::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Instruction_ptr_ref_Lambda_ref_Instruction_ptr_ref_88_60d81(
    __args: *mut InstructionScheduler_Schedule_Lambda_338,
    __args_2: *mut Instruction,
) {
    InstructionScheduler_Schedule_Lambda_338::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Instruction_ptr_ref_Lambda_ref_Instruction_ptr_ref_88_041bb(
    __args: *mut InstructionScheduler_Schedule_Lambda_350,
    __args_2: *mut Instruction,
) {
    InstructionScheduler_Schedule_Lambda_350::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_RpoNumber_ref(
    __args: *mut InstructionSequence_ComputeAssemblyOrder_Lambda,
    __args_2: RpoNumber,
) -> bool {
    InstructionSequence_ComputeAssemblyOrder_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_1e31(
    __args: *mut AreUseIntervalsIntersectingVector_Lambda,
    __args_2: UseInterval,
    __args_3: LifetimePosition,
) -> bool {
    AreUseIntervalsIntersectingVector_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_87e9(
    __args: *mut LiveRange_NextUsePosition_Lambda,
    __args_2: *mut UsePosition,
    __args_3: LifetimePosition,
) -> bool {
    LiveRange_NextUsePosition_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_UsePosition_ptr_ref_Lambda_ref_UsePosition_ptr_ref_88_795a5(
    __args: *mut LiveRange_NextUsePositionRegisterIsBeneficial_Lambda,
    __args_2: *mut UsePosition,
) -> bool {
    LiveRange_NextUsePositionRegisterIsBeneficial_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_UsePosition_ptr_ref_Lambda_ref_UsePosition_ptr_ref_88_cbb94(
    __args: *mut LiveRange_NextUsePositionSpillDetrimental_Lambda,
    __args_2: *mut UsePosition,
) -> bool {
    LiveRange_NextUsePositionSpillDetrimental_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_UsePosition_ptr_ref_Lambda_ref_UsePosition_ptr_ref_88_45d60(
    __args: *mut LiveRange_NextRegisterPosition_Lambda,
    __args_2: *mut UsePosition,
) -> bool {
    LiveRange_NextRegisterPosition_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TopLevelLiveRange_ptr_Lambda_ref_TopLevelLiveRange_ptr_ref_88_be376(
    __args: *mut LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3366,
    __args_2: *mut TopLevelLiveRange,
) -> bool {
    LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3366::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TopLevelLiveRange_ptr_Lambda_ref_TopLevelLiveRange_ptr_ref_88_cdbdb(
    __args: *mut LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3369,
    __args_2: *mut TopLevelLiveRange,
) -> bool {
    LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3369::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_LiveRange_ptr_Lambda_ref_LiveRange_ptr_ref_88_28d26(
    __args: *mut LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3439,
    __args_2: *mut LiveRange,
) {
    LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3439::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_LiveRange_ptr_Lambda_ref_LiveRange_ptr_ref_88_772d3(
    __args: *mut LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3452,
    __args_2: *mut LiveRange,
) {
    LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3452::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_1285(
    __args: *mut LiveRange_FirstSearchIntervalForPosition_Lambda,
    __args_2: UseInterval,
    __args_3: LifetimePosition,
) -> bool {
    LiveRange_FirstSearchIntervalForPosition_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_6b7a(
    __args: *mut LiveRange_SplitAt_Lambda_405,
    __args_2: LifetimePosition,
    __args_3: UseInterval,
) -> bool {
    LiveRange_SplitAt_Lambda_405::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_c457(
    __args: *mut LiveRange_SplitAt_Lambda_433,
    __args_2: *mut UsePosition,
    __args_3: LifetimePosition,
) -> bool {
    LiveRange_SplitAt_Lambda_433::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_6d3a(
    __args: *mut LiveRange_SplitAt_Lambda_439,
    __args_2: *mut UsePosition,
    __args_3: LifetimePosition,
) -> bool {
    LiveRange_SplitAt_Lambda_439::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_SpillRange_ptr_ref(
    __args: *mut OperandAssigner_AssignSpillSlots_Lambda,
    __args_2: *mut SpillRange,
) -> bool {
    OperandAssigner_AssignSpillSlots_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_UseInterval_ref_Lambda_ref_UseInterval_ref_88_c06a2(
    __args: *mut LiveRange_NextEndAfter_Lambda,
    __args_2: UseInterval,
) -> bool {
    LiveRange_NextEndAfter_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_UseInterval_ref_Lambda_ref_UseInterval_ref_88_b4d12(
    __args: *mut LiveRange_NextStartAfter_Lambda,
    __args_2: UseInterval,
) -> bool {
    LiveRange_NextStartAfter_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_e0bb(
    __args: *mut TopLevelLiveRange_GetChildCovers_Lambda,
    __args_2: *mut LiveRange,
    __args_3: LifetimePosition,
) -> bool {
    TopLevelLiveRange_GetChildCovers_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_UsePosition_ptr_ref_Lambda_ref_UsePosition_ptr_ref_88_bce2f(
    __args: *mut TopLevelLiveRange_AddUsePosition_Lambda,
    __args_2: *mut UsePosition,
) -> bool {
    TopLevelLiveRange_AddUsePosition_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_68c4a(
    __args: *mut SimdSwizzle_AllInRangeOrTopBitSet_Lambda,
    __args_2: u8,
) -> bool {
    SimdSwizzle_AllInRangeOrTopBitSet_Lambda::call_u8(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_aa0b2(
    __args: *mut SetupSimd256ImmediateInRegister_Lambda,
    __args_2: u32,
) -> bool {
    SetupSimd256ImmediateInRegister_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_81fba(
    __args: *mut InstructionSelector_VisitS256Const_Lambda_1226,
    __args_2: u32,
) -> bool {
    InstructionSelector_VisitS256Const_Lambda_1226::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_5a5a6(
    __args: *mut InstructionSelector_VisitS256Const_Lambda_1231,
    __args_2: u32,
) -> bool {
    InstructionSelector_VisitS256Const_Lambda_1231::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_b449(
    __args: *mut EscapeAnalysis_ctor_Lambda,
    __args_2: *mut Node,
    __args_3: *mut EffectGraphReducer_Reduction,
) {
    EscapeAnalysis_ctor_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_52c8c(
    __args: *mut JSGraphAssembler_JSCallRuntime1_Lambda,
) -> TNode<Object> {
    JSGraphAssembler_JSCallRuntime1_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e680a(
    __args: *mut JSGraphAssembler_JSCallRuntime2_Lambda,
) -> TNode<Object> {
    JSGraphAssembler_JSCallRuntime2_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_c5b3a(
    __args: *mut ArrayBufferViewAccessBuilder_maybe_rab_gsab_Lambda,
    __args_2: ElementsKind,
) -> bool {
    ArrayBufferViewAccessBuilder_maybe_rab_gsab_Lambda::call_ElementsKind(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_aa9a2(
    __args: *mut ArrayBufferViewAccessBuilder_TryComputeStaticElementShift_Lambda,
    __args_2: ElementsKind,
) -> bool {
    ArrayBufferViewAccessBuilder_TryComputeStaticElementShift_Lambda::call_ElementsKind(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_0d6cc(
    __args: *mut ArrayBufferViewAccessBuilder_TryComputeStaticElementSize_Lambda,
    __args_2: ElementsKind,
) -> bool {
    ArrayBufferViewAccessBuilder_TryComputeStaticElementSize_Lambda::call_ElementsKind(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_79e64(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_629,
) -> TNode<UintPtrT> {
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_629::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b49aa(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_678,
) -> TNode<UintPtrT> {
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_678::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e5a78(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_693,
) -> TNode<UintPtrT> {
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_693::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_287ac(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_694,
) -> TNode<UintPtrT> {
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_694::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_7e0eb(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_700,
) -> TNode<UintPtrT> {
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_700::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_19824(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_713,
) -> TNode<UintPtrT> {
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_713::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_393ba(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_718,
) -> TNode<UintPtrT> {
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_718::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ea66f(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_724,
) -> TNode<UintPtrT> {
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_724::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b7264(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_741,
) -> TNode<UintPtrT> {
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_741::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e25b7(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_746,
) -> TNode<UintPtrT> {
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_746::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_94997(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_752,
) -> TNode<UintPtrT> {
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_752::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_f172a(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_758,
) -> TNode<UintPtrT> {
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_758::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ab2ce(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_773,
) -> TNode<UintPtrT> {
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_773::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_11559(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_800,
) -> TNode<UintPtrT> {
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_800::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_02849(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_814,
) -> TNode<UintPtrT> {
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_814::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_0a9fe(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_815,
) -> TNode<UintPtrT> {
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_815::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_68039(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_837,
) -> TNode<UintPtrT> {
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_837::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b6fdd(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_850,
) -> TNode<UintPtrT> {
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_850::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_274e2(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_854,
) -> TNode<UintPtrT> {
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_854::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_87939(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_860,
) -> TNode<UintPtrT> {
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_860::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ba8db(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_877,
) -> TNode<UintPtrT> {
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_877::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_c4211(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_881,
) -> TNode<UintPtrT> {
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_881::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_c64a0(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_887,
) -> TNode<UintPtrT> {
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_887::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_232f7(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_893,
) -> TNode<UintPtrT> {
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_893::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e3770(
    __args: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_927,
) -> TNode<Word32T> {
    ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_927::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_98938(
    __args: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_939,
) -> TNode<Word32T> {
    ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_939::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_0a22c(
    __args: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_958,
) -> TNode<Word32T> {
    ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_958::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ad69c(
    __args: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_964,
) -> TNode<Word32T> {
    ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_964::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_88_afcf4(
    __args: *mut InstanceSizeWithMinSlack_Lambda,
    __args_2: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
) {
    InstanceSizeWithMinSlack_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_131bd(
    __args: *mut AnyMapIsHeapNumber_Lambda,
    __args_2: MapRef,
) -> bool {
    AnyMapIsHeapNumber_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_378a9(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1008,
) -> TNode_Number {
    JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1008::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_316dd(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1009,
) -> TNode<Smi> {
    JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1009::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_3f8b3(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeStartsWith_Lambda,
    __args_2: TNode_Number,
) {
    JSCallReducerAssembler_ReduceStringPrototypeStartsWith_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_1c238(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1129,
) -> TNode_Number {
    JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1129::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_726cb(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1130,
) -> TNode_Number {
    JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1130::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b7fb7(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1176,
) -> TNode_Number {
    JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1176::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_fb324(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1177,
) -> TNode_Number {
    JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1177::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_0ae59(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1190,
    __args_2: TNode_Number,
) {
    JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1190::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_a84a2(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1252,
) -> TNode<String_> {
    JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1252::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_8f8c0(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1253,
) -> TNode<String_> {
    JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1253::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ebc4a(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1255,
) -> TNode<String_> {
    JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1255::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_6d877(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1261,
) -> TNode<String_> {
    JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1261::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_95302(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1286,
) -> TNode_Number {
    JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1286::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_6823b(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1287,
) -> TNode_Number {
    JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1287::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_8c156(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1289,
) -> TNode_Number {
    JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1289::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_a512d(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1293,
) -> TNode_Number {
    JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1293::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_f623f(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1326,
) -> TNode<String_> {
    JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1326::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ffca1(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1327,
) -> TNode<String_> {
    JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1327::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_dc54c(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1341,
) -> TNode_Number {
    JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1341::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_a6e09(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1342,
) -> TNode<Smi> {
    JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1342::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_fe471(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1349,
) -> TNode_Number {
    JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1349::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_05a86(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1350,
) -> TNode_Number {
    JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1350::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b5480(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1359,
) -> TNode_Number {
    JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1359::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_a745c(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1360,
) -> TNode_Number {
    JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1360::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_98ffa(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1368,
) -> TNode<String_> {
    JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1368::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_db856(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1369,
) -> TNode<String_> {
    JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1369::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_5c43b(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1451,
) -> TNode_Number {
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1451::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_1b7fd(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1452,
) -> TNode_Number {
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1452::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_cbecf(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1497,
) -> TNode<Object> {
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1497::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_dd22a(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeForEach_Lambda,
    __args_2: TNode_Number,
) {
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeForEach_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_b654b(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1842,
    __args_2: TNode_Number,
) {
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1842::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_d5bfe(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1982,
    __args_2: TNode_Number,
) {
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1982::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_92731(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_2011,
) -> TNode<Object> {
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_2011::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_2f9f4(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2119,
    __args_2: TNode_Number,
) -> TNode_Number {
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2119::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_71249(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2120,
    __args_2: TNode_Number,
) -> TNode<Boolean> {
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2120::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_2ecc8(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2123,
    __args_2: TNode_Number,
) -> TNode_Number {
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2123::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_3b1ef(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2124,
    __args_2: TNode_Number,
) -> TNode<Boolean> {
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2124::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_4bff3(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2143,
    __args_2: TNode_Number,
) {
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2143::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_c018(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2168,
    __args_2: TNode_Number,
    __args_3: *mut TNode<Object>,
) {
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2168::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_85cb4(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeMap_Lambda,
    __args_2: TNode_Number,
) {
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeMap_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_f4ef(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFilter_Lambda,
    __args_2: TNode_Number,
    __args_3: *mut TNode<Object>,
) {
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFilter_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_1dd06(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFind_Lambda,
    __args_2: TNode_Number,
) {
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFind_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_2ea4f(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeEverySome_Lambda,
    __args_2: TNode_Number,
) {
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeEverySome_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ab84e(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2762,
) -> TNode_Number {
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2762::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e9a66(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2766,
) -> TNode<Smi> {
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2766::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_48035(
    __args: *mut PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2887,
) {
    PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2887::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_57711(
    __args: *mut PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2932,
) {
    PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2932::call(__args);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_TNode_Object(
    __args: *mut PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2934,
    __args_2: TNode<Object>,
) {
    PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2934::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_a15a5(
    __args: *mut JSCallReducerAssembler_ForZeroUntil_Lambda_305,
    __args_2: TNode_Number,
) -> TNode<Boolean> {
    JSCallReducerAssembler_ForZeroUntil_Lambda_305::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_29874(
    __args: *mut JSCallReducerAssembler_ForZeroUntil_Lambda_308,
    __args_2: TNode_Number,
) -> TNode_Number {
    JSCallReducerAssembler_ForZeroUntil_Lambda_308::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_fea99(
    __args: *mut JSCallReducerAssembler_Forever_Lambda,
    __args_2: TNode_Number,
) -> TNode<Boolean> {
    JSCallReducerAssembler_Forever_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_33397(
    __args: *mut JSCallReducerAssembler_For1ZeroUntil_Lambda_389,
    __args_2: TNode_Number,
) -> TNode<Boolean> {
    JSCallReducerAssembler_For1ZeroUntil_Lambda_389::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_5755c(
    __args: *mut JSCallReducerAssembler_For1ZeroUntil_Lambda_392,
    __args_2: TNode_Number,
) -> TNode_Number {
    JSCallReducerAssembler_For1ZeroUntil_Lambda_392::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_0a340(
    __args: *mut JSCallReducerAssembler_ThrowIfNotCallable_Lambda,
) {
    JSCallReducerAssembler_ThrowIfNotCallable_Lambda::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_0c572(
    __args: *mut IteratingArrayBuiltinHelper_ctor_Lambda,
    __args_2: MapRef,
) -> bool {
    IteratingArrayBuiltinHelper_ctor_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_c1ab7(
    __args: *mut JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5892,
) -> TNode<Object> {
    JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5892::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_1ed53(
    __args: *mut JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5901,
) -> TNode<Object> {
    JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5901::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_2bd3b(
    __args: *mut PromiseBuiltinReducerAssembler_CallPromiseExecutor_Lambda,
) -> TNode<Object> {
    PromiseBuiltinReducerAssembler_CallPromiseExecutor_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_94eb4(
    __args: *mut PromiseBuiltinReducerAssembler_CallPromiseReject_Lambda,
) -> TNode<Object> {
    PromiseBuiltinReducerAssembler_CallPromiseReject_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_a8d59(
    __args: *mut JSCallReducerAssembler_ctor_Lambda,
    __args_2: *mut Node,
) {
    JSCallReducerAssembler_ctor_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_821d3(
    __args: *mut JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8729,
) -> TNode_Number {
    JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8729::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_a9be2(
    __args: *mut JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8730,
) -> TNode_Number {
    JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8730::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_feaba(
    __args: *mut JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8819,
) -> TNode_Number {
    JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8819::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b8014(
    __args: *mut JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8820,
) -> TNode_Number {
    JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8820::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_d46fd(
    __args: *mut JSCallReducerAssembler_JSCall2_Lambda,
) -> TNode<Object> {
    JSCallReducerAssembler_JSCall2_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_dbbfb(
    __args: *mut JSCallReducerAssembler_JSCall3_Lambda,
) -> TNode<Object> {
    JSCallReducerAssembler_JSCall3_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_623f9(
    __args: *mut JSCallReducerAssembler_JSCall4_Lambda,
) -> TNode<Object> {
    JSCallReducerAssembler_JSCall4_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_3ca06(
    __args: *mut JSCallReducerAssembler_CopyNode_Lambda,
) -> TNode<Object> {
    JSCallReducerAssembler_CopyNode_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_ref_Lambda_ref_MapRef_ref_88_78cc3(
    __args: *mut JSNativeContextSpecialization_RemoveImpossibleMaps_Lambda,
    __args_2: MapRef,
) -> bool {
    JSNativeContextSpecialization_RemoveImpossibleMaps_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_94e51(
    __args: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4063,
    __args_2: *mut Node,
) {
    JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4063::call(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_ace8a(
    __args: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4085,
    __args_2: *mut Node,
) {
    JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4085::call(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_9dbbd(
    __args: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4169,
    __args_2: *mut Node,
) {
    JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4169::call(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_19bf8(
    __args: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4336,
    __args_2: *mut Node,
) {
    JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4336::call(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_9246a(
    __args: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4339,
) -> TNode<Boolean> {
    JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4339::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_69745(
    __args: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4340,
) -> TNode<Boolean> {
    JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4340::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_88_7edd4(
    __args: *mut hash_value_Lambda,
    __args_2: monostate,
) -> usize {
    hash_value_Lambda::call_monostate(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_88_a67e8(
    __args: *mut op_shl_Lambda,
    __args_2: monostate,
) {
    op_shl_Lambda::call_monostate(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_BinaryOperationHint_ref(__args: *mut op_shl_Lambda, __args_2: BinaryOperationHint) {
    op_shl_Lambda::call_BinaryOperationHint(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_CompareOperationHint_ref(__args: *mut op_shl_Lambda, __args_2: CompareOperationHint) {
    op_shl_Lambda::call_CompareOperationHint(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_88_768fc(
    __args: *mut JSTypeHintLowering_BuildDeoptIfFeedbackIsInsufficient_Lambda,
    __args_2: monostate,
) -> bool {
    JSTypeHintLowering_BuildDeoptIfFeedbackIsInsufficient_Lambda::call_monostate(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_515fe(
    __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_1665,
) -> TNode<Object> {
    JSTypedLowering_ReduceJSLoadContext_Lambda_1665::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ebab9(
    __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_1666,
) -> TNode<Object> {
    JSTypedLowering_ReduceJSLoadContext_Lambda_1666::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e858d(
    __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1670,
) -> TNode<Object> {
    JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1670::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_52d76(
    __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1680,
) -> TNode<Object> {
    JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1680::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_4ec1e(
    __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1685,
) -> TNode<Object> {
    JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1685::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_a344e(
    __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1689,
) -> TNode_Number {
    JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1689::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_5f3b7(
    __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1694,
) -> TNode_Number {
    JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1694::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e19dd(
    __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1703,
) -> TNode<Object> {
    JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1703::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_78122(
    __args: *mut JSTypedLowering_ReduceJSStoreContext_Lambda_1759,
) {
    JSTypedLowering_ReduceJSStoreContext_Lambda_1759::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_0030b(
    __args: *mut JSTypedLowering_ReduceJSStoreContext_Lambda_1763,
) {
    JSTypedLowering_ReduceJSStoreContext_Lambda_1763::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ff915(
    __args: *mut JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1767,
) {
    JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1767::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_59e80(
    __args: *mut JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1772,
) {
    JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1772::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_e1e07(
    __args: *mut MapInference_RelyOnMapsHelper_Lambda,
    __args_2: MapRef,
) -> bool {
    MapInference_RelyOnMapsHelper_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_InstanceType_Lambda_ref_InstanceType_ref_88_245e9(
    __args: *mut MapInference_AllOfInstanceTypesAre_Lambda,
    __args_2: InstanceType,
) -> bool {
    MapInference_AllOfInstanceTypesAre_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_InstanceType_Lambda_ref_InstanceType_ref_88_1f7df(
    __args: *mut MapInference_AnyOfInstanceTypesAre_Lambda,
    __args_2: InstanceType,
) -> bool {
    MapInference_AnyOfInstanceTypesAre_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_a845b(
    __args: *mut MapInference_AllOfInstanceTypesUnsafe_Lambda,
    __args_2: MapRef,
) -> bool {
    MapInference_AllOfInstanceTypesUnsafe_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_691ea(
    __args: *mut MapInference_AnyOfInstanceTypesUnsafe_Lambda,
    __args_2: MapRef,
) -> bool {
    MapInference_AnyOfInstanceTypesUnsafe_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_88_06242(
    __args: *mut Pipeline_NewCSLinkageCodeStubBuiltinCompilationJob_Lambda,
    __args_2: *mut Zone,
) -> *mut CallDescriptor {
    Pipeline_NewCSLinkageCodeStubBuiltinCompilationJob_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_88_32ef7(
    __args: *mut Pipeline_NewJSLinkageCodeStubBuiltinCompilationJob_Lambda,
    __args_2: *mut Zone,
) -> *mut CallDescriptor {
    Pipeline_NewJSLinkageCodeStubBuiltinCompilationJob_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_88_7b498(
    __args: *mut Pipeline_NewBytecodeHandlerCompilationJob_Lambda,
    __args_2: *mut Zone,
) -> *mut CallDescriptor {
    Pipeline_NewBytecodeHandlerCompilationJob_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_88_365a6(
    __args: *mut Pipeline_NewBytecodeHandlerCompilationJobTSA_Lambda,
    __args_2: *mut Zone,
) -> *mut CallDescriptor {
    Pipeline_NewBytecodeHandlerCompilationJobTSA_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_ref_Lambda_ref_MapRef_ref_88_b8acd(
    __args: *mut PropertyAccessBuilder_TryFoldLoadConstantDataField_Lambda,
    __args_2: MapRef,
) -> bool {
    PropertyAccessBuilder_TryFoldLoadConstantDataField_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_4f2b(
    __args: *mut ResolveAll_Lambda<Assembler_GraphVisitor_bef9, tuple_ConstOrV_Smi_Tagged_Smi>,
    __args_2: *const ConstOrV<Smi, Tagged_Smi>,
) -> __Cr_tuple_39ed7<V<Smi>> {
    ResolveAll_Lambda::<Assembler_GraphVisitor_bef9, tuple_ConstOrV_Smi_Tagged_Smi>::detail_call_const_ConstOrV_Smi_Tagged_Smi_ConstOrV_Smi_Tagged_Smi_ref_const_368_fca11(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_df37(
    __args: *mut ResolveAll_Lambda<Assembler_728f, tuple_ConstOrV_Smi_Tagged_Smi>,
    __args_2: *const ConstOrV<Smi, Tagged_Smi>,
) -> __Cr_tuple_39ed7<V<Smi>> {
    ResolveAll_Lambda::<Assembler_728f, tuple_ConstOrV_Smi_Tagged_Smi>::detail_call_const_ConstOrV_Smi_Tagged_Smi_ConstOrV_Smi_Tagged_Smi_ref_const_368_22670(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ConstOrV_Float64_f64_ref_Lambda_ref_ConstOrV_Float64_f64_ref_88_7dab2(
    __args: *mut ResolveAll_baf8_Lambda,
    __args_2: *const ConstOrV_Float64_f64,
) -> tuple_V_Float64 {
    ResolveAll_baf8_Lambda::detail_call_const_ConstOrV_Float64_f64_ConstOrV_Float64_f64_ref_const_368_45ec5(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ConstOrV_Float64_f64_ref_Lambda_ref_ConstOrV_Float64_f64_ref_88_8379c(
    __args: *mut ResolveAll_4247_Lambda,
    __args_2: *const ConstOrV_Float64_f64,
) -> tuple_V_Float64 {
    ResolveAll_4247_Lambda::detail_call_const_ConstOrV_Float64_f64_ConstOrV_Float64_f64_ref_const_368_b1539(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ConstOrV_Float64_f64_ref_Lambda_ref_ConstOrV_Float64_f64_ref_88_4d02e(
    __args: *mut ResolveAll_508f_Lambda,
    __args_2: *const ConstOrV_Float64_f64,
) -> tuple_V_Float64 {
    ResolveAll_508f_Lambda::detail_call_const_ConstOrV_Float64_f64_ConstOrV_Float64_f64_ref_const_368_3a92d(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_1227(
    __args: *mut ResolveAll_Lambda<Assembler_GraphVisitor_bef9, tuple_c903>,
    __args_2: *const ConstOrV_Word32_u32,
    __args_3: *const ConstOrV_Word32_u32,
) -> tuple_V_Word32_V_Word32 {
    ResolveAll_Lambda::<Assembler_GraphVisitor_bef9, tuple_c903>::call_628b(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ConstOrV_Word32_u32_ref_Lambda_ref_ConstOrV_Word32_u32_ref_88_d918f(
    __args: *mut ResolveAll_6626_Lambda,
    __args_2: *const ConstOrV_Word32_u32,
) -> tuple_V_Word32 {
    ResolveAll_6626_Lambda::detail_call_const_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ref_const_368_2269e(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ConstOrV_Word32_u32_ref_Lambda_ref_ConstOrV_Word32_u32_ref_88_40098(
    __args: *mut ResolveAll_f399_Lambda,
    __args_2: *const ConstOrV_Word32_u32,
) -> tuple_V_Word32 {
    ResolveAll_f399_Lambda::detail_call_const_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ref_const_368_9f842(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ConstOrV_Word32_u32_ref_Lambda_ref_ConstOrV_Word32_u32_ref_88_eb5a9(
    __args: *mut ResolveAll_929e_Lambda,
    __args_2: *const ConstOrV_Word32_u32,
) -> tuple_V_Word32 {
    ResolveAll_929e_Lambda::detail_call_const_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ref_const_368_5ba05(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ConstOrV_Word32_u32_ref_Lambda_ref_ConstOrV_Word32_u32_ref_88_47dbc(
    __args: *mut ResolveAll_4e1a_Lambda,
    __args_2: *const ConstOrV_Word32_u32,
) -> tuple_V_Word32 {
    ResolveAll_4e1a_Lambda::detail_call_const_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ref_const_368_3d532(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ConstOrV_Word64_usize_ref_Lambda_ref_ConstOrV_Word64_usize_ref_88_fa3e4(
    __args: *mut ResolveAll_ba01_Lambda,
    __args_2: *const ConstOrV_Word64_usize,
) -> tuple_V_Word64 {
    ResolveAll_ba01_Lambda::detail_call_const_ConstOrV_Word64_usize_ConstOrV_Word64_usize_ref_const_368_eae33(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ConstOrV_Word64_usize_ref_Lambda_ref_ConstOrV_Word64_usize_ref_88_8516b(
    __args: *mut ResolveAll_8ce9_Lambda,
    __args_2: *const ConstOrV_Word64_usize,
) -> tuple_V_Word64 {
    ResolveAll_8ce9_Lambda::detail_call_const_ConstOrV_Word64_usize_ConstOrV_Word64_usize_ref_const_368_f9d6e(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ConstOrV_Word64_usize_ref_Lambda_ref_ConstOrV_Word64_usize_ref_88_01187(
    __args: *mut ResolveAll_dc3b_Lambda,
    __args_2: *const ConstOrV_Word64_usize,
) -> tuple_V_Word64 {
    ResolveAll_dc3b_Lambda::detail_call_const_ConstOrV_Word64_usize_ConstOrV_Word64_usize_ref_const_368_dbeab(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_1b8e(
    __args: *mut ResolveAll_Lambda<Assembler_GraphVisitor_c47c, tuple_V_Object_0ee8>,
    __args_2: V<Object>,
    __args_3: *const ConstOrV_Word32_u32,
    __args_4: *const ConstOrV_Word32_u32,
) -> tuple_V_Object_V_Word32_V_Word32 {
    ResolveAll_Lambda::<Assembler_GraphVisitor_c47c, tuple_V_Object_0ee8>::call_const_V_Object_426e(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_35c8(
    __args: *mut ResolveAll_Lambda<Assembler_GraphVisitor_bef9, tuple_V_Object_0ee8>,
    __args_2: V<Object>,
    __args_3: *const ConstOrV_Word32_u32,
    __args_4: *const ConstOrV_Word32_u32,
) -> tuple_V_Object_V_Word32_V_Word32 {
    ResolveAll_Lambda::<Assembler_GraphVisitor_bef9, tuple_V_Object_0ee8>::call_const_V_Object_71cb(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_6167(
    __args: *mut ResolveAll_Lambda<Assembler_GraphVisitor_c47c, tuple_V_Object_7238>,
    __args_2: V<Object>,
    __args_3: *const ConstOrV_Word64_usize,
    __args_4: *const ConstOrV_Word32_u32,
) -> tuple_V_Object_V_Word64_V_Word32 {
    ResolveAll_Lambda::<Assembler_GraphVisitor_c47c, tuple_V_Object_7238>::call_const_V_Object_fdef(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_cfb0(
    __args: *mut ResolveAll_Lambda<Assembler_GraphVisitor_bef9, tuple_V_Object_7238>,
    __args_2: V<Object>,
    __args_3: *const ConstOrV_Word64_usize,
    __args_4: *const ConstOrV_Word32_u32,
) -> tuple_V_Object_V_Word64_V_Word32 {
    ResolveAll_Lambda::<Assembler_GraphVisitor_bef9, tuple_V_Object_7238>::call_const_V_Object_b03a(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_b84c9(
    __args: *mut Assembler_GraphVisitor_5b86_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_GraphVisitor_5b86_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_a3cfa(
    __args: *mut Assembler_GraphVisitor_bef9_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_GraphVisitor_bef9_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_e6ed0(
    __args: *mut Assembler_728f_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_728f_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_bda19(
    __args: *mut Assembler_GraphVisitor_46d9_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_GraphVisitor_46d9_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_61ca(
    __args: *mut Graph_BlockOf_Lambda_686,
    __args_2: OpIndex,
    __args_3: *mut Block,
) -> bool {
    Graph_BlockOf_Lambda_686::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_9a9b(
    __args: *mut Graph_BlockOf_Lambda_691,
    __args_2: OpIndex,
    __args_3: *mut Block,
) -> bool {
    Graph_BlockOf_Lambda_691::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_Case_ref_Case_ref(
    __args: *mut IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_256,
    __args_2: SwitchOp_Case,
    __args_3: SwitchOp_Case,
) -> bool {
    IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_256::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b7d6c(
    __args: *mut MachineLoweringReducer_d739_ReduceNewArray_Lambda,
) -> V<WordWithBits<32>> {
    MachineLoweringReducer_d739_ReduceNewArray_Lambda::turboshaft_call_const_c3208(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_992ef(
    __args: *mut MachineLoweringReducer_d739_ReduceDoubleArrayMinMax_Lambda,
) -> V<WordWithBits<32>> {
    MachineLoweringReducer_d739_ReduceDoubleArrayMinMax_Lambda::turboshaft_call_const_82105(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_d3596(
    __args: *mut MachineLoweringReducer_d739_CreateSubstring_Lambda_2904,
) -> V<WordWithBits<32>> {
    MachineLoweringReducer_d739_CreateSubstring_Lambda_2904::turboshaft_call_const_48ad1(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_eccac(
    __args: *mut MachineLoweringReducer_d739_CreateSubstring_Lambda_2915,
) -> V<WordWithBits<32>> {
    MachineLoweringReducer_d739_CreateSubstring_Lambda_2915::turboshaft_call_const_8e57c(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_77d46(
    __args: *mut MachineLoweringReducer_d739_ReduceStringLocaleCompareIntl_Lambda_3259,
) -> V<WordWithBits<32>> {
    MachineLoweringReducer_d739_ReduceStringLocaleCompareIntl_Lambda_3259::turboshaft_call_const_d7ac4(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_db407(
    __args: *mut ValueNeedsWriteBarrier_Lambda,
    __args_2: OpIndex,
) -> bool {
    ValueNeedsWriteBarrier_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_Case_ref(__args: *mut IsUnlikelySuccessor_Lambda, __args_2: SwitchOp_Case) -> bool {
    IsUnlikelySuccessor_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_2eae(
    __args: *mut PrintTurboshaftGraphForTurbolizer_Lambda_101,
    __args_2: *mut ostream,
    __args_3: *const Graph,
    __args_4: OpIndex,
) -> bool {
    PrintTurboshaftGraphForTurbolizer_Lambda_101::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_d2e2(
    __args: *mut PrintTurboshaftGraphForTurbolizer_Lambda_74,
    __args_2: *mut ostream,
    __args_3: *const Graph,
    __args_4: OpIndex,
) -> bool {
    PrintTurboshaftGraphForTurbolizer_Lambda_74::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_8bbd(
    __args: *mut PrintTurboshaftGraphForTurbolizer_Lambda_82,
    __args_2: *mut ostream,
    __args_3: *const Graph,
    __args_4: OpIndex,
) -> bool {
    PrintTurboshaftGraphForTurbolizer_Lambda_82::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_1546(
    __args: *mut PrintTurboshaftGraphForTurbolizer_Lambda_93,
    __args_2: *mut ostream,
    __args_3: *const Graph,
    __args_4: OpIndex,
) -> bool {
    PrintTurboshaftGraphForTurbolizer_Lambda_93::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_i8_ref(__args: *mut NormalizePhaseName_Lambda_61, __args_2: i8) -> bool {
    NormalizePhaseName_Lambda_61::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_88_366f1(
    __args: *mut TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_414,
    __args_2: OpIndex,
) -> Type {
    TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_414::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_OpIndex_Type_ref(
    __args: *mut TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_415,
    __args_2: OpIndex,
    __args_3: *const Type,
) {
    TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_415::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_88_14547(
    __args: *mut TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_245,
    __args_2: OpIndex,
) -> Type {
    TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_245::turboshaft_call_OpIndex_const_1041c(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_88_2df91(
    __args: *mut TypeInferenceReducer_RefineTypesAfterBranch_Lambda_245<EmitProjectionReducer_511d>,
    __args_2: OpIndex,
) -> Type {
    TypeInferenceReducer_RefineTypesAfterBranch_Lambda_245::<EmitProjectionReducer_511d>::turboshaft_call_OpIndex_const_866c3(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f64_ref_Lambda_ref_f64_ref_88_6503a(
    __args: *mut FloatOperationTyper_Set_Lambda_427<64>,
    __args_2: f64,
) -> bool {
    FloatOperationTyper_Set_Lambda_427::<64>::call_f64(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f32_ref_Lambda_ref_f32_ref_88_1bc37(
    __args: *mut FloatOperationTyper_Set_Lambda_427<32>,
    __args_2: f32,
) -> bool {
    FloatOperationTyper_Set_Lambda_427::<32>::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f64_ref_Lambda_ref_f64_ref_88_76e94(
    __args: *mut FloatOperationTyper_Set_Lambda_430<64>,
    __args_2: f64,
) -> bool {
    FloatOperationTyper_Set_Lambda_430::<64>::call_f64(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f32_ref_Lambda_ref_f32_ref_88_02b50(
    __args: *mut FloatOperationTyper_Set_Lambda_430<32>,
    __args_2: f32,
) -> bool {
    FloatOperationTyper_Set_Lambda_430::<32>::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f64_ref_Lambda_ref_f64_ref_88_5ca21(
    __args: *mut FloatOperationTyper_ProductSet_Lambda_496<64>,
    __args_2: f64,
) -> bool {
    FloatOperationTyper_ProductSet_Lambda_496::<64>::call_f64(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f32_ref_Lambda_ref_f32_ref_88_fdfd6(
    __args: *mut FloatOperationTyper_ProductSet_Lambda_496<32>,
    __args_2: f32,
) -> bool {
    FloatOperationTyper_ProductSet_Lambda_496::<32>::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f64_ref_Lambda_ref_f64_ref_88_a64c8(
    __args: *mut FloatOperationTyper_ProductSet_Lambda_499<64>,
    __args_2: f64,
) -> bool {
    FloatOperationTyper_ProductSet_Lambda_499::<64>::call_f64(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f32_ref_Lambda_ref_f32_ref_88_f30ab(
    __args: *mut FloatOperationTyper_ProductSet_Lambda_499<32>,
    __args_2: f32,
) -> bool {
    FloatOperationTyper_ProductSet_Lambda_499::<32>::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_88_617e3(
    __args: *mut FloatOperationTyper_Add_Lambda<64>,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    FloatOperationTyper_Add_Lambda::<64>::call_f64(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_88_d7a09(
    __args: *mut FloatOperationTyper_Add_Lambda<32>,
    __args_2: f32,
    __args_3: f32,
) -> f32 {
    FloatOperationTyper_Add_Lambda::<32>::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_88_1cf95(
    __args: *mut FloatOperationTyper_Subtract_Lambda<64>,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    FloatOperationTyper_Subtract_Lambda::<64>::call_f64(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_88_932de(
    __args: *mut FloatOperationTyper_Subtract_Lambda<32>,
    __args_2: f32,
    __args_3: f32,
) -> f32 {
    FloatOperationTyper_Subtract_Lambda::<32>::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_88_482a0(
    __args: *mut FloatOperationTyper_Multiply_Lambda<64>,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    FloatOperationTyper_Multiply_Lambda::<64>::call_f64(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_88_005c3(
    __args: *mut FloatOperationTyper_Multiply_Lambda<32>,
    __args_2: f32,
    __args_3: f32,
) -> f32 {
    FloatOperationTyper_Multiply_Lambda::<32>::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_88_72048(
    __args: *mut FloatOperationTyper_Divide_Lambda<64>,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    FloatOperationTyper_Divide_Lambda::<64>::call_f64(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_88_40e5c(
    __args: *mut FloatOperationTyper_Divide_Lambda<32>,
    __args_2: f32,
    __args_3: f32,
) -> f32 {
    FloatOperationTyper_Divide_Lambda::<32>::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_88_cfa71(
    __args: *mut FloatOperationTyper_Min_Lambda<64>,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    FloatOperationTyper_Min_Lambda::<64>::call_f64(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_88_eef05(
    __args: *mut FloatOperationTyper_Min_Lambda<32>,
    __args_2: f32,
    __args_3: f32,
) -> f32 {
    FloatOperationTyper_Min_Lambda::<32>::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_88_cfbae(
    __args: *mut FloatOperationTyper_Max_Lambda<64>,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    FloatOperationTyper_Max_Lambda::<64>::call_f64(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_88_f9f19(
    __args: *mut FloatOperationTyper_Max_Lambda<32>,
    __args_2: f32,
    __args_3: f32,
) -> f32 {
    FloatOperationTyper_Max_Lambda::<32>::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_88_dcbff(
    __args: *mut FloatOperationTyper_Power_Lambda<64>,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    FloatOperationTyper_Power_Lambda::<64>::call_f64(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_88_e3057(
    __args: *mut FloatOperationTyper_Power_Lambda<32>,
    __args_2: f32,
    __args_3: f32,
) -> f32 {
    FloatOperationTyper_Power_Lambda::<32>::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_5213c(
    __args: *mut GetWindows_Lambda,
    __args_2: u8,
) -> bool {
    GetWindows_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_IsStaticFlag_Lambda_ref_IsStaticFlag_ref_88_e99dd(
    __args: *mut GetPrivateMembers_Lambda_292,
    __args_2: IsStaticFlag,
) -> bool {
    GetPrivateMembers_Lambda_292::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_IsStaticFlag_Lambda_ref_IsStaticFlag_ref_88_1c68b(
    __args: *mut GetPrivateMembers_Lambda_295,
    __args_2: IsStaticFlag,
) -> bool {
    GetPrivateMembers_Lambda_295::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_ec36(
    __args: *mut GetPrivateMembers_Lambda_314,
    __args_2: VariableMode,
    __args_3: Handle<String_>,
    __args_4: Handle<Object>,
) {
    GetPrivateMembers_Lambda_314::call(
        __args,
        __args_2,
        DirectHandle::<String_>::internal_new_T_674_f08ef(__args_3),
        DirectHandle::<Object>::internal_new_T_674_f08ef(__args_4),
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_28fe(
    __args: *mut GetPrivateMembers_Lambda_359,
    __args_2: VariableMode,
    __args_3: Handle<String_>,
    __args_4: Handle<Object>,
) {
    GetPrivateMembers_Lambda_359::call(
        __args,
        __args_2,
        DirectHandle::<String_>::internal_new_T_674_f08ef(__args_3),
        DirectHandle::<Object>::internal_new_T_674_f08ef(__args_4),
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_ebb1(
    __args: *mut ScopeIterator_DeclaresLocals_Lambda,
    __args_2: DirectHandle<String_>,
    __args_3: DirectHandle<Object>,
    __args_4: ScopeIterator_ScopeType,
) -> bool {
    ScopeIterator_DeclaresLocals_Lambda::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_e2a6(
    __args: *mut ScopeIterator_GetVariableInfo_Lambda,
    __args_2: DirectHandle<String_>,
    __args_3: DirectHandle<Object>,
    __args_4: ScopeIterator_ScopeType,
) -> bool {
    ScopeIterator_GetVariableInfo_Lambda::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_28b7(
    __args: *mut ScopeIterator_ScopeObject_Lambda,
    __args_2: DirectHandle<String_>,
    __args_3: DirectHandle<Object>,
    __args_4: ScopeIterator_ScopeType,
) -> bool {
    ScopeIterator_ScopeObject_Lambda::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_88_b8337(
    __args: *mut Debug_ClearAllBreakPoints_Lambda,
    __args_2: Handle<DebugInfo>,
) {
    Debug_ClearAllBreakPoints_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_88_f3a21(
    __args: *mut Debug_RemoveAllCoverageInfos_Lambda,
    __args_2: Handle<DebugInfo>,
) {
    Debug_RemoveAllCoverageInfos_Lambda::call(__args, DirectHandle::<DebugInfo>::internal_new_T_674_f08ef(__args_2));
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_88_1ad4f(
    __args: *mut Debug_ClearAllDebuggerHints_Lambda,
    __args_2: Handle<DebugInfo>,
) {
    Debug_ClearAllDebuggerHints_Lambda::call(__args, DirectHandle::<DebugInfo>::internal_new_T_674_f08ef(__args_2));
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_PromiseHandler(
    __args: *mut Debug_OnException_Lambda,
    __args_2: Isolate_PromiseHandler,
) {
    Debug_OnException_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_9b0ab(
    __args: *mut op_shl_Lambda_286,
    __args_2: u32,
) -> bool {
    op_shl_Lambda_286::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_514b(
    __args: *mut PCIsInCodePages_Lambda,
    __args_2: MemoryRange,
    __args_3: MemoryRange,
) -> bool {
    PCIsInCodePages_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_d9f3(
    __args: *mut Isolate_CompactMicrotaskQueues_Lambda,
    __args_2: *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
) -> bool {
    Isolate_CompactMicrotaskQueues_Lambda::call_5312(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_i8_ptr_ref_i32_ref(
    __args: *mut GetFlagByName_Lambda,
    __args_2: *const i8,
    __args_3: i32,
) -> bool {
    GetFlagByName_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_Flag_ref_void_ptr_ref(
    __args: *mut FindFlagByPointer_Lambda,
    __args_2: *mut Flag,
    __args_3: *const rt::c_void,
) -> bool {
    FindFlagByPointer_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_003ce(
    __args: *mut GlobalHandles_PostGarbageCollectionProcessing_Lambda,
) {
    GlobalHandles_PostGarbageCollectionProcessing_Lambda::call(__args);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_2e66(
    __args: *mut ConservativeTracedHandlesNodeScanner_TryFindNode_Lambda,
    __args_2: *const rt::c_void,
    __args_3: pair<*const rt::c_void, *const rt::c_void>,
) -> bool {
    ConservativeTracedHandlesNodeScanner_TryFindNode_Lambda::call_be5c(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_668d(
    __args: *mut AllocationCounter_InvokeAllocationObservers_Lambda,
    __args_2: *mut AllocationCounter_AllocationObserverCounter,
) -> bool {
    AllocationCounter_InvokeAllocationObservers_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_ef50(
    __args: *mut AllocationCounter_RemoveAllocationObserver_Lambda,
    __args_2: *mut AllocationCounter_AllocationObserverCounter,
) -> bool {
    AllocationCounter_RemoveAllocationObserver_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Entry_ptr_ref_Lambda_ref_Entry_ptr_ref_88_6531c(
    __args: *mut FreeList_IsEmpty_Lambda,
    __args_2: *mut FreeList_Entry,
) -> bool {
    FreeList_IsEmpty_Lambda::call_Entry(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_637d(
    __args: *mut PersistentRegionBase_Iterate_Lambda,
    __args_2: unique_ptr_array_PersistentNode_256,
) -> bool {
    PersistentRegionBase_Iterate_Lambda::call_4139(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_PreFinalizer_ref(
    __args: *mut PreFinalizerHandler_InvokePreFinalizers_Lambda,
    __args_2: PreFinalizer,
) -> bool {
    PreFinalizerHandler_InvokePreFinalizers_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_7aa2(
    __args: *mut OldToNewRememberedSet_RememberedInConstructionObjects_Reset_Lambda,
    __args_2: *mut HeapObjectHeader,
) -> bool {
    OldToNewRememberedSet_RememberedInConstructionObjects_Reset_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_SweepingState_ref(
    __args: *mut Sweeper_SweeperImpl_FinishIfOutOfWork_Lambda,
    __args_2: *mut SweepingState,
) -> bool {
    Sweeper_SweeperImpl_FinishIfOutOfWork_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_BasePage_ptr_ref(
    __args: *mut PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_932,
    __args_2: *mut BasePage,
) -> bool {
    PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_932::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_CallbackData_ref_Lambda_ref_CallbackData_ref_88_1d328(
    __args: *mut GCCallbacksInSafepoint_FindCallback_Lambda,
    __args_2: *mut GCCallbacksInSafepoint_CallbackData,
) -> bool {
    GCCallbacksInSafepoint_FindCallback_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_CallbackData_ref_Lambda_ref_CallbackData_ref_88_24bd8(
    __args: *mut GCCallbacks_FindCallback_Lambda,
    __args_2: *mut GCCallbacks_CallbackData,
) -> bool {
    GCCallbacks_FindCallback_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_118e(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2835,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    MarkCompactCollector_ClearNonLiveReferences_Lambda_2835::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_20e5(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2864,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    MarkCompactCollector_ClearNonLiveReferences_Lambda_2864::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_07b9(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2875,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    MarkCompactCollector_ClearNonLiveReferences_Lambda_2875::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_67d2(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2896,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    MarkCompactCollector_ClearNonLiveReferences_Lambda_2896::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_a18f(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2911,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    MarkCompactCollector_ClearNonLiveReferences_Lambda_2911::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_a5af(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2925,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    MarkCompactCollector_ClearNonLiveReferences_Lambda_2925::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_b4ca(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2968,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    MarkCompactCollector_ClearNonLiveReferences_Lambda_2968::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_f809(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2976,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    MarkCompactCollector_ClearNonLiveReferences_Lambda_2976::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_b203(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2988,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    MarkCompactCollector_ClearNonLiveReferences_Lambda_2988::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_72f7(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3000,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    MarkCompactCollector_ClearNonLiveReferences_Lambda_3000::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_9aa2(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3021,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    MarkCompactCollector_ClearNonLiveReferences_Lambda_3021::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_efe9(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3042,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    MarkCompactCollector_ClearNonLiveReferences_Lambda_3042::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_c3a3(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3063,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    MarkCompactCollector_ClearNonLiveReferences_Lambda_3063::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_1bc0(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3102,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    MarkCompactCollector_ClearNonLiveReferences_Lambda_3102::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_860c(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3121,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    MarkCompactCollector_ClearNonLiveReferences_Lambda_3121::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_530e(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3130,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    MarkCompactCollector_ClearNonLiveReferences_Lambda_3130::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_bbb3(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3138,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    MarkCompactCollector_ClearNonLiveReferences_Lambda_3138::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_e54f(
    __args: *mut MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3301,
    __args_2: Tagged_HeapObject,
    __args_3: CompressedObjectSlot,
    __args_4: Tagged_HeapObject,
) {
    MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3301::call(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_fd50(
    __args: *mut MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3372,
    __args_2: Tagged_HeapObject,
    __args_3: CompressedObjectSlot,
    __args_4: Tagged_HeapObject,
) {
    MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3372::call(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_267e(
    __args: *mut MarkCompactCollector_FlushSFI_Lambda,
    __args_2: Tagged_HeapObject,
    __args_3: CompressedObjectSlot,
    __args_4: Tagged_HeapObject,
) {
    MarkCompactCollector_FlushSFI_Lambda::call(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_91be(
    __args: *mut MarkCompactCollector_ClearFlushedJsFunctions_Lambda,
    __args_2: Tagged_HeapObject,
    __args_3: CompressedObjectSlot,
    __args_4: Tagged_HeapObject,
) {
    MarkCompactCollector_ClearFlushedJsFunctions_Lambda::call(
        __args,
        __args_2,
        __args_3,
        Tagged_Object::new_TaggedImpl_1_usize(__args_4.base),
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_f03a(
    __args: *mut MarkCompactCollector_ProcessJSWeakRefs_Lambda,
    __args_2: Tagged_HeapObject,
    __args_3: CompressedObjectSlot,
    __args_4: Tagged_HeapObject,
) {
    MarkCompactCollector_ProcessJSWeakRefs_Lambda::call(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_NormalPage_ptr(
    __args: *mut MarkCompactCollector_EvacuatePrologue_Lambda,
    __args_2: *mut NormalPage,
) -> bool {
    MarkCompactCollector_EvacuatePrologue_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_f499(__args: *mut MarkingWorklists_Local_ctor_Lambda, __args_2: ContextWorklistPair) {
    MarkingWorklists_Local_ctor_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_Local_ref(
    __args: *mut MarkingWorklists_Local_ShareWork_Lambda,
    __args_2: *mut Worklist_Local<Tagged_HeapObject, 64>,
) {
    MarkingWorklists_Local_ShareWork_Lambda::call_Local(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_cda5(
    __args: *mut MarkingWorklists_Local_PopContext_Lambda_228,
    __args_2: pair<usize, u32>,
) -> bool {
    MarkingWorklists_Local_PopContext_Lambda_228::call_const_pair_const_usize_u32(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_ff33(
    __args: *mut MarkingWorklists_Local_PopContext_Lambda_246,
    __args_2: pair<usize, u32>,
) -> bool {
    MarkingWorklists_Local_PopContext_Lambda_246::call_const_pair_const_usize_u32(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_f2f5(__args: *mut MarkingWorklists_Print_Lambda, __args_2: *mut ContextWorklistPair) {
    MarkingWorklists_Print_Lambda::call_ContextWorklistPair(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_74ec(
    __args: *mut MarkingWorklists_IsEmpty_Lambda,
    __args_2: ContextWorklistPair,
) -> bool {
    MarkingWorklists_IsEmpty_Lambda::call_const_ContextWorklistPair(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_a1c6f(
    __args: *mut MemoryMeasurement_ScheduleReportingTask_Lambda,
) {
    MemoryMeasurement_ScheduleReportingTask_Lambda::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_d753b(__args: *mut MemoryMeasurement_ScheduleGCTask_Lambda) {
    MemoryMeasurement_ScheduleGCTask_Lambda::call(__args);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_196c(
    __args: *mut MemoryPool_PoolImpl_ReleaseUpTo_Lambda<MemoryPool_PooledVirtualMemory>,
    __args_2: *mut MemoryPool_PooledVirtualMemory,
) -> bool {
    MemoryPool_PoolImpl_ReleaseUpTo_Lambda::<MemoryPool_PooledVirtualMemory>::call_PooledVirtualMemory_ref(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_PooledPage_ref_Lambda_ref_PooledPage_ref_88_8c60c(
    __args: *mut MemoryPool_PoolImpl_ReleaseUpTo_Lambda<PooledPage>,
    __args_2: *mut PooledPage,
) -> bool {
    MemoryPool_PoolImpl_ReleaseUpTo_Lambda::<PooledPage>::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_LargePage_ptr_ref(
    __args: *mut MemoryPool_LargePagePoolImpl_Add_Lambda,
    __args_2: *mut LargePage,
) -> bool {
    MemoryPool_LargePagePoolImpl_Add_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_PooledPage_ref_Lambda_ref_PooledPage_ref_88_adf45(
    __args: *mut MemoryPool_LargePagePoolImpl_ReleaseUpTo_Lambda,
    __args_2: *mut PooledPage,
) -> bool {
    MemoryPool_LargePagePoolImpl_ReleaseUpTo_Lambda::call_PooledPage(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_Tagged_HeapObject(
    __args: *mut ScavengerCollector_CollectGarbage_Lambda_1873,
    __args_2: Tagged_HeapObject,
) -> bool {
    ScavengerCollector_CollectGarbage_Lambda_1873::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_eb35(
    __args: *mut ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222,
    __args_2: Tagged_HeapObject,
    __args_3: CompressedObjectSlot,
    __args_4: Tagged_HeapObject,
) {
    ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222::call(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_Handle_Map(
    __args: *mut KeyedStoreIC_UpdateStoreElement_Lambda,
    __args_2: Handle<Map>,
) -> MaybeHandle<Map> {
    KeyedStoreIC_UpdateStoreElement_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_27a8(
    __args: *mut V8ConsoleMessageStorage_addMessage_Lambda,
    __args_2: *mut V8InspectorSessionImpl,
) {
    V8ConsoleMessageStorage_addMessage_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_c8ed(
    __args: *mut V8ConsoleMessageStorage_clear_Lambda,
    __args_2: *mut V8InspectorSessionImpl,
) {
    V8ConsoleMessageStorage_clear_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_7552(__args: *mut V8Console_Profile_Lambda, __args_2: *mut V8InspectorSessionImpl) {
    V8Console_Profile_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_2f93(
    __args: *mut V8Console_ProfileEnd_Lambda,
    __args_2: *mut V8InspectorSessionImpl,
) {
    V8Console_ProfileEnd_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_CachedScript_ref_Lambda_ref_CachedScript_ref_88_edee3(
    __args: *mut V8DebuggerAgentImpl_getScriptSource_Lambda,
    __args_2: *mut V8DebuggerAgentImpl_CachedScript,
) -> bool {
    V8DebuggerAgentImpl_getScriptSource_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_CachedScript_ref_Lambda_ref_CachedScript_ref_88_7828e(
    __args: *mut V8DebuggerAgentImpl_disassembleWasmModule_Lambda,
    __args_2: *mut V8DebuggerAgentImpl_CachedScript,
) -> bool {
    V8DebuggerAgentImpl_disassembleWasmModule_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_c3ba(
    __args: *mut V8Debugger_asyncParentFor_Lambda,
    __args_2: *const pair<i32, V8StackTraceId>,
) -> bool {
    V8Debugger_asyncParentFor_Lambda::call_pair_i32_V8StackTraceId(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_3f8f(__args: *mut V8Debugger_disable_Lambda, __args_2: *mut V8InspectorSessionImpl) {
    V8Debugger_disable_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_081a(
    __args: *mut V8Debugger_captureStackTrace_Lambda,
    __args_2: *mut V8InspectorSessionImpl,
) {
    V8Debugger_captureStackTrace_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_93e8(
    __args: *mut V8Debugger_quitMessageLoopIfAgentsFinishedInstrumentation_Lambda,
    __args_2: *mut V8InspectorSessionImpl,
) {
    V8Debugger_quitMessageLoopIfAgentsFinishedInstrumentation_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_cfd4(
    __args: *mut V8Debugger_handleProgramBreak_Lambda_528,
    __args_2: *mut V8InspectorSessionImpl,
) {
    V8Debugger_handleProgramBreak_Lambda_528::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_98dc(
    __args: *mut V8Debugger_handleProgramBreak_Lambda_552,
    __args_2: *mut V8InspectorSessionImpl,
) {
    V8Debugger_handleProgramBreak_Lambda_552::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_c540(
    __args: *mut V8Debugger_handleProgramBreak_Lambda_564,
    __args_2: *mut V8InspectorSessionImpl,
) {
    V8Debugger_handleProgramBreak_Lambda_564::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_972f(
    __args: *mut V8Debugger_handleProgramBreak_Lambda_574,
    __args_2: *mut V8InspectorSessionImpl,
) {
    V8Debugger_handleProgramBreak_Lambda_574::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_44ae(
    __args: *mut V8Debugger_ScriptCompiled_Lambda,
    __args_2: *mut V8InspectorSessionImpl,
) {
    V8Debugger_ScriptCompiled_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_bf0f(
    __args: *mut V8Debugger_BreakOnInstrumentation_Lambda_670,
    __args_2: *mut V8InspectorSessionImpl,
) {
    V8Debugger_BreakOnInstrumentation_Lambda_670::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_5d69(
    __args: *mut V8Debugger_BreakOnInstrumentation_Lambda_680,
    __args_2: *mut V8InspectorSessionImpl,
) {
    V8Debugger_BreakOnInstrumentation_Lambda_680::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_bfb1(
    __args: *mut V8Debugger_BreakOnInstrumentation_Lambda_699,
    __args_2: *mut V8InspectorSessionImpl,
) {
    V8Debugger_BreakOnInstrumentation_Lambda_699::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_cb22(
    __args: *mut V8Debugger_IsFunctionBlackboxed_Lambda,
    __args_2: *mut V8InspectorSessionImpl,
) {
    V8Debugger_IsFunctionBlackboxed_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_ca6c(
    __args: *mut V8Debugger_ShouldBeSkipped_Lambda,
    __args_2: *mut V8InspectorSessionImpl,
) {
    V8Debugger_ShouldBeSkipped_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_ee40(
    __args: *mut V8Debugger_ShouldEnterFunction_Lambda,
    __args_2: *mut V8InspectorSessionImpl,
) {
    V8Debugger_ShouldEnterFunction_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_6157(
    __args: *mut V8InspectorImpl_contextCreated_Lambda,
    __args_2: *mut V8InspectorSessionImpl,
) {
    V8InspectorImpl_contextCreated_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_f97d(
    __args: *mut V8InspectorImpl_contextCollected_Lambda,
    __args_2: *mut V8InspectorSessionImpl,
) {
    V8InspectorImpl_contextCollected_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_4d2f(
    __args: *mut V8InspectorImpl_resetContextGroup_Lambda,
    __args_2: *mut V8InspectorSessionImpl,
) {
    V8InspectorImpl_resetContextGroup_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_InspectedContext_ptr_Lambda_ref_InspectedContext_ptr_ref_88_e8dd5(
    __args: *mut V8InspectorSessionImpl_discardInjectedScripts_Lambda,
    __args_2: *mut InspectedContext,
) {
    V8InspectorSessionImpl_discardInjectedScripts_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_InspectedContext_ptr_Lambda_ref_InspectedContext_ptr_ref_88_912b7(
    __args: *mut V8InspectorSessionImpl_releaseObjectGroup_Lambda,
    __args_2: *mut InspectedContext,
) {
    V8InspectorSessionImpl_releaseObjectGroup_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_InspectedContext_ptr_Lambda_ref_InspectedContext_ptr_ref_88_f92ae(
    __args: *mut V8InspectorSessionImpl_setCustomObjectFormatterEnabled_Lambda,
    __args_2: *mut InspectedContext,
) {
    V8InspectorSessionImpl_setCustomObjectFormatterEnabled_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_InspectedContext_ptr_Lambda_ref_InspectedContext_ptr_ref_88_da085(
    __args: *mut V8InspectorSessionImpl_reportAllContexts_Lambda,
    __args_2: *mut InspectedContext,
) {
    V8InspectorSessionImpl_reportAllContexts_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_InspectedContext_ptr_Lambda_ref_InspectedContext_ptr_ref_88_435da(
    __args: *mut V8RuntimeAgentImpl_addBinding_Lambda,
    __args_2: *mut InspectedContext,
) {
    V8RuntimeAgentImpl_addBinding_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_d132(
    __args: *mut V8RuntimeAgentImpl_bindingCallback_Lambda,
    __args_2: *mut V8InspectorSessionImpl,
) {
    V8RuntimeAgentImpl_bindingCallback_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_InspectedContext_ptr_Lambda_ref_InspectedContext_ptr_ref_88_f7eff(
    __args: *mut V8RuntimeAgentImpl_restore_Lambda,
    __args_2: *mut InspectedContext,
) {
    V8RuntimeAgentImpl_restore_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_InspectedContext_ptr_Lambda_ref_InspectedContext_ptr_ref_88_55f91(
    __args: *mut V8RuntimeAgentImpl_reset_Lambda,
    __args_2: *mut InspectedContext,
) {
    V8RuntimeAgentImpl_reset_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_Bytecode_OperandScale(
    __args: *mut Interpreter_Initialize_Lambda,
    __args_2: Bytecode,
    __args_3: OperandScale,
) {
    Interpreter_Initialize_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_d1277(
    __args: *mut JsonParser_GetNextNonWhitespaceToken_Lambda<u8>,
    __args_2: u8,
) -> bool {
    JsonParser_GetNextNonWhitespaceToken_Lambda::<u8>::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_791b2(
    __args: *mut JsonParser_GetNextNonWhitespaceToken_Lambda<u16>,
    __args_2: u16,
) -> bool {
    JsonParser_GetNextNonWhitespaceToken_Lambda::<u16>::call_u16(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_64bfa(
    __args: *mut JsonParser_ScanJsonPropertyKey_Lambda<u8>,
    __args_2: u8,
) -> bool {
    JsonParser_ScanJsonPropertyKey_Lambda::<u8>::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_b1320(
    __args: *mut JsonParser_ScanJsonPropertyKey_Lambda<u16>,
    __args_2: u16,
) -> bool {
    JsonParser_ScanJsonPropertyKey_Lambda::<u16>::call_u16(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_a59e(
    __args: *mut PushArgumentsForBuiltin_41fe_Lambda,
    __args_2: transform_view<CallWithSpread_args_no_spread_Lambda>,
) {
    PushArgumentsForBuiltin_41fe_Lambda::call_ec21(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_89d8(
    __args: *mut PushArgumentsForBuiltin_8678_Lambda,
    __args_2: transform_view<ConstructWithSpread_args_no_spread_Lambda>,
) {
    PushArgumentsForBuiltin_8678_Lambda::call_b67d(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_5383(
    __args: *mut PushArgumentsForBuiltin_Lambda<
        Construct_WithFeedbackDescriptor,
        ranges_transform_view_iota_view_i32_i32_Lambda_7d220,
    >,
    __args_2: ranges_transform_view_iota_view_i32_i32_Lambda_7d220,
) {
    PushArgumentsForBuiltin_Lambda::<
        Construct_WithFeedbackDescriptor,
        ranges_transform_view_iota_view_i32_i32_Lambda_7d220,
    >::call_9a46(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_i32_DeoptimizeReason_Lambda_ref_i32_ref_DeoptimizeReason_ref_88_4f389(
    __args: *mut HashNode_Lambda<CheckValueEqualsInt32>,
    __args_2: *mut i32,
    __args_3: *mut DeoptimizeReason,
) -> usize {
    HashNode_Lambda::<CheckValueEqualsInt32>::call_i32_DeoptimizeReason(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Float64_DeoptimizeReason_Lambda_ref_Float64_ref_DeoptimizeReason_ref_88_8b90b(
    __args: *mut HashNode_Lambda<CheckFloat64SameValue>,
    __args_2: *mut Float64,
    __args_3: *mut DeoptimizeReason,
) -> usize {
    HashNode_Lambda::<CheckFloat64SameValue>::call_Float64_DeoptimizeReason(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NameRef_Lambda_ref_NameRef_ref_88_a1e88(
    __args: *mut HashNode_Lambda<ThrowReferenceErrorIfTdzHole>,
    __args_2: *mut NameRef,
) -> usize {
    HashNode_Lambda::<ThrowReferenceErrorIfTdzHole>::call_NameRef(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_CheckType_ac9a(
    __args: *mut HashNode_Lambda<CheckInstanceType>,
    __args_2: *mut CheckType,
    __args_3: *mut InstanceType,
    __args_4: *mut InstanceType,
) -> usize {
    HashNode_Lambda::<CheckInstanceType>::call_CheckType_82d2(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_c07b4(
    __args: *mut MaglevGraphBuilder_VisitJumpLoop_Lambda,
) -> *mut BasicBlock {
    MaglevGraphBuilder_VisitJumpLoop_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_aa3c5(
    __args: *mut MaglevGraphBuilder_TryReduceArrayIteratingBuiltin_Lambda_call_Lambda_call_Lambda,
    __args_2: MapRef,
) -> bool {
    MaglevGraphBuilder_TryReduceArrayIteratingBuiltin_Lambda_call_Lambda_call_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_e4599(
    __args: *mut AllOfInstanceTypesUnsafe_Lambda,
    __args_2: MapRef,
) -> bool {
    AllOfInstanceTypesUnsafe_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_InstanceType_Lambda_ref_InstanceType_ref_88_f0c39(
    __args: *mut AllOfInstanceTypesAre_Lambda,
    __args_2: InstanceType,
) -> bool {
    AllOfInstanceTypesAre_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_0967(
    __args: *mut MaglevGraphBuilder_BuildCollectionIteratorStep_Lambda_call_Lambda,
    __args_2: pair<InstanceType, MapRef>,
) -> bool {
    MaglevGraphBuilder_BuildCollectionIteratorStep_Lambda_call_Lambda::call_pair_InstanceType_MapRef(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_078d9(
    __args: *mut MaglevGraphBuilder_TryReduceArrayPrototypeSort_Lambda_9693,
    __args_2: MapRef,
) -> bool {
    MaglevGraphBuilder_TryReduceArrayPrototypeSort_Lambda_9693::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_1e32e(
    __args: *mut maglev_MaglevGraphBuilder_TryReduceArrayPrototypeSort_Lambda_call_Lambda_9772_a28de,
    __args_2: MapRef,
) -> bool {
    maglev_MaglevGraphBuilder_TryReduceArrayPrototypeSort_Lambda_call_Lambda_9772_a28de::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_ca18(
    __args: *mut LoopEffects_WritesContextSlotOffset_Lambda,
    __args_2: *const tuple_ValueNode_ptr_i32,
) -> bool {
    LoopEffects_WritesContextSlotOffset_Lambda::call_tuple_ValueNode_ptr_i32(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_39963(
    __args: *mut CallBuiltin_stack_args_Lambda,
    __args_2: i32,
) -> Input {
    CallBuiltin_stack_args_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_452b2(
    __args: *mut CallWithSpread_args_no_spread_Lambda,
    __args_2: i32,
) -> Input {
    CallWithSpread_args_no_spread_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_6efcf(
    __args: *mut ConstructWithSpread_args_no_spread_Lambda,
    __args_2: i32,
) -> Input {
    ConstructWithSpread_args_no_spread_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_8d691(
    __args: *mut NodeBase_inputs_Lambda_2206,
    __args_2: i32,
) -> Input {
    NodeBase_inputs_Lambda_2206::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_d8625(
    __args: *mut NodeBase_inputs_Lambda_2212,
    __args_2: i32,
) -> ConstInput {
    NodeBase_inputs_Lambda_2212::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_463ac(
    __args: *mut KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_680,
    __args_2: MapRef,
) -> bool {
    KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_680::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_ExitEdge_ref(
    __args: *mut MaglevLoopPeeler_RewireLoopConnections_Lambda,
    __args_2: *const MaglevLoopPeeler_ExitEdge,
) -> i32 {
    MaglevLoopPeeler_RewireLoopConnections_Lambda::call_ExitEdge(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_1e95(
    __args: *mut MaglevLoopPeeler_ResolveLoopHeader_Lambda,
    __args_2: *mut MaglevLoopPeelInfo,
) -> bool {
    MaglevLoopPeeler_ResolveLoopHeader_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Operation_Lambda_ref_Operation_ref_88_3a521(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_BigIntCompare_Lambda,
    __args_2: *mut Operation,
) -> *mut BigIntCompare {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_BigIntCompare_Lambda::maglev_call_Operation_Operation_ref_const_587_5fae3(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Operation_Lambda_ref_Operation_ref_88_bf6b3(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Compare_Lambda,
    __args_2: *mut Operation,
) -> *mut Float64Compare {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Compare_Lambda::maglev_call_Operation_Operation_ref_const_587_3764e(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Operation_Lambda_ref_Operation_ref_88_45537(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Compare_Lambda,
    __args_2: *mut Operation,
) -> *mut Int32Compare {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Compare_Lambda::maglev_call_Operation_Operation_ref_const_587_09fd1(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Operation_Lambda_ref_Operation_ref_88_37f7f(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_BigIntBinaryOperation_Lambda,
    __args_2: *mut Operation,
) -> *mut BigIntBinaryOperation {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_BigIntBinaryOperation_Lambda::maglev_call_Operation_Operation_ref_const_587_4dbdd(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_bool_Lambda_ref_bool_ref_88_8a199(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ToBoolean_Lambda,
    __args_2: *mut bool,
) -> *mut Int32ToBoolean {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ToBoolean_Lambda::maglev_call_bool_bool_ref_const_587_f1cc0(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_bool_Lambda_ref_bool_ref_88_373a4(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_IntPtrToBoolean_Lambda,
    __args_2: *mut bool,
) -> *mut IntPtrToBoolean {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_IntPtrToBoolean_Lambda::maglev_call_bool_bool_ref_const_587_0b33b(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_bool_Lambda_ref_bool_ref_88_e4f2d(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToBoolean_Lambda,
    __args_2: *mut bool,
) -> *mut Float64ToBoolean {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToBoolean_Lambda::maglev_call_bool_bool_ref_const_587_84297(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_bool_Lambda_ref_bool_ref_88_df405(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_AssertPeeled_Lambda,
    __args_2: *mut bool,
) -> *mut AssertPeeled {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_AssertPeeled_Lambda::maglev_call_bool_bool_ref_const_587_dbc62(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_i32_DeoptimizeReason_Lambda_ref_i32_ref_DeoptimizeReason_ref_88_3677a(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckValueEqualsInt32_Lambda,
    __args_2: *mut i32,
    __args_3: *mut DeoptimizeReason,
) -> *mut CheckValueEqualsInt32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckValueEqualsInt32_Lambda::call_i32_DeoptimizeReason(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_DeoptimizeReason(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckDynamicValue_Lambda,
    __args_2: *mut DeoptimizeReason,
) -> *mut CheckDynamicValue {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckDynamicValue_Lambda::call_DeoptimizeReason(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_ExternalArrayType(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckJSDataViewBounds_Lambda,
    __args_2: *mut ExternalArrayType,
) -> *mut CheckJSDataViewBounds {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckJSDataViewBounds_Lambda::call_ExternalArrayType(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Float64_DeoptimizeReason_Lambda_ref_Float64_ref_DeoptimizeReason_ref_88_36971(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckFloat64SameValue_Lambda,
    __args_2: *mut Float64,
    __args_3: *mut DeoptimizeReason,
) -> *mut CheckFloat64SameValue {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckFloat64SameValue_Lambda::call_Float64_DeoptimizeReason(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_Conversion(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckNumber_Lambda,
    __args_2: *mut Object_Conversion,
) -> *mut CheckNumber {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckNumber_Lambda::call_Conversion(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_dc6e(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckValue_Lambda,
    __args_2: *mut HeapObjectRef,
    __args_3: *mut DeoptimizeReason,
) -> *mut CheckValue {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckValue_Lambda::call_HeapObjectRef_DeoptimizeReason(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_345c(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckValueEqualsString_Lambda,
    __args_2: *mut InternalizedStringRef,
    __args_3: *mut DeoptimizeReason,
) -> *mut CheckValueEqualsString {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckValueEqualsString_Lambda::call_e204(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NameRef_Lambda_ref_NameRef_ref_88_987d2(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_ThrowReferenceErrorIfTdzHole_Lambda,
    __args_2: *mut NameRef,
) -> *mut ThrowReferenceErrorIfTdzHole {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ThrowReferenceErrorIfTdzHole_Lambda::call_NameRef(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_LiteralFlag(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_TestTypeOf_Lambda,
    __args_2: *mut TestTypeOfFlags_LiteralFlag,
) -> *mut TestTypeOf {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_TestTypeOf_Lambda::call_LiteralFlag(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ae22(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_AssertInt32_Lambda,
    __args_2: *mut AssertCondition,
    __args_3: *mut AbortReason,
) -> *mut AssertInt32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_AssertInt32_Lambda::call_AssertCondition_AbortReason(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_d319(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckInt32Condition_Lambda,
    __args_2: *mut AssertCondition,
    __args_3: *mut DeoptimizeReason,
) -> *mut CheckInt32Condition {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckInt32Condition_Lambda::call_AssertCondition_DeoptimizeReason(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_CheckType_af3b(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckInstanceType_Lambda,
    __args_2: *mut CheckType,
    __args_3: *mut InstanceType,
    __args_4: *mut InstanceType,
) -> *mut CheckInstanceType {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckInstanceType_Lambda::call_CheckType_2fcc(
        __args, __args_2, __args_3, __args_4,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_333b4(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckStringOrOddball_Lambda,
    __args_2: *mut CheckType,
) -> *mut CheckStringOrOddball {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckStringOrOddball_Lambda::maglev_call_CheckType_CheckType_ref_const_587_489d6(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_4558f(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckDetectableCallable_Lambda,
    __args_2: *mut CheckType,
) -> *mut CheckDetectableCallable {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckDetectableCallable_Lambda::maglev_call_CheckType_CheckType_ref_const_587_561bb(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_51b6a(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckStringOrStringWrapper_Lambda,
    __args_2: *mut CheckType,
) -> *mut CheckStringOrStringWrapper {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckStringOrStringWrapper_Lambda::maglev_call_CheckType_CheckType_ref_const_587_2af06(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_51cfd(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_ToBooleanLogicalNot_Lambda,
    __args_2: *mut CheckType,
) -> *mut ToBooleanLogicalNot {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ToBooleanLogicalNot_Lambda::maglev_call_CheckType_CheckType_ref_const_587_d45f2(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_9a3fc(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckString_Lambda,
    __args_2: *mut CheckType,
) -> *mut CheckString {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckString_Lambda::maglev_call_CheckType_CheckType_ref_const_587_2afe8(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_37e33(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedObjectToIndex_Lambda,
    __args_2: *mut CheckType,
) -> *mut CheckedObjectToIndex {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedObjectToIndex_Lambda::maglev_call_CheckType_CheckType_ref_const_587_ca255(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_73ec7(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_TestUndetectable_Lambda,
    __args_2: *mut CheckType,
) -> *mut TestUndetectable {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_TestUndetectable_Lambda::maglev_call_CheckType_CheckType_ref_const_587_7fde0(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_3cead(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_ToBoolean_Lambda,
    __args_2: *mut CheckType,
) -> *mut ToBoolean {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ToBoolean_Lambda::maglev_call_CheckType_CheckType_ref_const_587_8b428(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_34612(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckSymbol_Lambda,
    __args_2: *mut CheckType,
) -> *mut CheckSymbol {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckSymbol_Lambda::maglev_call_CheckType_CheckType_ref_const_587_d0317(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_070f2(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedInternalizedString_Lambda,
    __args_2: *mut CheckType,
) -> *mut CheckedInternalizedString {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedInternalizedString_Lambda::maglev_call_CheckType_CheckType_ref_const_587_33367(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_d7554(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckJSReceiverOrNullOrUndefined_Lambda,
    __args_2: *mut CheckType,
) -> *mut CheckJSReceiverOrNullOrUndefined {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckJSReceiverOrNullOrUndefined_Lambda::maglev_call_CheckType_CheckType_ref_const_587_4f287(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Ieee754Function_Lambda_ref_Ieee754Function_ref_88_f5f01(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Ieee754Binary_Lambda,
    __args_2: *mut Float64Ieee754Binary_Ieee754Function,
) -> *mut Float64Ieee754Binary {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Ieee754Binary_Lambda::maglev_call_Ieee754Function_Ieee754Function_ref_const_587_94b84(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Ieee754Function_Lambda_ref_Ieee754Function_ref_88_0852b(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Ieee754Unary_Lambda,
    __args_2: *mut Float64Ieee754Unary_Ieee754Function,
) -> *mut Float64Ieee754Unary {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Ieee754Unary_Lambda::maglev_call_Ieee754Function_Ieee754Function_ref_const_587_c8c84(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_Kind(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Round_Lambda,
    __args_2: *mut Float64Round_Kind,
) -> *mut Float64Round {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Round_Lambda::call_Kind(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NodeType_Lambda_ref_NodeType_ref_88_df56c(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeNumberOrOddballToFloat64_Lambda,
    __args_2: *mut NodeType,
) -> *mut UnsafeNumberOrOddballToFloat64 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeNumberOrOddballToFloat64_Lambda::maglev_call_NodeType_NodeType_ref_const_587_7efa1(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NodeType_Lambda_ref_NodeType_ref_88_f9275(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_7d63_Lambda,
    __args_2: *mut NodeType,
) -> *mut TruncateCheckedNumberOrOddballToInt32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_7d63_Lambda::maglev_call_NodeType_NodeType_ref_const_587_9909e(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NodeType_Lambda_ref_NodeType_ref_88_7bbdc(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedNumberOrOddballToFloat64_Lambda,
    __args_2: *mut NodeType,
) -> *mut CheckedNumberOrOddballToFloat64 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedNumberOrOddballToFloat64_Lambda::maglev_call_NodeType_NodeType_ref_const_587_a7bed(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NodeType_Lambda_ref_NodeType_ref_88_06c87(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_e766_Lambda,
    __args_2: *mut NodeType,
) -> *mut UnsafeNumberOrOddballToHoleyFloat64 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_e766_Lambda::maglev_call_NodeType_NodeType_ref_const_587_22b22(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NodeType_Lambda_ref_NodeType_ref_88_b11c5(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_8785_Lambda,
    __args_2: *mut NodeType,
) -> *mut TruncateUnsafeNumberOrOddballToInt32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_8785_Lambda::maglev_call_NodeType_NodeType_ref_const_587_6c55d(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NodeType_Lambda_ref_NodeType_ref_88_5939e(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_67e9_Lambda,
    __args_2: *mut NodeType,
) -> *mut CheckedNumberOrOddballToHoleyFloat64 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_67e9_Lambda::maglev_call_NodeType_NodeType_ref_const_587_0aa93(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NumberConversionMode_Lambda_ref_NumberConversionMode_ref_88_2afab(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_HoleyFloat64ToTagged_Lambda,
    __args_2: *mut NumberConversionMode,
) -> *mut HoleyFloat64ToTagged {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_HoleyFloat64ToTagged_Lambda::maglev_call_NumberConversionMode_NumberConversionMode_ref_const_587_0acc5(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NumberConversionMode_Lambda_ref_NumberConversionMode_ref_88_3520a(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToTagged_Lambda,
    __args_2: *mut NumberConversionMode,
) -> *mut Float64ToTagged {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToTagged_Lambda::maglev_call_NumberConversionMode_NumberConversionMode_ref_const_587_10414(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NumberConversionMode_Lambda_ref_NumberConversionMode_ref_88_c4035(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ToNumber_Lambda,
    __args_2: *mut NumberConversionMode,
) -> *mut Int32ToNumber {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ToNumber_Lambda::maglev_call_NumberConversionMode_NumberConversionMode_ref_const_587_4d16f(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_StringEqualInputMode(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_StringEqual_Lambda,
    __args_2: *mut StringEqualInputMode,
) -> *mut StringEqual {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_StringEqual_Lambda::call_StringEqualInputMode(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_83f77(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_NewConsString_Lambda,
) -> *mut NewConsString {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_NewConsString_Lambda::maglev_call_const_587_496bb(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_41349(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToSilencedFloat64_Lambda,
) -> *mut Float64ToSilencedFloat64 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToSilencedFloat64_Lambda::maglev_call_const_587_a1466(
        __args,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_ValueNode_ptr_ref(
    __args: *mut IsSmallFunction_Lambda,
    __args_2: *mut ValueNode,
) -> bool {
    IsSmallFunction_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_4cdd(
    __args: *mut StraightForwardRegisterAllocator_AllocateSpillSlot_Lambda,
    __args_2: u32,
    __args_3: StraightForwardRegisterAllocator_SpillSlotInfo,
) -> bool {
    StraightForwardRegisterAllocator_AllocateSpillSlot_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_usize(__args: *mut BackingStore_Allocate_Lambda, __args_2: usize) -> *mut rt::c_void {
    BackingStore_Allocate_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_91b11(
    __args: *mut DeoptimizationLiteral_Read_Lambda_142,
    __args_2: i32,
) -> Tagged_Smi {
    DeoptimizationLiteral_Read_Lambda_142::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_88_9b1c6(
    ret: *mut string,
    __args: *mut AvailableCollations_Lambda,
    __args_2: *const i8,
) {
    AvailableCollations_Lambda::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_88_623b4(
    ret: *mut string,
    __args: *mut AvailableNumberingSystems_Lambda_2345,
    __args_2: *const i8,
) {
    AvailableNumberingSystems_Lambda_2345::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_88_e5c38(
    __args: *mut AvailableNumberingSystems_Lambda_2349,
    __args_2: *const i8,
) -> bool {
    AvailableNumberingSystems_Lambda_2349::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_i8_ptr_ref(
    __args: *mut ICU4CPluralRulesBackend_PopulateResolvedOptions_Lambda,
    __args_2: *const i8,
) {
    ICU4CPluralRulesBackend_PopulateResolvedOptions_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_08536(
    ret: *mut result_c981,
    __args: *mut ToTemporalDurationRust_Lambda_2305,
    __args_2: basic_string_view<i8, char_traits_i8>,
) {
    ToTemporalDurationRust_Lambda_2305::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_1cb50(
    ret: *mut result_c981,
    __args: *mut ToTemporalDurationRust_Lambda_2309,
    __args_2: basic_string_view<u16, char_traits_u16>,
) {
    ToTemporalDurationRust_Lambda_2309::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_a8293(
    ret: *mut result_unique_ptr_Instant_TemporalError,
    __args: *mut ToTemporalInstant_Lambda_2402,
    __args_2: basic_string_view<i8, char_traits_i8>,
) {
    ToTemporalInstant_Lambda_2402::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_644c9(
    ret: *mut result_unique_ptr_Instant_TemporalError,
    __args: *mut ToTemporalInstant_Lambda_2406,
    __args_2: basic_string_view<u16, char_traits_u16>,
) {
    ToTemporalInstant_Lambda_2406::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_a5803(
    ret: *mut result_a136,
    __args: *mut ToTemporalTime_Lambda_2508,
    __args_2: basic_string_view<i8, char_traits_i8>,
) {
    ToTemporalTime_Lambda_2508::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_7f9f5(
    ret: *mut result_a136,
    __args: *mut ToTemporalTime_Lambda_2512,
    __args_2: basic_string_view<u16, char_traits_u16>,
) {
    ToTemporalTime_Lambda_2512::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_fca50(
    ret: *mut result_d01c,
    __args: *mut ToTemporalDate_Lambda_2640,
    __args_2: basic_string_view<i8, char_traits_i8>,
) {
    ToTemporalDate_Lambda_2640::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_d934c(
    ret: *mut result_d01c,
    __args: *mut ToTemporalDate_Lambda_2644,
    __args_2: basic_string_view<u16, char_traits_u16>,
) {
    ToTemporalDate_Lambda_2644::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_2064f(
    ret: *mut result_a482,
    __args: *mut ToTemporalDateTime_Lambda_2760,
    __args_2: basic_string_view<i8, char_traits_i8>,
) {
    ToTemporalDateTime_Lambda_2760::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_e3f23(
    ret: *mut result_a482,
    __args: *mut ToTemporalDateTime_Lambda_2764,
    __args_2: basic_string_view<u16, char_traits_u16>,
) {
    ToTemporalDateTime_Lambda_2764::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_5a984(
    ret: *mut result_d01c,
    __args: *mut ToTemporalYearMonth_Lambda_2861,
    __args_2: basic_string_view<i8, char_traits_i8>,
) {
    ToTemporalYearMonth_Lambda_2861::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_e9c58(
    ret: *mut result_d01c,
    __args: *mut ToTemporalYearMonth_Lambda_2865,
    __args_2: basic_string_view<u16, char_traits_u16>,
) {
    ToTemporalYearMonth_Lambda_2865::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_47e64(
    ret: *mut result_03af,
    __args: *mut ToTemporalZonedDateTime_Lambda_3024,
    __args_2: basic_string_view<i8, char_traits_i8>,
) {
    ToTemporalZonedDateTime_Lambda_3024::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_bac2b(
    ret: *mut result_03af,
    __args: *mut ToTemporalZonedDateTime_Lambda_3029,
    __args_2: basic_string_view<u16, char_traits_u16>,
) {
    ToTemporalZonedDateTime_Lambda_3029::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_78f1f(
    ret: *mut result_d01c,
    __args: *mut ToTemporalMonthDay_Lambda_3138,
    __args_2: basic_string_view<i8, char_traits_i8>,
) {
    ToTemporalMonthDay_Lambda_3138::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_d6e45(
    ret: *mut result_d01c,
    __args: *mut ToTemporalMonthDay_Lambda_3142,
    __args_2: basic_string_view<u16, char_traits_u16>,
) {
    ToTemporalMonthDay_Lambda_3142::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_c0154(
    ret: *mut result_OwnedRelativeTo_TemporalError,
    __args: *mut GetTemporalRelativeToOptionHandleUndefined_Lambda_3399,
    __args_2: basic_string_view<i8, char_traits_i8>,
) {
    GetTemporalRelativeToOptionHandleUndefined_Lambda_3399::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_a85fc(
    ret: *mut result_OwnedRelativeTo_TemporalError,
    __args: *mut GetTemporalRelativeToOptionHandleUndefined_Lambda_3404,
    __args_2: basic_string_view<u16, char_traits_u16>,
) {
    GetTemporalRelativeToOptionHandleUndefined_Lambda_3404::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_88_0ce69(
    __args: *mut MapUpdater_CompleteInobjectSlackTracking_Lambda_475,
    __args_2: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
) {
    MapUpdater_CompleteInobjectSlackTracking_Lambda_475::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_88_6f78a(
    __args: *mut MapUpdater_CompleteInobjectSlackTracking_Lambda_493,
    __args_2: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
) {
    MapUpdater_CompleteInobjectSlackTracking_Lambda_493::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_88_8bfee(
    __args: *mut Map_ComputeMinObjectSlack_Lambda,
    __args_2: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
) {
    Map_ComputeMinObjectSlack_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_MaybeLocal_Value_ref(
    __args: *mut DictionaryTemplateInfo_NewInstance_Lambda,
    __args_2: MaybeLocal<Value>,
) -> bool {
    DictionaryTemplateInfo_NewInstance_Lambda::call_MaybeLocal_Value(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_a1d31(
    __args: *mut TransitionArray_BinarySearchName_Lambda,
    __args_2: i32,
) -> u32 {
    TransitionArray_BinarySearchName_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_1fc89(
    __args: *mut Utf16CharacterStream_AdvanceUntilRange_Lambda<
        Scanner_ScanIdentifierOrKeywordInner_Lambda_286,
        Scanner_ScanIdentifierOrKeywordInner_Lambda_300,
    >,
    __args_2: u16,
) -> bool {
    Utf16CharacterStream_AdvanceUntilRange_Lambda::<
        Scanner_ScanIdentifierOrKeywordInner_Lambda_286,
        Scanner_ScanIdentifierOrKeywordInner_Lambda_300,
    >::internal_call_u16_const_08489(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_a71a7(
    __args: *mut Utf16CharacterStream_AdvanceUntilRange_Lambda<
        Scanner_ScanString_Lambda_576,
        Scanner_ScanString_Lambda_580,
    >,
    __args_2: u16,
) -> bool {
    Utf16CharacterStream_AdvanceUntilRange_Lambda::<Scanner_ScanString_Lambda_576, Scanner_ScanString_Lambda_580>::internal_call_u16_const_2f183(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_6ca0d(
    __args: *mut Utf16CharacterStream_AdvanceUntil_Lambda<Scanner_SkipMultiLineComment_Lambda_392>,
    __args_2: u16,
) -> bool {
    Utf16CharacterStream_AdvanceUntil_Lambda::<Scanner_SkipMultiLineComment_Lambda_392>::internal_call_u16_const_ac112(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_ab839(
    __args: *mut Utf16CharacterStream_AdvanceUntil_Lambda<Scanner_SkipSingleLineComment_Lambda>,
    __args_2: u16,
) -> bool {
    Utf16CharacterStream_AdvanceUntil_Lambda::<Scanner_SkipSingleLineComment_Lambda>::internal_call_u16_const_41373(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_34aea(
    __args: *mut Utf16CharacterStream_AdvanceUntil_Lambda<Scanner_SkipWhiteSpace_Lambda>,
    __args_2: u16,
) -> bool {
    Utf16CharacterStream_AdvanceUntil_Lambda::<Scanner_SkipWhiteSpace_Lambda>::internal_call_u16_const_cfb48(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_66d04(
    __args: *mut Utf16CharacterStream_AdvanceUntil_Lambda<Scanner_SkipMultiLineComment_Lambda_417>,
    __args_2: u16,
) -> bool {
    Utf16CharacterStream_AdvanceUntil_Lambda::<Scanner_SkipMultiLineComment_Lambda_417>::internal_call_u16_const_46800(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_7b1b(
    __args: *mut HeapProfiler_RemoveSnapshot_Lambda,
    __args_2: unique_ptr_HeapSnapshot,
) -> bool {
    HeapProfiler_RemoveSnapshot_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_Handle_NativeContext(
    __args: *mut V8HeapExplorer_CollectTemporaryNativeContextTags_Lambda,
    __args_2: Handle<NativeContext>,
) {
    V8HeapExplorer_CollectTemporaryNativeContextTags_Lambda::call(
        __args,
        DirectHandle::<NativeContext>::internal_new_T_674_f08ef(__args_2),
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_b12e(
    __args: *mut CpuProfilesCollection_StopProfiling_Lambda,
    __args_2: unique_ptr_CpuProfile,
) -> bool {
    CpuProfilesCollection_StopProfiling_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_9be4(
    __args: *mut CpuProfilesCollection_Lookup_Lambda,
    __args_2: *mut unique_ptr_CpuProfile,
) -> bool {
    CpuProfilesCollection_Lookup_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_d9c3(
    __args: *mut CpuProfilesCollection_RemoveProfile_Lambda,
    __args_2: unique_ptr_CpuProfile,
) -> bool {
    CpuProfilesCollection_RemoveProfile_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_SampleInfo_ref(
    __args: *mut CpuProfile_StreamPendingTraceEvents_Lambda,
    __args_2: *mut CpuProfile_SampleInfo,
) -> bool {
    CpuProfile_StreamPendingTraceEvents_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_8513(
    __args: *mut detail_BytecodeOperandsBase_47_5_4_ForEachOperand_Lambda_Lambda_216_a0529,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_47_5_4_ForEachOperand_Lambda_Lambda_216_a0529::call_5684(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_be9e(
    __args: *mut BytecodeOperandsBase_15_5_ForEachOperand_Lambda_Lambda,
    __args_2: integral_constant<i32>,
) {
    BytecodeOperandsBase_15_5_ForEachOperand_Lambda_Lambda::detail_call_integral_constant_Operand_0_integral_constant_Operand_0_const_216_b2df2(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_0f7b(
    __args: *mut BytecodeOperandsBase_9_7_5_ForEachOperand_Lambda_Lambda,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) {
    BytecodeOperandsBase_9_7_5_ForEachOperand_Lambda_Lambda::call_e7d1(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_cf40(
    __args: *mut detail_BytecodeOperandsBase_45_2_2_4_ForEachOperand_Lambda_Lambda_216_7935a,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_45_2_2_4_ForEachOperand_Lambda_Lambda_216_7935a::call_47d4(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_7c17(
    __args: *mut detail_BytecodeOperandsBase_46_2_2_4_ForEachOperand_Lambda_Lambda_216_04163,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_46_2_2_4_ForEachOperand_Lambda_Lambda_216_04163::call_ca57(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_e01e(
    __args: *mut BytecodeOperandsBase_36_0_ForEachOperand_Lambda_Lambda,
    __args_2: integral_constant<i32>,
) {
    BytecodeOperandsBase_36_0_ForEachOperand_Lambda_Lambda::detail_call_integral_constant_Operand_0_integral_constant_Operand_0_const_216_da998(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_0540(
    __args: *mut detail_BytecodeOperandsBase_43_2_4_ForEachOperand_Lambda_Lambda_216_610a0,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_43_2_4_ForEachOperand_Lambda_Lambda_216_610a0::call_aa7b(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_70df(
    __args: *mut detail_BytecodeOperandsBase_32_5_4_ForEachOperand_Lambda_Lambda_216_06d27,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_32_5_4_ForEachOperand_Lambda_Lambda_216_06d27::call_887d(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_4aee(
    __args: *mut detail_BytecodeOperandsBase_38_4_10_ForEachOperand_Lambda_Lambda_216_45295,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_38_4_10_ForEachOperand_Lambda_Lambda_216_45295::call_9f1b(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_1a50(
    __args: *mut detail_BytecodeOperandsBase_20_3_4_ForEachOperand_Lambda_Lambda_216_cf77f,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_20_3_4_ForEachOperand_Lambda_Lambda_216_cf77f::call_df66(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_42b4(
    __args: *mut detail_BytecodeOperandsBase_22_3_2_4_ForEachOperand_Lambda_Lambda_216_20992,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_22_3_2_4_ForEachOperand_Lambda_Lambda_216_20992::call_0d72(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_2d24(
    __args: *mut detail_BytecodeOperandsBase_28_3_4_ForEachOperand_Lambda_Lambda_216_e4d96,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_28_3_4_ForEachOperand_Lambda_Lambda_216_e4d96::call_079c(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_1d06(
    __args: *mut detail_BytecodeOperandsBase_25_3_3_4_ForEachOperand_Lambda_Lambda_216_56914,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_25_3_3_4_ForEachOperand_Lambda_Lambda_216_56914::call_5492(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_19a1(
    __args: *mut detail_BytecodeOperandsBase_27_3_4_ForEachOperand_Lambda_Lambda_216_386c1,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_27_3_4_ForEachOperand_Lambda_Lambda_216_386c1::call_5da6(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_c0fd(
    __args: *mut detail_BytecodeOperandsBase_26_3_3_4_ForEachOperand_Lambda_Lambda_216_6b009,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_26_3_3_4_ForEachOperand_Lambda_Lambda_216_6b009::call_887d(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_0fd7(
    __args: *mut detail_BytecodeOperandsBase_34_4_ForEachOperand_Lambda_Lambda_216_cf0cb,
    __args_2: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_34_4_ForEachOperand_Lambda_Lambda_216_cf0cb::detail_call_integral_constant_Operand_0_integral_constant_Operand_0_const_216_fa034(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_9591(
    __args: *mut detail_BytecodeOperandsBase_44_2_4_ForEachOperand_Lambda_Lambda_216_633a0,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_44_2_4_ForEachOperand_Lambda_Lambda_216_633a0::call_b7d0(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_c7ad(
    __args: *mut detail_BytecodeOperandsBase_33_5_4_ForEachOperand_Lambda_Lambda_216_b982a,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_33_5_4_ForEachOperand_Lambda_Lambda_216_b982a::call_88cb(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_e637(
    __args: *mut detail_BytecodeOperandsBase_48_7_4_ForEachOperand_Lambda_Lambda_216_660d0,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_48_7_4_ForEachOperand_Lambda_Lambda_216_660d0::call_6a1d(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_3103(
    __args: *mut detail_BytecodeOperandsBase_51_7_4_ForEachOperand_Lambda_Lambda_216_069bb,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_51_7_4_ForEachOperand_Lambda_Lambda_216_069bb::call_b151(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_0cb2(
    __args: *mut detail_BytecodeOperandsBase_49_7_4_ForEachOperand_Lambda_Lambda_216_d2c4c,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_49_7_4_ForEachOperand_Lambda_Lambda_216_d2c4c::call_2c80(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_4e9f(
    __args: *mut detail_BytecodeOperandsBase_52_7_4_ForEachOperand_Lambda_Lambda_216_a7d04,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_52_7_4_ForEachOperand_Lambda_Lambda_216_a7d04::call_f699(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_877e(
    __args: *mut detail_BytecodeOperandsBase_50_7_4_ForEachOperand_Lambda_Lambda_216_e3eb6,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_50_7_4_ForEachOperand_Lambda_Lambda_216_e3eb6::call_8acb(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_027b(
    __args: *mut detail_BytecodeOperandsBase_53_7_4_ForEachOperand_Lambda_Lambda_216_053c2,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_53_7_4_ForEachOperand_Lambda_Lambda_216_053c2::call_5837(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_9332(
    __args: *mut detail_BytecodeOperandsBase_21_3_4_ForEachOperand_Lambda_Lambda_216_858d2,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_21_3_4_ForEachOperand_Lambda_Lambda_216_858d2::call_1d77(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_7acb(
    __args: *mut detail_BytecodeOperandsBase_23_3_2_4_ForEachOperand_Lambda_Lambda_216_f7692,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_23_3_2_4_ForEachOperand_Lambda_Lambda_216_f7692::call_275e(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_0389(
    __args: *mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_daf1f<
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<24>,
    >,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
    __args_5: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_daf1f::<RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<24>>::call_7069(__args, __args_2, __args_3, __args_4, __args_5);
}

#[inline]
pub unsafe fn __invoke_Lambda_50c9(
    __args: *mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_daf1f<
        BytecodeOperandsBase_24_3_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
    __args_5: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_daf1f::<
        BytecodeOperandsBase_24_3_3_3_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >::call_9d81(__args, __args_2, __args_3, __args_4, __args_5);
}

#[inline]
pub unsafe fn __invoke_Lambda_7103(
    __args: *mut detail_BytecodeOperandsBase_18_5_4_ForEachOperand_Lambda_Lambda_216_27a16,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_18_5_4_ForEachOperand_Lambda_Lambda_216_27a16::call_8291(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_3852(
    __args: *mut detail_BytecodeOperandsBase_19_9_4_ForEachOperand_Lambda_Lambda_216_16cb4,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_19_9_4_ForEachOperand_Lambda_Lambda_216_16cb4::call_e0a6(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_5648(
    __args: *mut BytecodeOperandsBase_8_7_7_ForEachOperand_Lambda_Lambda,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) {
    BytecodeOperandsBase_8_7_7_ForEachOperand_Lambda_Lambda::call_a265(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_0aa5(
    __args: *mut detail_BytecodeOperandsBase_16_4_ForEachOperand_Lambda_Lambda_216_75eb1,
    __args_2: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_16_4_ForEachOperand_Lambda_Lambda_216_75eb1::detail_call_integral_constant_Operand_0_integral_constant_Operand_0_const_216_d453c(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_4e73(
    __args: *mut detail_BytecodeOperandsBase_31_7_4_ForEachOperand_Lambda_Lambda_216_7ccca,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_31_7_4_ForEachOperand_Lambda_Lambda_216_7ccca::call_3256(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_95cf(
    __args: *mut detail_BytecodeOperandsBase_30_7_1_4_ForEachOperand_Lambda_Lambda_216_c6a24,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_30_7_1_4_ForEachOperand_Lambda_Lambda_216_c6a24::call_2dfc(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_b14d(
    __args: *mut detail_BytecodeOperandsBase_29_7_1_4_ForEachOperand_Lambda_Lambda_216_8cb99,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_29_7_1_4_ForEachOperand_Lambda_Lambda_216_8cb99::call_cd7f(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_2e38(
    __args: *mut detail_BytecodeOperandsBase_39_5_6_4_ForEachOperand_Lambda_Lambda_216_fb118,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_39_5_6_4_ForEachOperand_Lambda_Lambda_216_fb118::call_1dff(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_9d7b(
    __args: *mut BytecodeOperandsBase_40_5_ForEachOperand_Lambda_Lambda,
    __args_2: integral_constant<i32>,
) {
    BytecodeOperandsBase_40_5_ForEachOperand_Lambda_Lambda::detail_call_integral_constant_Operand_0_integral_constant_Operand_0_const_216_b2a5b(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_bc95(
    __args: *mut detail_BytecodeOperandsBase_41_5_6_4_ForEachOperand_Lambda_Lambda_216_6fcdf,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_41_5_6_4_ForEachOperand_Lambda_Lambda_216_6fcdf::call_a738(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_1ccb(
    __args: *mut BytecodeOperandsBase_42_5_ForEachOperand_Lambda_Lambda,
    __args_2: integral_constant<i32>,
) {
    BytecodeOperandsBase_42_5_ForEachOperand_Lambda_Lambda::detail_call_integral_constant_Operand_0_integral_constant_Operand_0_const_216_3fb9f(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_5fa4(
    __args: *mut detail_BytecodeOperandsBase_17_5_6_4_ForEachOperand_Lambda_Lambda_216_6d504,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_17_5_6_4_ForEachOperand_Lambda_Lambda_216_6d504::call_db79(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_a24b(
    __args: *mut BytecodeOperandsBase_37_5_ForEachOperand_Lambda_Lambda,
    __args_2: integral_constant<i32>,
) {
    BytecodeOperandsBase_37_5_ForEachOperand_Lambda_Lambda::detail_call_integral_constant_Operand_0_integral_constant_Operand_0_const_216_d2f76(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_b60f(
    __args: *mut BytecodeOperandsBase_12_7_ForEachOperand_Lambda_Lambda,
    __args_2: integral_constant<i32>,
) {
    BytecodeOperandsBase_12_7_ForEachOperand_Lambda_Lambda::detail_call_integral_constant_Operand_0_integral_constant_Operand_0_const_216_30343(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_4ccf(
    __args: *mut detail_BytecodeOperandsBase_2_4_ForEachOperand_Lambda_Lambda_216_e6a9e,
    __args_2: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_2_4_ForEachOperand_Lambda_Lambda_216_e6a9e::detail_call_integral_constant_Operand_0_integral_constant_Operand_0_const_216_4cdaf(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_bcfd(
    __args: *mut detail_BytecodeOperandsBase_2_4_ForEachOperand_Lambda_Lambda_216_5e204,
    __args_2: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_2_4_ForEachOperand_Lambda_Lambda_216_5e204::detail_call_integral_constant_Operand_0_integral_constant_Operand_0_const_216_ff639(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_6245(
    __args: *mut BytecodeOperandsBase_11_7_8_ForEachOperand_Lambda_Lambda,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) {
    BytecodeOperandsBase_11_7_8_ForEachOperand_Lambda_Lambda::call_0ea8(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_bd47(
    __args: *mut BytecodeOperandsBase_4_7_ForEachOperand_Lambda_Lambda,
    __args_2: integral_constant<i32>,
) {
    BytecodeOperandsBase_4_7_ForEachOperand_Lambda_Lambda::detail_call_integral_constant_Operand_0_integral_constant_Operand_0_const_216_6ffe6(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_7d8a(
    __args: *mut BytecodeOperandsBase_6_7_ForEachOperand_Lambda_Lambda,
    __args_2: integral_constant<i32>,
) {
    BytecodeOperandsBase_6_7_ForEachOperand_Lambda_Lambda::detail_call_integral_constant_Operand_0_integral_constant_Operand_0_const_216_fcf4c(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ff3e(
    __args: *mut BytecodeOperandsBase_35_5_ForEachOperand_Lambda_Lambda,
    __args_2: integral_constant<i32>,
) {
    BytecodeOperandsBase_35_5_ForEachOperand_Lambda_Lambda::detail_call_integral_constant_Operand_0_integral_constant_Operand_0_const_216_fed43(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_fae8(
    __args: *mut BytecodeOperandsBase_7_7_1_ForEachOperand_Lambda_Lambda,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) {
    BytecodeOperandsBase_7_7_1_ForEachOperand_Lambda_Lambda::call_3466(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_081a(
    __args: *mut detail_BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperand_Lambda_Lambda_216_e15f2,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
    __args_5: integral_constant<i32>,
    __args_6: integral_constant<i32>,
    __args_7: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperand_Lambda_Lambda_216_e15f2::call_2440(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_3c97(
    __args: *mut detail_BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperand_Lambda_Lambda_216_5c59f,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
    __args_5: integral_constant<i32>,
    __args_6: integral_constant<i32>,
    __args_7: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperand_Lambda_Lambda_216_5c59f::call_cb5d(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_88de(
    __args: *mut detail_BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperand_Lambda_Lambda_216_89bad,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
    __args_5: integral_constant<i32>,
    __args_6: integral_constant<i32>,
    __args_7: integral_constant<i32>,
    __args_8: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperand_Lambda_Lambda_216_89bad::call_c746(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_a386(
    __args: *mut detail_BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperand_Lambda_Lambda_216_5df26,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
    __args_5: integral_constant<i32>,
    __args_6: integral_constant<i32>,
    __args_7: integral_constant<i32>,
    __args_8: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperand_Lambda_Lambda_216_5df26::call_e268(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_80df(
    __args: *mut detail_BytecodeOperandsBase_58_5_5_3_10_6_4_4_ForEachOperand_Lambda_Lambda_216_6b79e,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
    __args_5: integral_constant<i32>,
    __args_6: integral_constant<i32>,
    __args_7: integral_constant<i32>,
    __args_8: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_58_5_5_3_10_6_4_4_ForEachOperand_Lambda_Lambda_216_6b79e::call_35ab(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_dd59(
    __args: *mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_826d1<
        BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
    __args_5: integral_constant<i32>,
    __args_6: integral_constant<i32>,
    __args_7: integral_constant<i32>,
    __args_8: integral_constant<i32>,
    __args_9: integral_constant<i32>,
    __args_10: integral_constant<i32>,
    __args_11: integral_constant<i32>,
    __args_12: integral_constant<i32>,
    __args_13: integral_constant<i32>,
    __args_14: integral_constant<i32>,
    __args_15: integral_constant<i32>,
    __args_16: integral_constant<i32>,
    __args_17: integral_constant<i32>,
    __args_18: integral_constant<i32>,
    __args_19: integral_constant<i32>,
    __args_20: integral_constant<i32>,
    __args_21: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_826d1::<
        BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >::call_a6df(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13, __args_14, __args_15, __args_16, __args_17, __args_18, __args_19, __args_20, __args_21,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_6850(
    __args: *mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_826d1<
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<60>,
    >,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
    __args_5: integral_constant<i32>,
    __args_6: integral_constant<i32>,
    __args_7: integral_constant<i32>,
    __args_8: integral_constant<i32>,
    __args_9: integral_constant<i32>,
    __args_10: integral_constant<i32>,
    __args_11: integral_constant<i32>,
    __args_12: integral_constant<i32>,
    __args_13: integral_constant<i32>,
    __args_14: integral_constant<i32>,
    __args_15: integral_constant<i32>,
    __args_16: integral_constant<i32>,
    __args_17: integral_constant<i32>,
    __args_18: integral_constant<i32>,
    __args_19: integral_constant<i32>,
    __args_20: integral_constant<i32>,
    __args_21: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_826d1::<RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<60>>::call_a4a6(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11, __args_12, __args_13, __args_14, __args_15, __args_16, __args_17, __args_18, __args_19, __args_20, __args_21);
}

#[inline]
pub unsafe fn __invoke_Lambda_4bd7(
    __args: *mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_e3981<
        RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<59>,
    >,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
    __args_5: integral_constant<i32>,
    __args_6: integral_constant<i32>,
    __args_7: integral_constant<i32>,
    __args_8: integral_constant<i32>,
    __args_9: integral_constant<i32>,
    __args_10: integral_constant<i32>,
    __args_11: integral_constant<i32>,
    __args_12: integral_constant<i32>,
    __args_13: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_e3981::<RegExpBytecodeDisassembleSingle_Lambda_call_Lambda<59>>::call_2e6b(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11, __args_12, __args_13);
}

#[inline]
pub unsafe fn __invoke_Lambda_24d0(
    __args: *mut detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_e3981<
        BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
    __args_5: integral_constant<i32>,
    __args_6: integral_constant<i32>,
    __args_7: integral_constant<i32>,
    __args_8: integral_constant<i32>,
    __args_9: integral_constant<i32>,
    __args_10: integral_constant<i32>,
    __args_11: integral_constant<i32>,
    __args_12: integral_constant<i32>,
    __args_13: integral_constant<i32>,
) {
    detail_BytecodeOperandsBase_ForEachOperand_Lambda_216_e3981::<
        BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperandOfType_4_Lambda_ref_Lambda,
    >::call_9cd9(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_a609(
    __args: *mut BytecodeOperandsBase_3_7_5_ForEachOperand_Lambda_Lambda,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) {
    BytecodeOperandsBase_3_7_5_ForEachOperand_Lambda_Lambda::call_36c4(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_4ce5(
    __args: *mut BytecodeOperandsBase_5_7_ForEachOperand_Lambda_Lambda,
    __args_2: integral_constant<i32>,
) {
    BytecodeOperandsBase_5_7_ForEachOperand_Lambda_Lambda::detail_call_integral_constant_Operand_0_integral_constant_Operand_0_const_216_c298b(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_16a1(
    ret: *mut tuple_Label_ptr_ZoneVector_u8,
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<BytecodeOperands_38>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) {
    CodeGenerator_GetArgumentValuesAsTuple_Lambda::<BytecodeOperands_38>::call_e84b(ret, __args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_1c65(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<BytecodeOperands_24>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
    __args_5: integral_constant<i32>,
) -> tuple_u16_u16_u16_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_Lambda::<BytecodeOperands_24>::call_cf3c(
        __args, __args_2, __args_3, __args_4, __args_5,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_27ad(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<BytecodeOperands_19>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_StandardCharacterSet_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_Lambda::<BytecodeOperands_19>::call_b8cc(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_a805(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<BytecodeOperands_8>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_u16_u16 {
    CodeGenerator_GetArgumentValuesAsTuple_Lambda::<BytecodeOperands_8>::call_d551(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_aa15(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<BytecodeOperands_11>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_u16_StackCheckFlag {
    CodeGenerator_GetArgumentValuesAsTuple_Lambda::<BytecodeOperands_11>::call_a490(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_c999(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<BytecodeOperands_7>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
) -> tuple_u16_i32 {
    CodeGenerator_GetArgumentValuesAsTuple_Lambda::<BytecodeOperands_7>::call_a4c4(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_b83b(
    ret: *mut tuple_i16_i16_586d,
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<BytecodeOperands_54>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
    __args_5: integral_constant<i32>,
    __args_6: integral_constant<i32>,
    __args_7: integral_constant<i32>,
) {
    CodeGenerator_GetArgumentValuesAsTuple_Lambda::<BytecodeOperands_54>::call_cb6d(
        ret, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_6f7c(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<BytecodeOperands_56>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
    __args_5: integral_constant<i32>,
    __args_6: integral_constant<i32>,
    __args_7: integral_constant<i32>,
) -> tuple_i16_i16_u16_i32_318b {
    CodeGenerator_GetArgumentValuesAsTuple_Lambda::<BytecodeOperands_56>::call_108b(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_388d(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<BytecodeOperands_55>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
    __args_5: integral_constant<i32>,
    __args_6: integral_constant<i32>,
    __args_7: integral_constant<i32>,
    __args_8: integral_constant<i32>,
) -> tuple_i16_i16_u16_u32_186c {
    CodeGenerator_GetArgumentValuesAsTuple_Lambda::<BytecodeOperands_55>::call_2772(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_d527(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<BytecodeOperands_57>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
    __args_5: integral_constant<i32>,
    __args_6: integral_constant<i32>,
    __args_7: integral_constant<i32>,
    __args_8: integral_constant<i32>,
) -> tuple_i16_i16_u16_u16_381b {
    CodeGenerator_GetArgumentValuesAsTuple_Lambda::<BytecodeOperands_57>::call_43fd(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_dfd5(
    ret: *mut tuple_i16_i16_u16_50c0,
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<BytecodeOperands_58>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
    __args_5: integral_constant<i32>,
    __args_6: integral_constant<i32>,
    __args_7: integral_constant<i32>,
    __args_8: integral_constant<i32>,
) {
    CodeGenerator_GetArgumentValuesAsTuple_Lambda::<BytecodeOperands_58>::call_f830(
        ret, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_e5da(
    ret: *mut tuple_i16_i16_8909,
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<BytecodeOperands_60>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
    __args_5: integral_constant<i32>,
    __args_6: integral_constant<i32>,
    __args_7: integral_constant<i32>,
    __args_8: integral_constant<i32>,
    __args_9: integral_constant<i32>,
    __args_10: integral_constant<i32>,
    __args_11: integral_constant<i32>,
    __args_12: integral_constant<i32>,
    __args_13: integral_constant<i32>,
    __args_14: integral_constant<i32>,
    __args_15: integral_constant<i32>,
    __args_16: integral_constant<i32>,
    __args_17: integral_constant<i32>,
    __args_18: integral_constant<i32>,
    __args_19: integral_constant<i32>,
    __args_20: integral_constant<i32>,
    __args_21: integral_constant<i32>,
) {
    CodeGenerator_GetArgumentValuesAsTuple_Lambda::<BytecodeOperands_60>::call_311d(
        ret, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10,
        __args_11, __args_12, __args_13, __args_14, __args_15, __args_16, __args_17, __args_18, __args_19, __args_20,
        __args_21,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_5acc(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_Lambda<BytecodeOperands_59>,
    __args_2: integral_constant<i32>,
    __args_3: integral_constant<i32>,
    __args_4: integral_constant<i32>,
    __args_5: integral_constant<i32>,
    __args_6: integral_constant<i32>,
    __args_7: integral_constant<i32>,
    __args_8: integral_constant<i32>,
    __args_9: integral_constant<i32>,
    __args_10: integral_constant<i32>,
    __args_11: integral_constant<i32>,
    __args_12: integral_constant<i32>,
    __args_13: integral_constant<i32>,
) -> tuple_i16_i16_u32_u32_35e8 {
    CodeGenerator_GetArgumentValuesAsTuple_Lambda::<BytecodeOperands_59>::call_1721(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_517a(
    __args: *mut EmbeddedData_TryLookupCode_Lambda,
    __args_2: u32,
    __args_3: EmbeddedData_BuiltinLookupEntry,
) -> bool {
    EmbeddedData_TryLookupCode_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_Cluster_ptr_ref(
    __args: *mut BuiltinsSorter_SortClusters_Lambda_150,
    __args_2: *mut Cluster,
) -> bool {
    BuiltinsSorter_SortClusters_Lambda_150::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_usize_ref_Lambda_ref_usize_ref_88_9d11f(
    __args: *mut SparseBitVector_Segment_empty_Lambda,
    __args_2: usize,
) -> bool {
    SparseBitVector_Segment_empty_Lambda::call_usize(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_c7016(
    __args: *mut LiftoffCompiler_ReturnImpl_Lambda,
    __args_2: ValueType,
) -> bool {
    LiftoffCompiler_ReturnImpl_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_57d11(
    __args: *mut LiftoffCompiler_S128Const_Lambda_6114,
    __args_2: u8,
) -> bool {
    LiftoffCompiler_S128Const_Lambda_6114::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_9bdf1(
    __args: *mut LiftoffCompiler_S128Const_Lambda_6116,
    __args_2: u8,
) -> bool {
    LiftoffCompiler_S128Const_Lambda_6116::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_9b78a(
    __args: *mut BodyGen_new_object_Lambda,
    __args_2: ValueType,
) -> bool {
    BodyGen_new_object_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_1e39c(
    __args: *mut BodyGen_GenerateRef_Lambda,
    __args_2: ValueType,
) -> bool {
    BodyGen_GenerateRef_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_ee313(
    __args: *mut GenerateStructNewInitExpr_Lambda,
    __args_2: ValueType,
) -> bool {
    GenerateStructNewInitExpr_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_28ec(
    __args: *mut CompilationStateImpl_TriggerCallbacks_Lambda,
    __args_2: unique_ptr_CompilationEventCallback,
) -> CompilationEventCallback_ReleaseAfterFinalEvent {
    CompilationStateImpl_TriggerCallbacks_Lambda::call_b590(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_174d5(
    __args: *mut TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5818,
) -> V<WordWithBits<32>> {
    TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5818::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_683f7(
    __args: *mut TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5837,
) -> V<WordWithBits<32>> {
    TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5837::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_f0a7f(
    __args: *mut TurboshaftGraphBuildingInterface_ArrayFillImpl_Lambda,
) -> V<WordWithBits<32>> {
    TurboshaftGraphBuildingInterface_ArrayFillImpl_Lambda::call(__args)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_Value_ref_i32_ref(
    __args: *mut DebugSideTable_Entry_FindChangedValue_Lambda,
    __args_2: *const DebugSideTable_Entry_Value,
    __args_3: i32,
) -> bool {
    DebugSideTable_Entry_FindChangedValue_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_Isolate_ptr_ref(
    __args: *mut WasmEngine_RemoveIsolate_Lambda_call_Lambda,
    __args_2: *mut Isolate,
) -> bool {
    WasmEngine_RemoveIsolate_Lambda_call_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_WeakScriptHandle_ref(
    __args: *mut WasmEngine_GetOrCreateScript_Lambda,
    __args_2: *mut WeakScriptHandle,
) -> bool {
    WasmEngine_GetOrCreateScript_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_8bfa(
    __args: *mut WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda,
    __args_2: shared_ptr<NativeModule, *mut NativeModule>,
) {
    WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_4c16(
    __args: *mut WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda,
    __args_2: shared_ptr<NativeModule, *mut NativeModule>,
) {
    WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_WasmDataSegment_ref(
    __args: *mut WasmModuleBuilder_WriteTo_Lambda_989,
    __args_2: *const WasmModuleBuilder_WasmDataSegment,
) -> bool {
    WasmModuleBuilder_WriteTo_Lambda_989::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_WasmMemory_ref(
    __args: *mut WasmTrustedInstanceData_New_Lambda,
    __args_2: *const WasmMemory,
) -> bool {
    WasmTrustedInstanceData_New_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_u32_ref_usize_ref(
    __args: *mut ExternalReferenceList_tag_from_address_Lambda,
    __args_2: u32,
    __args_3: usize,
) -> bool {
    ExternalReferenceList_tag_from_address_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_6b02(
    __args: *mut ZoneList_Tree_ptr_StableSort_fn_Lambda,
    __args_2: *mut *mut Tree,
    __args_3: *const *mut Tree,
) -> bool {
    ZoneList_Tree_ptr_StableSort_fn_Lambda::internal_call_Tree_ptr_ref_Tree_ptr_ref_const_e9733(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_e93e(
    __args: *mut ZoneList_StableSort_Lambda<Disjunction_SortConsecutiveAtoms_Lambda>,
    __args_2: *mut *mut Tree,
    __args_3: *const *mut Tree,
) -> bool {
    ZoneList_StableSort_Lambda::<Disjunction_SortConsecutiveAtoms_Lambda>::internal_call_Tree_ptr_ref_Tree_ptr_ref_const_fe2c5(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_29b3(
    __args: *mut ZoneList_Tree_ptr_StableSort_fn_Lambda,
    __args_2: *const *mut Tree,
    __args_3: *mut *mut Tree,
) -> bool {
    ZoneList_Tree_ptr_StableSort_fn_Lambda::internal_call_Tree_ptr_ref_Tree_ptr_ref_const_e9733(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_59be(
    __args: *mut ZoneList_StableSort_Lambda<Disjunction_SortConsecutiveAtoms_Lambda>,
    __args_2: *const *mut Tree,
    __args_3: *mut *mut Tree,
) -> bool {
    ZoneList_StableSort_Lambda::<Disjunction_SortConsecutiveAtoms_Lambda>::internal_call_Tree_ptr_ref_Tree_ptr_ref_const_fe2c5(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_f496(
    __args: *mut HashtableFreeFunctionsAccess_EraseIf_Lambda_5511_Lambda,
    __args_2: *const ctrl_t,
    __args_3: *mut rt::c_void,
) {
    HashtableFreeFunctionsAccess_EraseIf_Lambda_5511_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_8d13(
    __args: *mut DeserializerDescriptor_DeserializeField_Lambda,
    __args_2: *const DeserializerDescriptor_Field,
    __args_3: __Cr_span_af3c9<i8, *const i8>,
) -> bool {
    DeserializerDescriptor_DeserializeField_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_bool_ref_Lambda_ref_bool_ref_88_2a292(
    __args: *mut __all_of_Lambda<*const bool, all_of_Vector_const_bool_Lambda>,
    __args_2: bool,
) -> bool {
    __all_of_Lambda::<*const bool, all_of_Vector_const_bool_Lambda>::call_bool_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_39f37(
    __args: *mut __all_of_7852_Lambda,
    __args_2: u8,
) -> bool {
    __all_of_7852_Lambda::__Cr_call_u8_ref_const_83854(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_8122a(
    __args: *mut __all_of_Lambda<*const u8, LiftoffCompiler_S128Const_Lambda_6114>,
    __args_2: u8,
) -> bool {
    __all_of_Lambda::<*const u8, LiftoffCompiler_S128Const_Lambda_6114>::__Cr_call_u8_ref_const_d16dd(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_5f606(
    __args: *mut __all_of_Lambda<*const u8, LiftoffCompiler_S128Const_Lambda_6116>,
    __args_2: u8,
) -> bool {
    __all_of_Lambda::<*const u8, LiftoffCompiler_S128Const_Lambda_6116>::__Cr_call_u8_ref_const_95c75(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_e7abe(
    __args: *mut __all_of_6fb8_Lambda,
    __args_2: u32,
) -> bool {
    __all_of_6fb8_Lambda::__Cr_call_u32_ref_const_f2561(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_usize_ref_Lambda_ref_usize_ref_88_899cb(
    __args: *mut __all_of_Lambda<*const usize, SparseBitVector_Segment_empty_Lambda>,
    __args_2: usize,
) -> bool {
    __all_of_Lambda::<*const usize, SparseBitVector_Segment_empty_Lambda>::__Cr_call_usize_ref_const_1dd19(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_a593(__args: *mut __all_of_3e0a_Lambda, __args_2: ContextWorklistPair) -> bool {
    __all_of_3e0a_Lambda::call_ContextWorklistPair_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_eb299(
    __args: *mut __all_of_Lambda<
        __tree_const_iterator_u8_7503,
        ArrayBufferViewAccessBuilder_TryComputeStaticElementShift_Lambda,
    >,
    __args_2: ElementsKind,
) -> bool {
    __all_of_Lambda::<__tree_const_iterator_u8_7503, ArrayBufferViewAccessBuilder_TryComputeStaticElementShift_Lambda>::__Cr_call_ElementsKind_ref_const_81c3b(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_cec28(
    __args: *mut __all_of_Lambda<__tree_const_iterator_u8_7503, ArrayBufferViewAccessBuilder_maybe_rab_gsab_Lambda>,
    __args_2: ElementsKind,
) -> bool {
    __all_of_Lambda::<__tree_const_iterator_u8_7503, ArrayBufferViewAccessBuilder_maybe_rab_gsab_Lambda>::__Cr_call_ElementsKind_ref_const_eddd7(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_46e71(
    __args: *mut __all_of_Lambda<
        __tree_const_iterator_u8_7503,
        ArrayBufferViewAccessBuilder_TryComputeStaticElementSize_Lambda,
    >,
    __args_2: ElementsKind,
) -> bool {
    __all_of_Lambda::<__tree_const_iterator_u8_7503, ArrayBufferViewAccessBuilder_TryComputeStaticElementSize_Lambda>::__Cr_call_ElementsKind_ref_const_e3509(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_54016(
    __args: *mut __all_of_Lambda<*const OpIndex, all_equal_Vector_const_OpIndex_Lambda>,
    __args_2: OpIndex,
) -> bool {
    __all_of_Lambda::<*const OpIndex, all_equal_Vector_const_OpIndex_Lambda>::__Cr_call_OpIndex_ref_const_a2ed3(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_b1334(
    __args: *mut __all_of_Lambda<*const ValueType, GenerateStructNewInitExpr_Lambda>,
    __args_2: ValueType,
) -> bool {
    __all_of_Lambda::<*const ValueType, GenerateStructNewInitExpr_Lambda>::__Cr_call_ValueType_ref_const_9a47e(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_33cd5(
    __args: *mut __all_of_Lambda<*const ValueType, BodyGen_new_object_Lambda>,
    __args_2: ValueType,
) -> bool {
    __all_of_Lambda::<*const ValueType, BodyGen_new_object_Lambda>::__Cr_call_ValueType_ref_const_37d69(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_0d37a(
    __args: *mut __all_of_Lambda<*const ValueType, BodyGen_GenerateRef_Lambda>,
    __args_2: ValueType,
) -> bool {
    __all_of_Lambda::<*const ValueType, BodyGen_GenerateRef_Lambda>::__Cr_call_ValueType_ref_const_11949(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Entry_ptr_ref_Lambda_ref_Entry_ptr_ref_88_f61b3(
    __args: *mut __all_of_e494_Lambda,
    __args_2: *mut FreeList_Entry,
) -> bool {
    __all_of_e494_Lambda::call_Entry_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_a49aa(
    __args: *mut __all_of_7e2e_Lambda,
    __args_2: u8,
) -> bool {
    __all_of_7e2e_Lambda::__Cr_call_u8_ref_const_e408f(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_3c6e4(
    __args: *mut __all_of_Lambda<*mut u32, SetupSimd256ImmediateInRegister_Lambda>,
    __args_2: u32,
) -> bool {
    __all_of_Lambda::<*mut u32, SetupSimd256ImmediateInRegister_Lambda>::__Cr_call_u32_ref_const_95449(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_aa11c(
    __args: *mut __all_of_Lambda<*mut u32, InstructionSelector_VisitS256Const_Lambda_1226>,
    __args_2: u32,
) -> bool {
    __all_of_Lambda::<*mut u32, InstructionSelector_VisitS256Const_Lambda_1226>::__Cr_call_u32_ref_const_96273(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_9cd50(
    __args: *mut __all_of_Lambda<*mut u32, InstructionSelector_VisitS256Const_Lambda_1231>,
    __args_2: u32,
) -> bool {
    __all_of_Lambda::<*mut u32, InstructionSelector_VisitS256Const_Lambda_1231>::__Cr_call_u32_ref_const_b3bbd(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_usize_ref_Lambda_ref_usize_ref_88_2a0e0(
    __args: *mut __all_of_Lambda<*mut usize, logical_not_usize>,
    __args_2: usize,
) -> bool {
    __all_of_Lambda::<*mut usize, logical_not_usize>::__Cr_call_usize_ref_const_f8358(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_5e03e(
    __args: *mut __all_of_Lambda<ZoneCompactSet_MapRef_const_iterator, IteratingArrayBuiltinHelper_ctor_Lambda>,
    __args_2: MapRef,
) -> bool {
    __all_of_Lambda::<ZoneCompactSet_MapRef_const_iterator, IteratingArrayBuiltinHelper_ctor_Lambda>::__Cr_call_MapRef_ref_const_b6032(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_5bbf3(
    __args: *mut __all_of_Lambda<ZoneCompactSet_MapRef_const_iterator, AllOfInstanceTypesUnsafe_Lambda>,
    __args_2: MapRef,
) -> bool {
    __all_of_Lambda::<ZoneCompactSet_MapRef_const_iterator, AllOfInstanceTypesUnsafe_Lambda>::__Cr_call_MapRef_ref_const_ab7ec(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_b77ce(
    __args: *mut __all_of_Lambda<ZoneCompactSet_MapRef_const_iterator, MapInference_RelyOnMapsHelper_Lambda>,
    __args_2: MapRef,
) -> bool {
    __all_of_Lambda::<ZoneCompactSet_MapRef_const_iterator, MapInference_RelyOnMapsHelper_Lambda>::__Cr_call_MapRef_ref_const_b6286(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_d55ac(
    __args: *mut __all_of_Lambda<ZoneCompactSet_MapRef_const_iterator, MapInference_AllOfInstanceTypesUnsafe_Lambda>,
    __args_2: MapRef,
) -> bool {
    __all_of_Lambda::<ZoneCompactSet_MapRef_const_iterator, MapInference_AllOfInstanceTypesUnsafe_Lambda>::__Cr_call_MapRef_ref_const_2306d(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_dae6f(
    __args: *mut __all_of_Lambda<Node_Uses_const_iterator, all_equal_Uses_Node_ptr_Lambda>,
    __args_2: *mut Node,
) -> bool {
    __all_of_Lambda::<Node_Uses_const_iterator, all_equal_Uses_Node_ptr_Lambda>::call_Node_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_8bbb5(
    __args: *mut __find_generic_Lambda<*const u8, i8>,
    __args_2: u8,
) -> bool {
    __find_generic_Lambda::<*const u8, i8>::call_u8_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_c3f85(
    __args: *mut __find_generic_Lambda<*const u16, i8>,
    __args_2: u16,
) -> bool {
    __find_generic_Lambda::<*const u16, i8>::call_u16_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_9ff7b(
    __args: *mut __find_generic_Lambda<*const OpIndex, OpIndex>,
    __args_2: OpIndex,
) -> bool {
    __find_generic_Lambda::<*const OpIndex, OpIndex>::call_OpIndex_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_f180(
    __args: *mut __find_generic_Lambda<*mut *mut StatsCollector_AllocationObserver, *mut rt::c_void>,
    __args_2: *mut StatsCollector_AllocationObserver,
) -> bool {
    __find_generic_Lambda::<*mut *mut StatsCollector_AllocationObserver, *mut rt::c_void>::call_AllocationObserver_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_5ac0(
    __args: *mut __find_generic_288f_Lambda,
    __args_2: *mut pair<String16, unique_ptr_DictionaryValue>,
) -> bool {
    __find_generic_288f_Lambda::call_ae1a(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_cee3(
    __args: *mut __find_generic_715b_Lambda,
    __args_2: shared_ptr<BackingStore, *mut BackingStore>,
) -> bool {
    __find_generic_715b_Lambda::call_shared_ptr_BackingStore_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_string_ref(
    __args: *mut __find_generic_Lambda<*mut string, string>,
    __args_2: *mut string,
) -> bool {
    __find_generic_Lambda::<*mut string, string>::__Cr_call_string_ref_string_ref_const_55_7feb4(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_8795(
    __args: *mut __find_generic_Lambda<*mut InstructionOperand, InstructionOperand>,
    __args_2: *mut InstructionOperand,
) -> bool {
    __find_generic_Lambda::<*mut InstructionOperand, InstructionOperand>::call_InstructionOperand_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_String16_ref(
    __args: *mut __find_generic_Lambda<*mut String16, String16>,
    __args_2: *mut String16,
) -> bool {
    __find_generic_Lambda::<*mut String16, String16>::call_String16_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_fn_ref(
    __args: *mut __find_generic_Lambda<
        *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
        Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    >,
    __args_2: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
) -> bool {
    __find_generic_Lambda::<
        *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
        Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
    >::call_fn_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_isize_ref_isize_ref(
    __args: *mut __max_element_call_isize_array_ref_identity_less_Lambda,
    __args_2: isize,
    __args_3: isize,
) -> bool {
    __max_element_call_isize_array_ref_identity_less_Lambda::call_isize_ref_isize_ref(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_i32_i32_ref(
    __args: *mut __upper_bound_call_7e34_Lambda,
    __args_2: i32,
    __args_3: i32,
) -> bool {
    __upper_bound_call_7e34_Lambda::call_i32_i32(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda___alt_0_Ok__string_ref(
    __args: *mut __dtor___destroy_Lambda<__traits_Ok__string_Err__TemporalError>,
    __args_2: *mut __alt_0_Ok__string,
) {
    __dtor___destroy_Lambda::<__traits_Ok__string_Err__TemporalError>::call___alt_0_Ok__string(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_c04e(
    __args: *mut __dtor___destroy_Lambda<__traits_93c5>,
    __args_2: *mut __alt_0_Ok__unique_ptr_Duration,
) {
    __dtor___destroy_Lambda::<__traits_93c5>::call___alt_0_Ok__unique_ptr_Duration(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_c9f1(
    __args: *mut __dtor___destroy_Lambda<__traits_b1dd>,
    __args_2: *mut __alt_0_Ok__unique_ptr_Instant,
) {
    __dtor___destroy_Lambda::<__traits_b1dd>::call___alt_0_Ok__unique_ptr_Instant(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_b927(
    __args: *mut __dtor___destroy_Lambda<__traits_35c4>,
    __args_2: *mut __alt_0_Ok__unique_ptr_ParsedDate,
) {
    __dtor___destroy_Lambda::<__traits_35c4>::call_20eb(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_9975(
    __args: *mut __dtor___destroy_Lambda<__traits_a032>,
    __args_2: *mut __alt_0_Ok__unique_ptr_ParsedDateTime,
) {
    __dtor___destroy_Lambda::<__traits_a032>::call_a1ef(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_c81c(__args: *mut __dtor___destroy_Lambda<__traits_271a>, __args_2: *mut __alt_0_cfa0) {
    __dtor___destroy_Lambda::<__traits_271a>::call_fbe5(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_afae(
    __args: *mut __dtor___destroy_Lambda<__traits_5836>,
    __args_2: *mut __alt_0_Ok__unique_ptr_PlainDate,
) {
    __dtor___destroy_Lambda::<__traits_5836>::call___alt_0_Ok__unique_ptr_PlainDate(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_dcd6(
    __args: *mut __dtor___destroy_Lambda<__traits_75ce>,
    __args_2: *mut __alt_0_Ok__unique_ptr_PlainDateTime,
) {
    __dtor___destroy_Lambda::<__traits_75ce>::call_0f49(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_9c53(
    __args: *mut __dtor___destroy_Lambda<__traits_d2d6>,
    __args_2: *mut __alt_0_Ok__unique_ptr_PlainMonthDay,
) {
    __dtor___destroy_Lambda::<__traits_d2d6>::call_3a14(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_124f(
    __args: *mut __dtor___destroy_Lambda<__traits_83c0>,
    __args_2: *mut __alt_0_Ok__unique_ptr_PlainTime,
) {
    __dtor___destroy_Lambda::<__traits_83c0>::call___alt_0_Ok__unique_ptr_PlainTime(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_0642(
    __args: *mut __dtor___destroy_Lambda<__traits_2af9>,
    __args_2: *mut __alt_0_Ok__unique_ptr_PlainYearMonth,
) {
    __dtor___destroy_Lambda::<__traits_2af9>::call_cd54(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_85ed(
    __args: *mut __dtor___destroy_Lambda<__traits_6db2>,
    __args_2: *mut __alt_0_Ok__unique_ptr_Provider,
) {
    __dtor___destroy_Lambda::<__traits_6db2>::call___alt_0_Ok__unique_ptr_Provider(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_764b(
    __args: *mut __dtor___destroy_Lambda<__traits_96c0>,
    __args_2: *mut __alt_0_Ok__unique_ptr_ZonedDateTime,
) {
    __dtor___destroy_Lambda::<__traits_96c0>::call_9faa(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_cb09(
    __args: *mut __dtor___destroy_Lambda<__traits_72b8>,
    __args_2: *mut __alt_0_Ok__OwnedRelativeTo,
) {
    __dtor___destroy_Lambda::<__traits_72b8>::call___alt_0_Ok__OwnedRelativeTo(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_1829(__args: *mut HashKey_Hash_Abort_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Abort_ptr_1_0::container_internal_call_usize_const_5aa18(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_eed3(__args: *mut HashKey_Hash_30d6, __args_2: usize) -> usize {
    HashKey_Hash_30d6::container_internal_call_usize_const_986fa(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_5bfc(__args: *mut HashKey_Hash_AllocationBlock_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_AllocationBlock_ptr_1_0::container_internal_call_usize_const_7632c(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_30a6(__args: *mut HashKey_Hash_ArgumentsElements_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ArgumentsElements_ptr_1_0::container_internal_call_usize_const_2d536(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_1370(__args: *mut HashKey_Hash_ArgumentsLength_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ArgumentsLength_ptr_1_0::container_internal_call_usize_const_9bf42(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_dba8(__args: *mut HashKey_Hash_AssertInt32_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_AssertInt32_ptr_1_0::container_internal_call_usize_const_21e94(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c148(__args: *mut HashKey_Hash_AssertPeeled_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_AssertPeeled_ptr_1_0::container_internal_call_usize_const_c18ac(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c245(__args: *mut HashKey_Hash_AssertRangeFloat64_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_AssertRangeFloat64_ptr_1_0::container_internal_call_usize_const_ba967(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_5365(__args: *mut HashKey_Hash_AssertRangeInt32_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_AssertRangeInt32_ptr_1_0::container_internal_call_usize_const_776eb(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_11b5(__args: *mut HashKey_Hash_AssumeMap_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_AssumeMap_ptr_1_0::container_internal_call_usize_const_213d2(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6c3b(__args: *mut HashKey_Hash_AssumeType_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_AssumeType_ptr_1_0::container_internal_call_usize_const_fabdb(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_a689(__args: *mut HashKey_Hash_e1b1, __args_2: usize) -> usize {
    HashKey_Hash_e1b1::container_internal_call_usize_const_18c36(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d7d2(__args: *mut HashKey_Hash_BigIntCompare_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_BigIntCompare_ptr_1_0::container_internal_call_usize_const_b99c4(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3e3b(__args: *mut HashKey_Hash_BigIntNegate_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_BigIntNegate_ptr_1_0::container_internal_call_usize_const_257c8(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4b00(__args: *mut HashKey_Hash_0f34, __args_2: usize) -> usize {
    HashKey_Hash_0f34::container_internal_call_usize_const_53294(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d7ca(__args: *mut HashKey_Hash_89f8, __args_2: usize) -> usize {
    HashKey_Hash_89f8::container_internal_call_usize_const_18e27(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9448(__args: *mut HashKey_Hash_cde9, __args_2: usize) -> usize {
    HashKey_Hash_cde9::container_internal_call_usize_const_c4840(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f9fc(__args: *mut HashKey_Hash_225d, __args_2: usize) -> usize {
    HashKey_Hash_225d::container_internal_call_usize_const_80e73(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_77f4(__args: *mut HashKey_Hash_2a7e, __args_2: usize) -> usize {
    HashKey_Hash_2a7e::container_internal_call_usize_const_c9287(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_98f8(__args: *mut HashKey_Hash_30d9, __args_2: usize) -> usize {
    HashKey_Hash_30d9::container_internal_call_usize_const_032bd(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2a5e(__args: *mut HashKey_Hash_4743, __args_2: usize) -> usize {
    HashKey_Hash_4743::container_internal_call_usize_const_148a1(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_8ec4(__args: *mut HashKey_Hash_2db9, __args_2: usize) -> usize {
    HashKey_Hash_2db9::container_internal_call_usize_const_c6c26(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_13ad(__args: *mut HashKey_Hash_9987, __args_2: usize) -> usize {
    HashKey_Hash_9987::container_internal_call_usize_const_0a8b0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b2cd(__args: *mut HashKey_Hash_BranchIfJSReceiver_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_BranchIfJSReceiver_ptr_1_0::container_internal_call_usize_const_9a5a82b22e88ca8c(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f224(__args: *mut HashKey_Hash_9160, __args_2: usize) -> usize {
    HashKey_Hash_9160::container_internal_call_usize_const_5702a(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e174(__args: *mut HashKey_Hash_6a1f, __args_2: usize) -> usize {
    HashKey_Hash_6a1f::container_internal_call_usize_const_1955f(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d90f(__args: *mut HashKey_Hash_BranchIfSmi_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_BranchIfSmi_ptr_1_0::container_internal_call_usize_const_39f4f(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_1a4d(__args: *mut HashKey_Hash_5763, __args_2: usize) -> usize {
    HashKey_Hash_5763::container_internal_call_usize_const_ad077(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b920(__args: *mut HashKey_Hash_eafa, __args_2: usize) -> usize {
    HashKey_Hash_eafa::container_internal_call_usize_const_f7591(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_89a6(__args: *mut HashKey_Hash_6315, __args_2: usize) -> usize {
    HashKey_Hash_6315::container_internal_call_usize_const_16158(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_0a53(__args: *mut HashKey_Hash_5784, __args_2: usize) -> usize {
    HashKey_Hash_5784::container_internal_call_usize_const_e758c(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_8af5(__args: *mut HashKey_Hash_4d49, __args_2: usize) -> usize {
    HashKey_Hash_4d49::container_internal_call_usize_const_a1dd5(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7703(__args: *mut HashKey_Hash_54dd, __args_2: usize) -> usize {
    HashKey_Hash_54dd::container_internal_call_usize_const_9a9cb(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3f77(__args: *mut HashKey_Hash_6a83, __args_2: usize) -> usize {
    HashKey_Hash_6a83::container_internal_call_usize_const_9e674(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_8d46(__args: *mut HashKey_Hash_Call_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Call_ptr_1_0::container_internal_call_usize_const_6b3db(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b74e(__args: *mut HashKey_Hash_CallBuiltin_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CallBuiltin_ptr_1_0::container_internal_call_usize_const_b351f(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b7c7(__args: *mut HashKey_Hash_CallForwardVarargs_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CallForwardVarargs_ptr_1_0::container_internal_call_usize_const_ea4b9(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_a5e2(__args: *mut HashKey_Hash_5db1, __args_2: usize) -> usize {
    HashKey_Hash_5db1::container_internal_call_usize_const_987aa(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3b78(__args: *mut HashKey_Hash_CallKnownBuiltin_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CallKnownBuiltin_ptr_1_0::container_internal_call_usize_const_ea995(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2477(__args: *mut HashKey_Hash_CallKnownJSFunction_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CallKnownJSFunction_ptr_1_0::container_internal_call_usize_const_22328(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7216(__args: *mut HashKey_Hash_CallRuntime_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CallRuntime_ptr_1_0::container_internal_call_usize_const_3274c(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_31b4(__args: *mut HashKey_Hash_CallSelf_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CallSelf_ptr_1_0::container_internal_call_usize_const_95ddd(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_1ee8(__args: *mut HashKey_Hash_CallWithArrayLike_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CallWithArrayLike_ptr_1_0::container_internal_call_usize_const_a35a3(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3702(__args: *mut HashKey_Hash_CallWithSpread_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CallWithSpread_ptr_1_0::container_internal_call_usize_const_f7f35(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9fb4(__args: *mut HashKey_Hash_a3fd, __args_2: usize) -> usize {
    HashKey_Hash_a3fd::container_internal_call_usize_const_97470(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d8d5(__args: *mut HashKey_Hash_cd65, __args_2: usize) -> usize {
    HashKey_Hash_cd65::container_internal_call_usize_const_01c22(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b594(__args: *mut HashKey_Hash_702c, __args_2: usize) -> usize {
    HashKey_Hash_702c::container_internal_call_usize_const_76560(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_bb88(__args: *mut HashKey_Hash_74d4, __args_2: usize) -> usize {
    HashKey_Hash_74d4::container_internal_call_usize_const_54098(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f21e(__args: *mut HashKey_Hash_fb54, __args_2: usize) -> usize {
    HashKey_Hash_fb54::container_internal_call_usize_const_9b594(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_a41e(__args: *mut HashKey_Hash_0f0e, __args_2: usize) -> usize {
    HashKey_Hash_0f0e::container_internal_call_usize_const_1e3bd(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f642(__args: *mut HashKey_Hash_659b, __args_2: usize) -> usize {
    HashKey_Hash_659b::container_internal_call_usize_const_4aadd(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_12bf(__args: *mut HashKey_Hash_8f0e, __args_2: usize) -> usize {
    HashKey_Hash_8f0e::container_internal_call_usize_const_57b49(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_63f4(__args: *mut HashKey_Hash_8a9a, __args_2: usize) -> usize {
    HashKey_Hash_8a9a::container_internal_call_usize_const_efda7(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7b04(__args: *mut HashKey_Hash_3c15, __args_2: usize) -> usize {
    HashKey_Hash_3c15::container_internal_call_usize_const_37030(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_0505(__args: *mut HashKey_Hash_CheckDynamicValue_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckDynamicValue_ptr_1_0::container_internal_call_usize_const_8c482(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7d61(__args: *mut HashKey_Hash_CheckFloat64IsSmi_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckFloat64IsSmi_ptr_1_0::container_internal_call_usize_const_92f66(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f845(__args: *mut HashKey_Hash_a21e, __args_2: usize) -> usize {
    HashKey_Hash_a21e::container_internal_call_usize_const_3c537(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6c21(__args: *mut HashKey_Hash_CheckHeapObject_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckHeapObject_ptr_1_0::container_internal_call_usize_const_630fc(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f981(__args: *mut HashKey_Hash_1443, __args_2: usize) -> usize {
    HashKey_Hash_1443::container_internal_call_usize_const_aa1e0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_0980(__args: *mut HashKey_Hash_73c4, __args_2: usize) -> usize {
    HashKey_Hash_73c4::container_internal_call_usize_const_88038(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6463(__args: *mut HashKey_Hash_CheckHomomorphicMap_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckHomomorphicMap_ptr_1_0::container_internal_call_usize_const_abd63(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b025(__args: *mut HashKey_Hash_CheckInstanceType_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckInstanceType_ptr_1_0::container_internal_call_usize_const_790a8(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_739e(__args: *mut HashKey_Hash_CheckInt32Condition_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckInt32Condition_ptr_1_0::container_internal_call_usize_const_8ef34(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_38c1(__args: *mut HashKey_Hash_CheckInt32IsSmi_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckInt32IsSmi_ptr_1_0::container_internal_call_usize_const_ecc71(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_db23(__args: *mut HashKey_Hash_CheckIntPtrIsSmi_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckIntPtrIsSmi_ptr_1_0::container_internal_call_usize_const_ddf3a(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_20fe(__args: *mut HashKey_Hash_08b6, __args_2: usize) -> usize {
    HashKey_Hash_08b6::container_internal_call_usize_const_005c2(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_bb4f(__args: *mut HashKey_Hash_3269, __args_2: usize) -> usize {
    HashKey_Hash_3269::container_internal_call_usize_const_73c49(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_1961(__args: *mut HashKey_Hash_CheckMaglevType_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckMaglevType_ptr_1_0::container_internal_call_usize_const_9d639(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6101(__args: *mut HashKey_Hash_CheckMaps_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckMaps_ptr_1_0::container_internal_call_usize_const_3fcff(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d8fe(__args: *mut HashKey_Hash_e2a5, __args_2: usize) -> usize {
    HashKey_Hash_e2a5::container_internal_call_usize_const_5042b(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_26f1(__args: *mut HashKey_Hash_ef4b, __args_2: usize) -> usize {
    HashKey_Hash_ef4b::container_internal_call_usize_const_b3cd6(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4f69(__args: *mut HashKey_Hash_f08b, __args_2: usize) -> usize {
    HashKey_Hash_f08b::container_internal_call_usize_const_64e44(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2a12(__args: *mut HashKey_Hash_CheckNotHole_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckNotHole_ptr_1_0::container_internal_call_usize_const_48a6e(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_bfd1(__args: *mut HashKey_Hash_CheckNotUndefined_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckNotUndefined_ptr_1_0::container_internal_call_usize_const_237cd(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d4de(__args: *mut HashKey_Hash_CheckNumber_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckNumber_ptr_1_0::container_internal_call_usize_const_b91fb(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c834(__args: *mut HashKey_Hash_CheckSmi_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckSmi_ptr_1_0::container_internal_call_usize_const_e64b3(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_5f9e(__args: *mut HashKey_Hash_CheckString_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckString_ptr_1_0::container_internal_call_usize_const_24114(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_fdae(__args: *mut HashKey_Hash_986c, __args_2: usize) -> usize {
    HashKey_Hash_986c::container_internal_call_usize_const_cc229(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2fda(__args: *mut HashKey_Hash_023b, __args_2: usize) -> usize {
    HashKey_Hash_023b::container_internal_call_usize_const_99b77(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f414(__args: *mut HashKey_Hash_CheckSymbol_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckSymbol_ptr_1_0::container_internal_call_usize_const_9a17d(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c3c8(__args: *mut HashKey_Hash_c8af, __args_2: usize) -> usize {
    HashKey_Hash_c8af::container_internal_call_usize_const_9512f(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d71e(__args: *mut HashKey_Hash_6345, __args_2: usize) -> usize {
    HashKey_Hash_6345::container_internal_call_usize_const_1bce8(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ce38(__args: *mut HashKey_Hash_CheckUint32IsSmi_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckUint32IsSmi_ptr_1_0::container_internal_call_usize_const_56a69(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_47a0(__args: *mut HashKey_Hash_CheckValue_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckValue_ptr_1_0::container_internal_call_usize_const_df0d9(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c989(__args: *mut HashKey_Hash_4871, __args_2: usize) -> usize {
    HashKey_Hash_4871::container_internal_call_usize_const_a1424(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7cda(__args: *mut HashKey_Hash_1d54, __args_2: usize) -> usize {
    HashKey_Hash_1d54::container_internal_call_usize_const_8d978(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ec73(__args: *mut HashKey_Hash_5678, __args_2: usize) -> usize {
    HashKey_Hash_5678::container_internal_call_usize_const_b7238(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_fc3f(__args: *mut HashKey_Hash_e132, __args_2: usize) -> usize {
    HashKey_Hash_e132::container_internal_call_usize_const_e7b4e(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_1dd2(__args: *mut HashKey_Hash_d3cf, __args_2: usize) -> usize {
    HashKey_Hash_d3cf::container_internal_call_usize_const_8c95f(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c385(__args: *mut HashKey_Hash_085d, __args_2: usize) -> usize {
    HashKey_Hash_085d::container_internal_call_usize_const_9efb1(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_abe7(__args: *mut HashKey_Hash_dd82, __args_2: usize) -> usize {
    HashKey_Hash_dd82::container_internal_call_usize_const_572ff(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3805(__args: *mut HashKey_Hash_9909, __args_2: usize) -> usize {
    HashKey_Hash_9909::container_internal_call_usize_const_3d1f3(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7148(__args: *mut HashKey_Hash_d36a, __args_2: usize) -> usize {
    HashKey_Hash_d36a::container_internal_call_usize_const_c5b3d(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3aa8(__args: *mut HashKey_Hash_4a8f, __args_2: usize) -> usize {
    HashKey_Hash_4a8f::container_internal_call_usize_const_d8c9b(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d39a(__args: *mut HashKey_Hash_cbeb, __args_2: usize) -> usize {
    HashKey_Hash_cbeb::container_internal_call_usize_const_ce237(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2f26(__args: *mut HashKey_Hash_ea4a, __args_2: usize) -> usize {
    HashKey_Hash_ea4a::container_internal_call_usize_const_2c45b(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_374d(__args: *mut HashKey_Hash_1a35, __args_2: usize) -> usize {
    HashKey_Hash_1a35::container_internal_call_usize_const_ccedb(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_aa81(__args: *mut HashKey_Hash_30fa, __args_2: usize) -> usize {
    HashKey_Hash_30fa::container_internal_call_usize_const_09ca6(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_184c(__args: *mut HashKey_Hash_b739, __args_2: usize) -> usize {
    HashKey_Hash_b739::container_internal_call_usize_const_e274d(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b561(__args: *mut HashKey_Hash_5624, __args_2: usize) -> usize {
    HashKey_Hash_5624::container_internal_call_usize_const_f9ac0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f8d1(__args: *mut HashKey_Hash_0ba6, __args_2: usize) -> usize {
    HashKey_Hash_0ba6::container_internal_call_usize_const_62964(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7db7(__args: *mut HashKey_Hash_ed95, __args_2: usize) -> usize {
    HashKey_Hash_ed95::container_internal_call_usize_const_6fd43(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_80ef(__args: *mut HashKey_Hash_a900, __args_2: usize) -> usize {
    HashKey_Hash_a900::container_internal_call_usize_const_8d8c9(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_52a3(__args: *mut HashKey_Hash_CheckedSmiDecrement_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckedSmiDecrement_ptr_1_0::container_internal_call_usize_const_88093(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_af48(__args: *mut HashKey_Hash_CheckedSmiIncrement_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckedSmiIncrement_ptr_1_0::container_internal_call_usize_const_5796e(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6647(__args: *mut HashKey_Hash_2cb1, __args_2: usize) -> usize {
    HashKey_Hash_2cb1::container_internal_call_usize_const_1a9c8(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c413(__args: *mut HashKey_Hash_fa41, __args_2: usize) -> usize {
    HashKey_Hash_fa41::container_internal_call_usize_const_06464(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_aa20(__args: *mut HashKey_Hash_1f99, __args_2: usize) -> usize {
    HashKey_Hash_1f99::container_internal_call_usize_const_38273(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9f47(__args: *mut HashKey_Hash_CheckedSmiTagInt32_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckedSmiTagInt32_ptr_1_0::container_internal_call_usize_const_1bf05(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_623d(__args: *mut HashKey_Hash_CheckedSmiTagIntPtr_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckedSmiTagIntPtr_ptr_1_0::container_internal_call_usize_const_96873(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4b6c(__args: *mut HashKey_Hash_CheckedSmiTagUint32_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckedSmiTagUint32_ptr_1_0::container_internal_call_usize_const_50808(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_0e1d(__args: *mut HashKey_Hash_CheckedSmiUntag_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckedSmiUntag_ptr_1_0::container_internal_call_usize_const_b2d1a(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3019(__args: *mut HashKey_Hash_5519, __args_2: usize) -> usize {
    HashKey_Hash_5519::container_internal_call_usize_const_bdead(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ab37(__args: *mut HashKey_Hash_CheckpointedJump_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckpointedJump_ptr_1_0::container_internal_call_usize_const_aaf53(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_511a(__args: *mut HashKey_Hash_ConsStringMap_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ConsStringMap_ptr_1_0::container_internal_call_usize_const_91a53(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_cc5e(__args: *mut HashKey_Hash_ConstantGapMove_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ConstantGapMove_ptr_1_0::container_internal_call_usize_const_d2368(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_abf5(__args: *mut HashKey_Hash_Construct_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Construct_ptr_1_0::container_internal_call_usize_const_2a962(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_5b4b(__args: *mut HashKey_Hash_760f, __args_2: usize) -> usize {
    HashKey_Hash_760f::container_internal_call_usize_const_d7394(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2950(__args: *mut HashKey_Hash_ConstructWithSpread_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ConstructWithSpread_ptr_1_0::container_internal_call_usize_const_86550(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4667(__args: *mut HashKey_Hash_eade, __args_2: usize) -> usize {
    HashKey_Hash_eade::container_internal_call_usize_const_f8b9b(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3e1e(__args: *mut HashKey_Hash_ConvertReceiver_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ConvertReceiver_ptr_1_0::container_internal_call_usize_const_971fc(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_cc60(__args: *mut HashKey_Hash_CreateArrayLiteral_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CreateArrayLiteral_ptr_1_0::container_internal_call_usize_const_6666f(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_8525(__args: *mut HashKey_Hash_CreateClosure_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CreateClosure_ptr_1_0::container_internal_call_usize_const_dc63f(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9de0(__args: *mut HashKey_Hash_457d, __args_2: usize) -> usize {
    HashKey_Hash_457d::container_internal_call_usize_const_b7d51(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b494(__args: *mut HashKey_Hash_2910, __args_2: usize) -> usize {
    HashKey_Hash_2910::container_internal_call_usize_const_13037(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_61e6(__args: *mut HashKey_Hash_CreateObjectLiteral_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CreateObjectLiteral_ptr_1_0::container_internal_call_usize_const_963bf(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_44a0(__args: *mut HashKey_Hash_CreateRegExpLiteral_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CreateRegExpLiteral_ptr_1_0::container_internal_call_usize_const_840a6(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_acb3(__args: *mut HashKey_Hash_c614, __args_2: usize) -> usize {
    HashKey_Hash_c614::container_internal_call_usize_const_d0acc(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_bd50(__args: *mut HashKey_Hash_ecd3, __args_2: usize) -> usize {
    HashKey_Hash_ecd3::container_internal_call_usize_const_fd4c9(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_bf8e(__args: *mut HashKey_Hash_Dead_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Dead_ptr_1_0::container_internal_call_usize_const_8479a(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_1754(__args: *mut HashKey_Hash_DeadValue_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_DeadValue_ptr_1_0::container_internal_call_usize_const_0f279(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9b69(__args: *mut HashKey_Hash_DebugBreak_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_DebugBreak_ptr_1_0::container_internal_call_usize_const_89f3a(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_8911(__args: *mut HashKey_Hash_8ea2, __args_2: usize) -> usize {
    HashKey_Hash_8ea2::container_internal_call_usize_const_fef49(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ae6d(__args: *mut HashKey_Hash_5b5a, __args_2: usize) -> usize {
    HashKey_Hash_5b5a::container_internal_call_usize_const_6e79a(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_62bf(__args: *mut HashKey_Hash_DeleteProperty_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_DeleteProperty_ptr_1_0::container_internal_call_usize_const_57444(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_06d0(__args: *mut HashKey_Hash_Deopt_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Deopt_ptr_1_0::container_internal_call_usize_const_2944e(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_5311(__args: *mut HashKey_Hash_b365, __args_2: usize) -> usize {
    HashKey_Hash_b365::container_internal_call_usize_const_c1283(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_06c5(__args: *mut HashKey_Hash_c7bb, __args_2: usize) -> usize {
    HashKey_Hash_c7bb::container_internal_call_usize_const_4e2f2(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_fafa(__args: *mut HashKey_Hash_FastCreateClosure_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_FastCreateClosure_ptr_1_0::container_internal_call_usize_const_1a40c(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9b45(__args: *mut HashKey_Hash_Float64Abs_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Abs_ptr_1_0::container_internal_call_usize_const_444bc(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e909(__args: *mut HashKey_Hash_Float64Add_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Add_ptr_1_0::container_internal_call_usize_const_54664(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6f97(__args: *mut HashKey_Hash_Float64Compare_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Compare_ptr_1_0::container_internal_call_usize_const_24ee6(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e83c(__args: *mut HashKey_Hash_Float64Constant_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Constant_ptr_1_0::container_internal_call_usize_const_7e934(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_87be(__args: *mut HashKey_Hash_3e90, __args_2: usize) -> usize {
    HashKey_Hash_3e90::container_internal_call_usize_const_530be(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f88a(__args: *mut HashKey_Hash_Float64Divide_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Divide_ptr_1_0::container_internal_call_usize_const_92f7d(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3894(__args: *mut HashKey_Hash_Float64Exponentiate_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Exponentiate_ptr_1_0::container_internal_call_usize_const_d0cf6(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c3f3(__args: *mut HashKey_Hash_2c09, __args_2: usize) -> usize {
    HashKey_Hash_2c09::container_internal_call_usize_const_ae7ea(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_5c04(__args: *mut HashKey_Hash_Float64Ieee754Unary_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Ieee754Unary_ptr_1_0::container_internal_call_usize_const_e9bd4(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ddbe(__args: *mut HashKey_Hash_Float64Max_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Max_ptr_1_0::container_internal_call_usize_const_b2858(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_445d(__args: *mut HashKey_Hash_Float64Min_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Min_ptr_1_0::container_internal_call_usize_const_a71b9(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b6c2(__args: *mut HashKey_Hash_Float64Modulus_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Modulus_ptr_1_0::container_internal_call_usize_const_ce415(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_26c2(__args: *mut HashKey_Hash_Float64Multiply_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Multiply_ptr_1_0::container_internal_call_usize_const_28756(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d562(__args: *mut HashKey_Hash_Float64Negate_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Negate_ptr_1_0::container_internal_call_usize_const_d0af5(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_1cd4(__args: *mut HashKey_Hash_Float64Round_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Round_ptr_1_0::container_internal_call_usize_const_8b1fc(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3073(__args: *mut HashKey_Hash_5cd2, __args_2: usize) -> usize {
    HashKey_Hash_5cd2::container_internal_call_usize_const_e30a0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e901(__args: *mut HashKey_Hash_Float64SameValue_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64SameValue_ptr_1_0::container_internal_call_usize_const_015c7(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_8ba1(__args: *mut HashKey_Hash_4d9e, __args_2: usize) -> usize {
    HashKey_Hash_4d9e::container_internal_call_usize_const_3672d(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_1f0c(__args: *mut HashKey_Hash_Float64Sqrt_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Sqrt_ptr_1_0::container_internal_call_usize_const_b809a(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7303(__args: *mut HashKey_Hash_Float64Subtract_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Subtract_ptr_1_0::container_internal_call_usize_const_a195d(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f924(__args: *mut HashKey_Hash_Float64ToBoolean_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64ToBoolean_ptr_1_0::container_internal_call_usize_const_fc821(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_80f9(__args: *mut HashKey_Hash_ae49, __args_2: usize) -> usize {
    HashKey_Hash_ae49::container_internal_call_usize_const_c3915(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3c1d(__args: *mut HashKey_Hash_Float64ToString_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64ToString_ptr_1_0::container_internal_call_usize_const_97529(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e1fd(__args: *mut HashKey_Hash_Float64ToTagged_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64ToTagged_ptr_1_0::container_internal_call_usize_const_f98eb(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e43b(__args: *mut HashKey_Hash_240e, __args_2: usize) -> usize {
    HashKey_Hash_240e::container_internal_call_usize_const_21a56(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d678(__args: *mut HashKey_Hash_ForInNext_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ForInNext_ptr_1_0::container_internal_call_usize_const_92123(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e070(__args: *mut HashKey_Hash_ForInPrepare_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ForInPrepare_ptr_1_0::container_internal_call_usize_const_9db9b(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3ca0(__args: *mut HashKey_Hash_FulfillPromise_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_FulfillPromise_ptr_1_0::container_internal_call_usize_const_0022a(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_33c8(__args: *mut HashKey_Hash_df4c, __args_2: usize) -> usize {
    HashKey_Hash_df4c::container_internal_call_usize_const_c8380(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_64b3(__args: *mut HashKey_Hash_GapMove_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GapMove_ptr_1_0::container_internal_call_usize_const_2d9b9(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_5413(__args: *mut HashKey_Hash_15de, __args_2: usize) -> usize {
    HashKey_Hash_15de::container_internal_call_usize_const_29062(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3e87(__args: *mut HashKey_Hash_GeneratorStore_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GeneratorStore_ptr_1_0::container_internal_call_usize_const_2f00f(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_a5dc(__args: *mut HashKey_Hash_GenericAdd_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericAdd_ptr_1_0::container_internal_call_usize_const_7b5af(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_bab7(__args: *mut HashKey_Hash_GenericBitwiseAnd_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericBitwiseAnd_ptr_1_0::container_internal_call_usize_const_22433(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_a22e(__args: *mut HashKey_Hash_GenericBitwiseNot_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericBitwiseNot_ptr_1_0::container_internal_call_usize_const_ab756(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_8587(__args: *mut HashKey_Hash_GenericBitwiseOr_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericBitwiseOr_ptr_1_0::container_internal_call_usize_const_cea09(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b338(__args: *mut HashKey_Hash_GenericBitwiseXor_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericBitwiseXor_ptr_1_0::container_internal_call_usize_const_45ef6(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_959c(__args: *mut HashKey_Hash_GenericDecrement_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericDecrement_ptr_1_0::container_internal_call_usize_const_d959a(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_59e3(__args: *mut HashKey_Hash_GenericDivide_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericDivide_ptr_1_0::container_internal_call_usize_const_5714f(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4601(__args: *mut HashKey_Hash_GenericEqual_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericEqual_ptr_1_0::container_internal_call_usize_const_52d79(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f0e5(__args: *mut HashKey_Hash_GenericExponentiate_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericExponentiate_ptr_1_0::container_internal_call_usize_const_ec1b6(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e9bc(__args: *mut HashKey_Hash_GenericGreaterThan_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericGreaterThan_ptr_1_0::container_internal_call_usize_const_6a31e(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_735d(__args: *mut HashKey_Hash_6dd0, __args_2: usize) -> usize {
    HashKey_Hash_6dd0::container_internal_call_usize_const_9233f(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c067(__args: *mut HashKey_Hash_GenericIncrement_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericIncrement_ptr_1_0::container_internal_call_usize_const_5f73b(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7c8b(__args: *mut HashKey_Hash_GenericLessThan_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericLessThan_ptr_1_0::container_internal_call_usize_const_2dd61(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_de02(__args: *mut HashKey_Hash_680a, __args_2: usize) -> usize {
    HashKey_Hash_680a::container_internal_call_usize_const_2019d(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_48b1(__args: *mut HashKey_Hash_GenericModulus_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericModulus_ptr_1_0::container_internal_call_usize_const_92187(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d031(__args: *mut HashKey_Hash_GenericMultiply_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericMultiply_ptr_1_0::container_internal_call_usize_const_a1551(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_de93(__args: *mut HashKey_Hash_GenericNegate_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericNegate_ptr_1_0::container_internal_call_usize_const_38142(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_8f36(__args: *mut HashKey_Hash_GenericShiftLeft_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericShiftLeft_ptr_1_0::container_internal_call_usize_const_767d0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_844a(__args: *mut HashKey_Hash_GenericShiftRight_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericShiftRight_ptr_1_0::container_internal_call_usize_const_bcf11(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_802e(__args: *mut HashKey_Hash_6f70, __args_2: usize) -> usize {
    HashKey_Hash_6f70::container_internal_call_usize_const_d43c6(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_5a20(__args: *mut HashKey_Hash_GenericStrictEqual_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericStrictEqual_ptr_1_0::container_internal_call_usize_const_64b87(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9bcb(__args: *mut HashKey_Hash_GenericSubtract_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericSubtract_ptr_1_0::container_internal_call_usize_const_1516d(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_bd3a(__args: *mut HashKey_Hash_2a64, __args_2: usize) -> usize {
    HashKey_Hash_2a64::container_internal_call_usize_const_45c50(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_cbd5(__args: *mut HashKey_Hash_GetIterator_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GetIterator_ptr_1_0::container_internal_call_usize_const_2c81f(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e171(__args: *mut HashKey_Hash_GetKeyedGeneric_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GetKeyedGeneric_ptr_1_0::container_internal_call_usize_const_6624d(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ecb8(__args: *mut HashKey_Hash_ff0f, __args_2: usize) -> usize {
    HashKey_Hash_ff0f::container_internal_call_usize_const_4bd3a(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c939(__args: *mut HashKey_Hash_GetTemplateObject_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GetTemplateObject_ptr_1_0::container_internal_call_usize_const_d6f45(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_14f7(__args: *mut HashKey_Hash_9f32, __args_2: usize) -> usize {
    HashKey_Hash_9f32::container_internal_call_usize_const_69a25(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_20e2(__args: *mut HashKey_Hash_HasInPrototypeChain_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_HasInPrototypeChain_ptr_1_0::container_internal_call_usize_const_1c588(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6377(__args: *mut HashKey_Hash_HeapConstant_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_HeapConstant_ptr_1_0::container_internal_call_usize_const_8cd1f(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ae69(__args: *mut HashKey_Hash_8bee, __args_2: usize) -> usize {
    HashKey_Hash_8bee::container_internal_call_usize_const_e45be(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b20e(__args: *mut HashKey_Hash_31ea, __args_2: usize) -> usize {
    HashKey_Hash_31ea::container_internal_call_usize_const_5e04a(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_0956(__args: *mut HashKey_Hash_e9e4, __args_2: usize) -> usize {
    HashKey_Hash_e9e4::container_internal_call_usize_const_e56b0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4afe(__args: *mut HashKey_Hash_Identity_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Identity_ptr_1_0::container_internal_call_usize_const_415e7(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9b8d(__args: *mut HashKey_Hash_InitialValue_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_InitialValue_ptr_1_0::container_internal_call_usize_const_95df4(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f2fd(__args: *mut HashKey_Hash_8271, __args_2: usize) -> usize {
    HashKey_Hash_8271::container_internal_call_usize_const_a5745(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_73ae(__args: *mut HashKey_Hash_Int32Add_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32Add_ptr_1_0::container_internal_call_usize_const_41c6b(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4f5e(__args: *mut HashKey_Hash_c6f9, __args_2: usize) -> usize {
    HashKey_Hash_c6f9::container_internal_call_usize_const_49a7c(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_34d2(__args: *mut HashKey_Hash_Int32BitwiseAnd_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32BitwiseAnd_ptr_1_0::container_internal_call_usize_const_92026(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_525e(__args: *mut HashKey_Hash_Int32BitwiseNot_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32BitwiseNot_ptr_1_0::container_internal_call_usize_const_cc277(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_fb27(__args: *mut HashKey_Hash_Int32BitwiseOr_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32BitwiseOr_ptr_1_0::container_internal_call_usize_const_04eb8(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_1703(__args: *mut HashKey_Hash_Int32BitwiseXor_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32BitwiseXor_ptr_1_0::container_internal_call_usize_const_19793(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6336(__args: *mut HashKey_Hash_Int32Compare_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32Compare_ptr_1_0::container_internal_call_usize_const_f77d2(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_445b(__args: *mut HashKey_Hash_Int32Constant_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32Constant_ptr_1_0::container_internal_call_usize_const_202c0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_90df(__args: *mut HashKey_Hash_b3e4, __args_2: usize) -> usize {
    HashKey_Hash_b3e4::container_internal_call_usize_const_73c56(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7568(__args: *mut HashKey_Hash_Int32Decrement_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32Decrement_ptr_1_0::container_internal_call_usize_const_45d21d71454a0d43(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d57f(__args: *mut HashKey_Hash_84d8, __args_2: usize) -> usize {
    HashKey_Hash_84d8::container_internal_call_usize_const_10c12(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b4e0(__args: *mut HashKey_Hash_Int32Divide_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32Divide_ptr_1_0::container_internal_call_usize_const_f36b1(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_750b(__args: *mut HashKey_Hash_0358, __args_2: usize) -> usize {
    HashKey_Hash_0358::container_internal_call_usize_const_6c5a3(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6a86(__args: *mut HashKey_Hash_Int32Increment_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32Increment_ptr_1_0::container_internal_call_usize_const_a1c5d(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_407e(__args: *mut HashKey_Hash_dd00, __args_2: usize) -> usize {
    HashKey_Hash_dd00::container_internal_call_usize_const_51e24(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e202(__args: *mut HashKey_Hash_77aa, __args_2: usize) -> usize {
    HashKey_Hash_77aa::container_internal_call_usize_const_ede99(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_0e36(__args: *mut HashKey_Hash_Int32Multiply_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32Multiply_ptr_1_0::container_internal_call_usize_const_06b34(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_5ca9(__args: *mut HashKey_Hash_1abf, __args_2: usize) -> usize {
    HashKey_Hash_1abf::container_internal_call_usize_const_2ca18(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_01f2(__args: *mut HashKey_Hash_f7a3, __args_2: usize) -> usize {
    HashKey_Hash_f7a3::container_internal_call_usize_const_fdf90(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e29c(__args: *mut HashKey_Hash_1f32, __args_2: usize) -> usize {
    HashKey_Hash_1f32::container_internal_call_usize_const_d5408(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_319d(__args: *mut HashKey_Hash_Int32ShiftLeft_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32ShiftLeft_ptr_1_0::container_internal_call_usize_const_27c7f(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_98d0(__args: *mut HashKey_Hash_Int32ShiftRight_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32ShiftRight_ptr_1_0::container_internal_call_usize_const_bb185(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_1fd9(__args: *mut HashKey_Hash_5958, __args_2: usize) -> usize {
    HashKey_Hash_5958::container_internal_call_usize_const_7bd20(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_08de(__args: *mut HashKey_Hash_Int32Subtract_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32Subtract_ptr_1_0::container_internal_call_usize_const_ffc05(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_901a(__args: *mut HashKey_Hash_7145, __args_2: usize) -> usize {
    HashKey_Hash_7145::container_internal_call_usize_const_bf275(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d94f(__args: *mut HashKey_Hash_Int32ToBoolean_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32ToBoolean_ptr_1_0::container_internal_call_usize_const_1b99a(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_a44a(__args: *mut HashKey_Hash_Int32ToNumber_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32ToNumber_ptr_1_0::container_internal_call_usize_const_9ceb3(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_47dc(__args: *mut HashKey_Hash_Int32ToString_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32ToString_ptr_1_0::container_internal_call_usize_const_36cf8(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c1b4(__args: *mut HashKey_Hash_Int32ToUint8Clamped_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32ToUint8Clamped_ptr_1_0::container_internal_call_usize_const_2224a(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2f8a(__args: *mut HashKey_Hash_IntPtrConstant_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_IntPtrConstant_ptr_1_0::container_internal_call_usize_const_6c435(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4eec(__args: *mut HashKey_Hash_IntPtrToBoolean_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_IntPtrToBoolean_ptr_1_0::container_internal_call_usize_const_f5bab2fc55d8ca8c(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4df2(__args: *mut HashKey_Hash_IntPtrToNumber_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_IntPtrToNumber_ptr_1_0::container_internal_call_usize_const_126d8(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7126(__args: *mut HashKey_Hash_Jump_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Jump_ptr_1_0::container_internal_call_usize_const_c0bee(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d231(__args: *mut HashKey_Hash_JumpLoop_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_JumpLoop_ptr_1_0::container_internal_call_usize_const_76f9c(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2e47(__args: *mut HashKey_Hash_LoadContextSlot_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_LoadContextSlot_ptr_1_0::container_internal_call_usize_const_dc1e8(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_0628(__args: *mut HashKey_Hash_3d57, __args_2: usize) -> usize {
    HashKey_Hash_3d57::container_internal_call_usize_const_37f0d(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9a77(__args: *mut HashKey_Hash_743b, __args_2: usize) -> usize {
    HashKey_Hash_743b::container_internal_call_usize_const_b55f4(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_958b(__args: *mut HashKey_Hash_75ee, __args_2: usize) -> usize {
    HashKey_Hash_75ee::container_internal_call_usize_const_4036704673ba0d43(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_cf12(__args: *mut HashKey_Hash_LoadDictionaryField_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_LoadDictionaryField_ptr_1_0::container_internal_call_usize_const_c112d(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_22fe(__args: *mut HashKey_Hash_9963, __args_2: usize) -> usize {
    HashKey_Hash_9963::container_internal_call_usize_const_6ebd5(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_bdd6(__args: *mut HashKey_Hash_2283, __args_2: usize) -> usize {
    HashKey_Hash_2283::container_internal_call_usize_const_5da69(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e120(__args: *mut HashKey_Hash_5746, __args_2: usize) -> usize {
    HashKey_Hash_5746::container_internal_call_usize_const_1cc21(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_84b8(__args: *mut HashKey_Hash_LoadEnumCacheLength_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_LoadEnumCacheLength_ptr_1_0::container_internal_call_usize_const_9b519(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_40b7(__args: *mut HashKey_Hash_0e9a, __args_2: usize) -> usize {
    HashKey_Hash_0e9a::container_internal_call_usize_const_fb161(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3de2(__args: *mut HashKey_Hash_cf4b, __args_2: usize) -> usize {
    HashKey_Hash_cf4b::container_internal_call_usize_const_e1892(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_efd3(__args: *mut HashKey_Hash_LoadFloat64_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_LoadFloat64_ptr_1_0::container_internal_call_usize_const_cba3d(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_81ce(__args: *mut HashKey_Hash_LoadGlobal_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_LoadGlobal_ptr_1_0::container_internal_call_usize_const_9a8b3(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_aec0(__args: *mut HashKey_Hash_d3ea, __args_2: usize) -> usize {
    HashKey_Hash_d3ea::container_internal_call_usize_const_0ac30(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_602f(__args: *mut HashKey_Hash_LoadInt32_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_LoadInt32_ptr_1_0::container_internal_call_usize_const_229ac(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9d23(__args: *mut HashKey_Hash_58f8, __args_2: usize) -> usize {
    HashKey_Hash_58f8::container_internal_call_usize_const_c3ccc(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b524(__args: *mut HashKey_Hash_496f, __args_2: usize) -> usize {
    HashKey_Hash_496f::container_internal_call_usize_const_0a2db(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ad23(__args: *mut HashKey_Hash_LoadNamedGeneric_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_LoadNamedGeneric_ptr_1_0::container_internal_call_usize_const_d6190(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_1fc1(__args: *mut HashKey_Hash_05a1, __args_2: usize) -> usize {
    HashKey_Hash_05a1::container_internal_call_usize_const_6ee36(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6968(__args: *mut HashKey_Hash_f6d3, __args_2: usize) -> usize {
    HashKey_Hash_f6d3::container_internal_call_usize_const_00d6e(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_fae8(
    __args: *mut container_internal_HashKey_Hash_LoadTaggedField_ptr_1_0_1c3a4,
    __args_2: usize,
) -> usize {
    container_internal_HashKey_Hash_LoadTaggedField_ptr_1_0_1c3a4::container_internal_call_usize_const_284b3(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_0f3e(__args: *mut HashKey_Hash_ff29, __args_2: usize) -> usize {
    HashKey_Hash_ff29::container_internal_call_usize_const_d5c4c(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_8696(__args: *mut HashKey_Hash_f44b, __args_2: usize) -> usize {
    HashKey_Hash_f44b::container_internal_call_usize_const_e6382(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2953(__args: *mut HashKey_Hash_09ae, __args_2: usize) -> usize {
    HashKey_Hash_09ae::container_internal_call_usize_const_9c40a(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_5b05(__args: *mut HashKey_Hash_75d3, __args_2: usize) -> usize {
    HashKey_Hash_75d3::container_internal_call_usize_const_74ee6(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2f15(__args: *mut HashKey_Hash_9b15, __args_2: usize) -> usize {
    HashKey_Hash_9b15::container_internal_call_usize_const_bba4a(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f5a6(__args: *mut HashKey_Hash_LogicalNot_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_LogicalNot_ptr_1_0::container_internal_call_usize_const_1658e(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9a74(__args: *mut HashKey_Hash_7e5d, __args_2: usize) -> usize {
    HashKey_Hash_7e5d::container_internal_call_usize_const_d9b6f(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_feec(__args: *mut HashKey_Hash_MapPrototypeGet_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_MapPrototypeGet_ptr_1_0::container_internal_call_usize_const_83f2c(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_a36f(__args: *mut HashKey_Hash_d7d3, __args_2: usize) -> usize {
    HashKey_Hash_d7d3::container_internal_call_usize_const_f3294(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_bbe0(__args: *mut HashKey_Hash_8f59, __args_2: usize) -> usize {
    HashKey_Hash_8f59::container_internal_call_usize_const_90afa(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_85fc(__args: *mut HashKey_Hash_MigrateMapIfNeeded_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_MigrateMapIfNeeded_ptr_1_0::container_internal_call_usize_const_91788(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_808e(__args: *mut HashKey_Hash_NewConsString_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_NewConsString_ptr_1_0::container_internal_call_usize_const_2de67(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e299(__args: *mut HashKey_Hash_NumberToString_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_NumberToString_ptr_1_0::container_internal_call_usize_const_7e819(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7f9d(__args: *mut HashKey_Hash_ObjectIsArray_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ObjectIsArray_ptr_1_0::container_internal_call_usize_const_c5dbc(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7bf5(__args: *mut HashKey_Hash_ProcessWasmArgument_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ProcessWasmArgument_ptr_1_0::container_internal_call_usize_const_e10e6(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_465d(__args: *mut HashKey_Hash_876d, __args_2: usize) -> usize {
    HashKey_Hash_876d::container_internal_call_usize_const_463e4(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7f80(__args: *mut HashKey_Hash_75e8, __args_2: usize) -> usize {
    HashKey_Hash_75e8::container_internal_call_usize_const_4353f(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_04a1(__args: *mut HashKey_Hash_RegisterInput_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_RegisterInput_ptr_1_0::container_internal_call_usize_const_adad6(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_8ed7(__args: *mut HashKey_Hash_RestLength_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_RestLength_ptr_1_0::container_internal_call_usize_const_b3a7b(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ba61(__args: *mut HashKey_Hash_Retain_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Retain_ptr_1_0::container_internal_call_usize_const_33a5e(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_75c0(__args: *mut HashKey_Hash_Return_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Return_ptr_1_0::container_internal_call_usize_const_be36c(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_1c1a(__args: *mut HashKey_Hash_ReturnedValue_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ReturnedValue_ptr_1_0::container_internal_call_usize_const_aebf6(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d6da(__args: *mut HashKey_Hash_RootConstant_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_RootConstant_ptr_1_0::container_internal_call_usize_const_d0a8b(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4eda(__args: *mut HashKey_Hash_65c4, __args_2: usize) -> usize {
    HashKey_Hash_65c4::container_internal_call_usize_const_6b83a(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7315(__args: *mut HashKey_Hash_SetKeyedGeneric_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_SetKeyedGeneric_ptr_1_0::container_internal_call_usize_const_3edb2(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c050(__args: *mut HashKey_Hash_SetNamedGeneric_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_SetNamedGeneric_ptr_1_0::container_internal_call_usize_const_ccf66(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_759d(__args: *mut HashKey_Hash_SetPendingMessage_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_SetPendingMessage_ptr_1_0::container_internal_call_usize_const_d8933(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2d30(__args: *mut HashKey_Hash_SetPrototypeHas_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_SetPrototypeHas_ptr_1_0::container_internal_call_usize_const_f7419(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_389f(__args: *mut HashKey_Hash_SmiConstant_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_SmiConstant_ptr_1_0::container_internal_call_usize_const_54d8f(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_0b52(__args: *mut HashKey_Hash_SmiToString_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_SmiToString_ptr_1_0::container_internal_call_usize_const_da078(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_0f88(__args: *mut HashKey_Hash_a9dc, __args_2: usize) -> usize {
    HashKey_Hash_a9dc::container_internal_call_usize_const_12828(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7966(__args: *mut HashKey_Hash_11e3, __args_2: usize) -> usize {
    HashKey_Hash_11e3::container_internal_call_usize_const_d3861(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_5ec6(__args: *mut HashKey_Hash_f7d6, __args_2: usize) -> usize {
    HashKey_Hash_f7d6::container_internal_call_usize_const_22ad4(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_482c(__args: *mut HashKey_Hash_b218, __args_2: usize) -> usize {
    HashKey_Hash_b218::container_internal_call_usize_const_27cc2(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3c43(__args: *mut HashKey_Hash_77ee, __args_2: usize) -> usize {
    HashKey_Hash_77ee::container_internal_call_usize_const_ae120(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_33fc(__args: *mut HashKey_Hash_ab4e, __args_2: usize) -> usize {
    HashKey_Hash_ab4e::container_internal_call_usize_const_2332b(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_04db(__args: *mut HashKey_Hash_789b, __args_2: usize) -> usize {
    HashKey_Hash_789b::container_internal_call_usize_const_87137(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_19d5(__args: *mut HashKey_Hash_9445, __args_2: usize) -> usize {
    HashKey_Hash_9445::container_internal_call_usize_const_1236d(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_821d(__args: *mut HashKey_Hash_6a3e, __args_2: usize) -> usize {
    HashKey_Hash_6a3e::container_internal_call_usize_const_11fd5(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_95c1(__args: *mut HashKey_Hash_StoreFloat64_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_StoreFloat64_ptr_1_0::container_internal_call_usize_const_bb153(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6516(__args: *mut HashKey_Hash_c6c4, __args_2: usize) -> usize {
    HashKey_Hash_c6c4::container_internal_call_usize_const_82f86(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_fa01(__args: *mut HashKey_Hash_StoreGlobal_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_StoreGlobal_ptr_1_0::container_internal_call_usize_const_1e4ed(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_8dbe(__args: *mut HashKey_Hash_9ab0, __args_2: usize) -> usize {
    HashKey_Hash_9ab0::container_internal_call_usize_const_1d390(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_73f7(__args: *mut HashKey_Hash_StoreInt32_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_StoreInt32_ptr_1_0::container_internal_call_usize_const_b655d(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_714a(__args: *mut HashKey_Hash_a94a, __args_2: usize) -> usize {
    HashKey_Hash_a94a::container_internal_call_usize_const_a8d1f(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b4a7(__args: *mut HashKey_Hash_8440, __args_2: usize) -> usize {
    HashKey_Hash_8440::container_internal_call_usize_const_96c37(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_a2ce(__args: *mut HashKey_Hash_1bc7, __args_2: usize) -> usize {
    HashKey_Hash_1bc7::container_internal_call_usize_const_14a89(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3531(__args: *mut HashKey_Hash_1367, __args_2: usize) -> usize {
    HashKey_Hash_1367::container_internal_call_usize_const_3da58(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4f17(__args: *mut HashKey_Hash_StoreMap_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_StoreMap_ptr_1_0::container_internal_call_usize_const_a2d2c(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d20e(__args: *mut HashKey_Hash_StoreSmiContextCell_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_StoreSmiContextCell_ptr_1_0::container_internal_call_usize_const_46bf5(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9347(__args: *mut HashKey_Hash_1817, __args_2: usize) -> usize {
    HashKey_Hash_1817::container_internal_call_usize_const_11cdf(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6d3d(__args: *mut HashKey_Hash_88ad, __args_2: usize) -> usize {
    HashKey_Hash_88ad::container_internal_call_usize_const_a7204(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7210(__args: *mut HashKey_Hash_e4ff, __args_2: usize) -> usize {
    HashKey_Hash_e4ff::container_internal_call_usize_const_b4757(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6139(__args: *mut HashKey_Hash_StringAt_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_StringAt_ptr_1_0::container_internal_call_usize_const_90e74(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_47eb(__args: *mut HashKey_Hash_StringConcat_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_StringConcat_ptr_1_0::container_internal_call_usize_const_4bc24(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9d78(__args: *mut HashKey_Hash_StringEqual_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_StringEqual_ptr_1_0::container_internal_call_usize_const_05b9a(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b400(__args: *mut HashKey_Hash_StringIndexOf_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_StringIndexOf_ptr_1_0::container_internal_call_usize_const_ec246(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_cbdd(__args: *mut HashKey_Hash_StringLength_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_StringLength_ptr_1_0::container_internal_call_usize_const_48d60(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_882d(__args: *mut HashKey_Hash_a507, __args_2: usize) -> usize {
    HashKey_Hash_a507::container_internal_call_usize_const_781b1(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2fa3(__args: *mut HashKey_Hash_StringSlice_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_StringSlice_ptr_1_0::container_internal_call_usize_const_371f4(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_65af(__args: *mut HashKey_Hash_StringSubstring_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_StringSubstring_ptr_1_0::container_internal_call_usize_const_1e028(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_168b(__args: *mut HashKey_Hash_Switch_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Switch_ptr_1_0::container_internal_call_usize_const_84993(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ecdd(__args: *mut HashKey_Hash_901d, __args_2: usize) -> usize {
    HashKey_Hash_901d::container_internal_call_usize_const_cb837(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_0af7(__args: *mut HashKey_Hash_TaggedEqual_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_TaggedEqual_ptr_1_0::container_internal_call_usize_const_58a4a(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_10b0(__args: *mut HashKey_Hash_TaggedIndexConstant_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_TaggedIndexConstant_ptr_1_0::container_internal_call_usize_const_efc36(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_18d7(__args: *mut HashKey_Hash_TaggedNotEqual_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_TaggedNotEqual_ptr_1_0::container_internal_call_usize_const_d8e77(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3723(__args: *mut HashKey_Hash_TestInstanceOf_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_TestInstanceOf_ptr_1_0::container_internal_call_usize_const_2f477(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b51c(__args: *mut HashKey_Hash_TestTypeOf_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_TestTypeOf_ptr_1_0::container_internal_call_usize_const_32745(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e833(__args: *mut HashKey_Hash_TestUndetectable_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_TestUndetectable_ptr_1_0::container_internal_call_usize_const_a2e42(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_5e96(__args: *mut HashKey_Hash_Throw_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Throw_ptr_1_0::container_internal_call_usize_const_48314(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_37b0(__args: *mut HashKey_Hash_ThrowIfNotCallable_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ThrowIfNotCallable_ptr_1_0::container_internal_call_usize_const_afc58(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_990d(__args: *mut HashKey_Hash_bfcc, __args_2: usize) -> usize {
    HashKey_Hash_bfcc::container_internal_call_usize_const_12cdf(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3111(__args: *mut HashKey_Hash_c3d4, __args_2: usize) -> usize {
    HashKey_Hash_c3d4::container_internal_call_usize_const_1de31(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2d0e(__args: *mut HashKey_Hash_7a0e, __args_2: usize) -> usize {
    HashKey_Hash_7a0e::container_internal_call_usize_const_4c1b2(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3866(__args: *mut HashKey_Hash_f4e9, __args_2: usize) -> usize {
    HashKey_Hash_f4e9::container_internal_call_usize_const_c4e84(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4d99(__args: *mut HashKey_Hash_ToBoolean_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ToBoolean_ptr_1_0::container_internal_call_usize_const_d44d0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6983(__args: *mut HashKey_Hash_ToBooleanLogicalNot_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ToBooleanLogicalNot_ptr_1_0::container_internal_call_usize_const_4474b(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_73bc(__args: *mut HashKey_Hash_ToName_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ToName_ptr_1_0::container_internal_call_usize_const_841ad(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3f4a(__args: *mut HashKey_Hash_ToNumberOrNumeric_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ToNumberOrNumeric_ptr_1_0::container_internal_call_usize_const_89cf2(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_73cd(__args: *mut HashKey_Hash_ToObject_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ToObject_ptr_1_0::container_internal_call_usize_const_b7837(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_0781(__args: *mut HashKey_Hash_ToString_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ToString_ptr_1_0::container_internal_call_usize_const_2f041(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6c51(__args: *mut HashKey_Hash_e137, __args_2: usize) -> usize {
    HashKey_Hash_e137::container_internal_call_usize_const_bc820(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4dd7(__args: *mut HashKey_Hash_0ef8, __args_2: usize) -> usize {
    HashKey_Hash_0ef8::container_internal_call_usize_const_c91da(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_8aa2(__args: *mut HashKey_Hash_4afa, __args_2: usize) -> usize {
    HashKey_Hash_4afa::container_internal_call_usize_const_d6c7b(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4c4c(__args: *mut HashKey_Hash_Trap_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Trap_ptr_1_0::container_internal_call_usize_const_78a25(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2d14(__args: *mut HashKey_Hash_6f2c, __args_2: usize) -> usize {
    HashKey_Hash_6f2c::container_internal_call_usize_const_e95e1(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c1ab(__args: *mut HashKey_Hash_8377, __args_2: usize) -> usize {
    HashKey_Hash_8377::container_internal_call_usize_const_e5ca4(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e719(__args: *mut HashKey_Hash_79b9, __args_2: usize) -> usize {
    HashKey_Hash_79b9::container_internal_call_usize_const_e5195(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_39cd(__args: *mut HashKey_Hash_3710, __args_2: usize) -> usize {
    HashKey_Hash_3710::container_internal_call_usize_const_183d0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_439c(__args: *mut HashKey_Hash_30c5, __args_2: usize) -> usize {
    HashKey_Hash_30c5::container_internal_call_usize_const_04213(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f8cb(__args: *mut HashKey_Hash_c041, __args_2: usize) -> usize {
    HashKey_Hash_c041::container_internal_call_usize_const_33c23(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_917a(__args: *mut HashKey_Hash_e533, __args_2: usize) -> usize {
    HashKey_Hash_e533::container_internal_call_usize_const_026bd(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c25f(__args: *mut HashKey_Hash_e8bf, __args_2: usize) -> usize {
    HashKey_Hash_e8bf::container_internal_call_usize_const_9e75f(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_630b(__args: *mut HashKey_Hash_ef65, __args_2: usize) -> usize {
    HashKey_Hash_ef65::container_internal_call_usize_const_97afd(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4c13(__args: *mut HashKey_Hash_TrustedConstant_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_TrustedConstant_ptr_1_0::container_internal_call_usize_const_db377(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6a2d(__args: *mut HashKey_Hash_43ad, __args_2: usize) -> usize {
    HashKey_Hash_43ad::container_internal_call_usize_const_9fdfd(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_af8b(__args: *mut HashKey_Hash_Uint32Constant_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Uint32Constant_ptr_1_0::container_internal_call_usize_const_57069(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c122(__args: *mut HashKey_Hash_Uint32ToNumber_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Uint32ToNumber_ptr_1_0::container_internal_call_usize_const_0f66c(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_8bde(__args: *mut HashKey_Hash_db35, __args_2: usize) -> usize {
    HashKey_Hash_db35::container_internal_call_usize_const_90c5a(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4953(__args: *mut HashKey_Hash_8a1e, __args_2: usize) -> usize {
    HashKey_Hash_8a1e::container_internal_call_usize_const_97f4d(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c35d(__args: *mut HashKey_Hash_d6f9, __args_2: usize) -> usize {
    HashKey_Hash_d6f9::container_internal_call_usize_const_e1fc8(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_8be5(__args: *mut HashKey_Hash_1082, __args_2: usize) -> usize {
    HashKey_Hash_1082::container_internal_call_usize_const_e6860(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7010(__args: *mut HashKey_Hash_455f, __args_2: usize) -> usize {
    HashKey_Hash_455f::container_internal_call_usize_const_bf3c6(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9a55(__args: *mut HashKey_Hash_UnsafeInt32ToUint32_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_UnsafeInt32ToUint32_ptr_1_0::container_internal_call_usize_const_e01c2(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ae9a(__args: *mut HashKey_Hash_10c6, __args_2: usize) -> usize {
    HashKey_Hash_10c6::container_internal_call_usize_const_7c20d(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_5a67(__args: *mut HashKey_Hash_6b5d, __args_2: usize) -> usize {
    HashKey_Hash_6b5d::container_internal_call_usize_const_4e578(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e6ad(__args: *mut HashKey_Hash_413b, __args_2: usize) -> usize {
    HashKey_Hash_413b::container_internal_call_usize_const_b7f4c(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7e26(__args: *mut HashKey_Hash_UnsafeSmiTagFloat64_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_UnsafeSmiTagFloat64_ptr_1_0::container_internal_call_usize_const_d4f63(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f2a2(__args: *mut HashKey_Hash_1650, __args_2: usize) -> usize {
    HashKey_Hash_1650::container_internal_call_usize_const_1d35f(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6277(__args: *mut HashKey_Hash_UnsafeSmiTagInt32_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_UnsafeSmiTagInt32_ptr_1_0::container_internal_call_usize_const_3cc3c(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_bfb7(__args: *mut HashKey_Hash_UnsafeSmiTagIntPtr_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_UnsafeSmiTagIntPtr_ptr_1_0::container_internal_call_usize_const_2c916(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_564e(__args: *mut HashKey_Hash_UnsafeSmiTagUint32_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_UnsafeSmiTagUint32_ptr_1_0::container_internal_call_usize_const_96749(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c182(__args: *mut HashKey_Hash_UnsafeSmiUntag_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_UnsafeSmiUntag_ptr_1_0::container_internal_call_usize_const_fb79d(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ccd5(__args: *mut HashKey_Hash_UnwrapStringWrapper_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_UnwrapStringWrapper_ptr_1_0::container_internal_call_usize_const_bcba8(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_174c(__args: *mut HashKey_Hash_UpdateJSArrayLength_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_UpdateJSArrayLength_ptr_1_0::container_internal_call_usize_const_009c2(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_db3b(__args: *mut HashKey_Hash_WeakMapPrototypeGet_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_WeakMapPrototypeGet_ptr_1_0::container_internal_call_usize_const_cdb43(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9fe7(__args: *mut HashKey_StringHash_string_view_1_0, __args_2: usize) -> usize {
    HashKey_StringHash_string_view_1_0::container_internal_call_usize_const_99225(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b78a(__args: *mut HashKey_Hash_i32_i32_1_0, __args_2: usize) -> usize {
    HashKey_Hash_i32_i32_1_0::container_internal_call_usize_const_fdd43(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d08f(__args: *mut HashKey_d41a, __args_2: usize) -> usize {
    HashKey_d41a::container_internal_call_usize_const_88d65(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_16b8(__args: *mut HashKey_Hash_u32_u32_1_0, __args_2: usize) -> usize {
    HashKey_Hash_u32_u32_1_0::container_internal_call_usize_const_01031(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ed24(__args: *mut HashKey_Hash_usize_usize_1_0, __args_2: usize) -> usize {
    HashKey_Hash_usize_usize_1_0::container_internal_call_usize_const_56c36(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7f85(__args: *mut HashKey_96a3, __args_2: usize) -> usize {
    HashKey_96a3::container_internal_call_usize_const_fa5da(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_aff3(__args: *mut HashKey_Hash_BlockIndex_BlockIndex_1_0, __args_2: usize) -> usize {
    HashKey_Hash_BlockIndex_BlockIndex_1_0::container_internal_call_usize_const_51198(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_adf8(__args: *mut HashKey_d413, __args_2: usize) -> usize {
    HashKey_d413::container_internal_call_usize_const_0a8a9(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f082(__args: *mut HashKey_Hash_OpIndex_OpIndex_1_0, __args_2: usize) -> usize {
    HashKey_Hash_OpIndex_OpIndex_1_0::container_internal_call_usize_const_5d080(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_be4b(__args: *mut HashKey_Hash_ObjectField_ObjectField_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ObjectField_ObjectField_1_0::container_internal_call_usize_const_e60af(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c408(__args: *mut HashKey_8aa7, __args_2: usize) -> usize {
    HashKey_8aa7::container_internal_call_usize_const_1787f(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ce46(__args: *mut HashKey_e0ec, __args_2: usize) -> usize {
    HashKey_e0ec::container_internal_call_usize_const_667a0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_5b11(__args: *mut HashKey_Hasher_Tagged_HeapObject_0_8, __args_2: usize) -> usize {
    HashKey_Hasher_Tagged_HeapObject_0_8::container_internal_call_usize_const_c4cfd(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_member_ref_3664(
    __args: *mut rt::MemberFn,
    __args_2: *const TypeCanonicalizer_CanonicalEquality,
    __args_3: *const TypeCanonicalizer_CanonicalType,
    __args_4: *const TypeCanonicalizer_CanonicalType,
) -> bool {
    (*__args).get::<unsafe fn(
        *const TypeCanonicalizer_CanonicalEquality,
        *const TypeCanonicalizer_CanonicalType,
        *const TypeCanonicalizer_CanonicalType,
    ) -> bool, _>(__args_2)(
        (*__args).adjust(__args_2 as *mut TypeCanonicalizer_CanonicalEquality), __args_3, __args_4
    )
}

#[inline]
pub unsafe fn __invoke_member_ref_4b5d(
    __args: *mut rt::MemberFn,
    __args_2: *const TypeCanonicalizer_CanonicalEquality,
    __args_3: CanonicalValueType,
    __args_4: CanonicalValueType,
) -> bool {
    (*__args).get::<unsafe fn(*const TypeCanonicalizer_CanonicalEquality, u32, u32) -> bool, _>(__args_2)(
        (*__args).adjust(__args_2 as *mut TypeCanonicalizer_CanonicalEquality),
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_1218f(__args: *const Isolate_RetryCustomAllocate_Lambda) -> bool {
    Isolate_RetryCustomAllocate_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_0e198(
    __args: *const WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_675,
    __args_2: usize,
    __args_3: i32,
) {
    WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_675::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_a1542(
    __args: *const WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_695,
    __args_2: usize,
    __args_3: i32,
) {
    WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_695::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_effa4(
    __args: *const ObjectAllocator_OutOfLineAllocateImpl_Lambda_184,
) -> *mut rt::c_void {
    ObjectAllocator_OutOfLineAllocateImpl_Lambda_184::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_4bea7(
    __args: *const ObjectAllocator_OutOfLineAllocateImpl_Lambda_221,
) -> bool {
    ObjectAllocator_OutOfLineAllocateImpl_Lambda_221::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_65541(
    __args: *const HeapAllocator_AllocateRawSlowPath_Lambda,
) -> bool {
    HeapAllocator_AllocateRawSlowPath_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_70e26(__args: *const Heap_CollectGarbageWithRetry_Lambda) -> bool {
    Heap_CollectGarbageWithRetry_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_8cdc3(
    __args: *const Heap_AllocateExternalBackingStore_Lambda,
) -> *mut rt::c_void {
    Heap_AllocateExternalBackingStore_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_16e41(
    __args: *const MaglevGraphBuilder_TryReduceReflectGet_Lambda_10595,
    __args_2: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    MaglevGraphBuilder_TryReduceReflectGet_Lambda_10595::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_a5267(
    __args: *const MaglevGraphBuilder_TryReduceReflectGet_Lambda_10598,
) -> ReduceResult {
    MaglevGraphBuilder_TryReduceReflectGet_Lambda_10598::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_3f290(
    __args: *const MaglevGraphBuilder_TryReduceReflectGet_Lambda_10611,
) -> ReduceResult {
    MaglevGraphBuilder_TryReduceReflectGet_Lambda_10611::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_81426(
    __args: *const MaglevGraphBuilder_TryReduceReflectHas_Lambda_10628,
    __args_2: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    MaglevGraphBuilder_TryReduceReflectHas_Lambda_10628::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_a671a(
    __args: *const MaglevGraphBuilder_TryReduceReflectHas_Lambda_10631,
) -> ReduceResult {
    MaglevGraphBuilder_TryReduceReflectHas_Lambda_10631::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_52ba8(
    __args: *const MaglevGraphBuilder_TryReduceReflectHas_Lambda_10635,
) -> ReduceResult {
    MaglevGraphBuilder_TryReduceReflectHas_Lambda_10635::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_32d09(
    __args: *const MaglevGraphBuilder_BuildCallKnownJSFunction_Lambda_11115,
    __args_2: i32,
) -> ReduceResult {
    MaglevGraphBuilder_BuildCallKnownJSFunction_Lambda_11115::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_a8254(
    __args: *const MaglevGraphBuilder_BuildCallKnownJSFunction_Lambda_11137,
    __args_2: i32,
) -> ReduceResult {
    MaglevGraphBuilder_BuildCallKnownJSFunction_Lambda_11137::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_89ea3(
    __args: *const MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11233,
    __args_2: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11233::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_c45a3(
    __args: *const MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11238,
) -> ReduceResult {
    MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11238::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_1d89c(
    __args: *const MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11242,
) -> ReduceResult {
    MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11242::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_a5d9c(
    __args: *const MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11479,
) -> ReduceResult {
    MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11479::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_f6b6d(
    __args: *const MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11487,
) -> ReduceResult {
    MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11487::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_67e21(
    __args: *const MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11496,
    __args_2: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    MaglevGraphBuilder_TryReduceFunctionPrototypeApplyCallWithReceiver_Lambda_11496::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_32343(
    __args: *const MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12952,
    __args_2: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12952::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_8e84d(
    __args: *const MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12957,
) -> ReduceResult {
    MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12957::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_5d00e(
    __args: *const MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12964,
) -> ReduceResult {
    MaglevGraphBuilder_TryReduceConstructArrayConstructor_Lambda_12964::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_f763a(
    __args: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_15920,
) -> ReduceResult {
    MaglevGraphBuilder_TryReduceGetIterator_Lambda_15920::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_eac62(
    __args: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_15926,
) -> ReduceResult {
    MaglevGraphBuilder_TryReduceGetIterator_Lambda_15926::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_d5aa2(
    __args: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_15929,
) -> ReduceResult {
    MaglevGraphBuilder_TryReduceGetIterator_Lambda_15929::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_11e10(
    __args: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_call_Lambda_15953,
    __args_2: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    MaglevGraphBuilder_TryReduceGetIterator_Lambda_call_Lambda_15953::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_55b6a(
    __args: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_call_Lambda_15956,
) -> ReduceResult {
    MaglevGraphBuilder_TryReduceGetIterator_Lambda_call_Lambda_15956::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_e0a9c(
    __args: *const MaglevGraphBuilder_TryReduceGetIterator_Lambda_15960,
    __args_2: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    MaglevGraphBuilder_TryReduceGetIterator_Lambda_15960::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_d9cd4(
    __args: *const maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_2d407,
    __args_2: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_2d407::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_8dd63(
    __args: *const maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_edef0,
) -> ReduceResult {
    maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_edef0::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_90718(
    __args: *const maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_d8846,
) -> ReduceResult {
    maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_d8846::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_d864d(
    __args: *const maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_f07b9,
    __args_2: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_f07b9::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_2609d(
    __args: *const maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_45e06,
) -> ReduceResult {
    maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_45e06::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_22cb0(
    __args: *const maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_b30ee,
) -> ReduceResult {
    maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_b30ee::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_bcbf5(
    __args: *const MaglevGraphBuilder_TryBuildNewConsString_Lambda_1950,
    __args_2: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    MaglevGraphBuilder_TryBuildNewConsString_Lambda_1950::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_44c03(
    __args: *const MaglevGraphBuilder_TryBuildNewConsString_Lambda_1955,
) -> *mut ValueNode {
    MaglevGraphBuilder_TryBuildNewConsString_Lambda_1955::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_7e8e2(
    __args: *const MaglevGraphBuilder_TryBuildNewConsString_Lambda_1956,
) -> ReduceResult {
    MaglevGraphBuilder_TryBuildNewConsString_Lambda_1956::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_f8556(
    __args: *const MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1958,
    __args_2: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1958::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_cbd4b(
    __args: *const maglev_MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1964_23bda,
) -> *mut ValueNode {
    maglev_MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1964_23bda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_c02e9(
    __args: *const maglev_MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1964_59f3d,
) -> ReduceResult {
    maglev_MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1964_59f3d::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_48b9f(
    __args: *const MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3169,
    __args_2: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3169::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_cf6d2(
    __args: *const MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3172,
) -> *mut ValueNode {
    MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3172::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_638fc(
    __args: *const MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3176,
) -> *mut ValueNode {
    MaglevGraphBuilder_TryReduceTypeOf_Lambda_Lambda_3176::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_c25e9(
    __args: *const MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4926,
) -> ReduceResult {
    MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4926::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_5d039(
    __args: *const MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4938,
    __args_2: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4938::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_88ff0(
    __args: *const MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4942,
) -> *mut RootConstant {
    MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4942::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_9267a(
    __args: *const MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5167,
) -> ReduceResult {
    MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5167::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_88ae4(
    __args: *const MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5189,
    __args_2: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5189::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b3774(
    __args: *const MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5194,
) -> *mut RootConstant {
    MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5194::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_975db(
    __args: *const MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5284,
) -> ReduceResult {
    MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5284::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_36464(
    __args: *const MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5333,
    __args_2: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5333::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e9415(
    __args: *const MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5337,
) -> *mut RootConstant {
    MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5337::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_f9d78(
    __args: *const MaglevGraphBuilder_VisitSetPrivateField_Lambda,
) -> ReduceResult {
    MaglevGraphBuilder_VisitSetPrivateField_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_df3d0(
    __args: *const MaglevGraphBuilder_VisitSetKeyedProperty_Lambda,
) -> ReduceResult {
    MaglevGraphBuilder_VisitSetKeyedProperty_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_32083(
    __args: *const MaglevGraphBuilder_VisitDefineKeyedOwnProperty_Lambda,
) -> ReduceResult {
    MaglevGraphBuilder_VisitDefineKeyedOwnProperty_Lambda::call(__args)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_1dc0(
    ret: *mut MaglevReducer_LazyDeoptFrameScope<MaglevGraphBuilder, Subgraph_MaglevGraphBuilder>,
    __args: *const MaglevGraphBuilder_TryReduceArrayForEach_Lambda_7844,
    __args_2: JSFunctionRef,
    __args_3: *mut ValueNode,
    __args_4: *mut ValueNode,
    __args_5: *mut ValueNode,
    __args_6: *mut ValueNode,
    __args_7: *mut ValueNode,
    __args_8: *mut ValueNode,
) {
    MaglevGraphBuilder_TryReduceArrayForEach_Lambda_7844::call(
        ret, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_c839(
    ret: *mut MaglevReducer_EagerDeoptFrameScope<MaglevGraphBuilder, Subgraph_MaglevGraphBuilder>,
    __args: *const MaglevGraphBuilder_TryReduceArrayForEach_Lambda_7855,
    __args_2: JSFunctionRef,
    __args_3: *mut ValueNode,
    __args_4: *mut ValueNode,
    __args_5: *mut ValueNode,
    __args_6: *mut ValueNode,
    __args_7: *mut ValueNode,
    __args_8: *mut ValueNode,
) {
    MaglevGraphBuilder_TryReduceArrayForEach_Lambda_7855::call(
        ret, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ValueNode_ptr_Lambda_ref_ValueNode_ptr_ref_88_1f4ca(
    __args: *const MaglevGraphBuilder_TryReduceArrayMap_Lambda_7908,
    __args_2: *mut ValueNode,
) -> ReduceResult {
    MaglevGraphBuilder_TryReduceArrayMap_Lambda_7908::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_d3d3(
    __args: *const MaglevGraphBuilder_TryReduceArrayMap_Lambda_7922,
    __args_2: *mut ValueNode,
    __args_3: *mut ValueNode,
) -> ReduceResult {
    MaglevGraphBuilder_TryReduceArrayMap_Lambda_7922::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_359e(
    ret: *mut MaglevReducer_LazyDeoptFrameScope<MaglevGraphBuilder, Subgraph_MaglevGraphBuilder>,
    __args: *const MaglevGraphBuilder_TryReduceArrayMap_Lambda_7929,
    __args_2: JSFunctionRef,
    __args_3: *mut ValueNode,
    __args_4: *mut ValueNode,
    __args_5: *mut ValueNode,
    __args_6: *mut ValueNode,
    __args_7: *mut ValueNode,
    __args_8: *mut ValueNode,
) {
    MaglevGraphBuilder_TryReduceArrayMap_Lambda_7929::call(
        ret, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_d06a(
    ret: *mut MaglevReducer_EagerDeoptFrameScope<MaglevGraphBuilder, Subgraph_MaglevGraphBuilder>,
    __args: *const MaglevGraphBuilder_TryReduceArrayMap_Lambda_7943,
    __args_2: JSFunctionRef,
    __args_3: *mut ValueNode,
    __args_4: *mut ValueNode,
    __args_5: *mut ValueNode,
    __args_6: *mut ValueNode,
    __args_7: *mut ValueNode,
    __args_8: *mut ValueNode,
) {
    MaglevGraphBuilder_TryReduceArrayMap_Lambda_7943::call(
        ret, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_9736(
    __args: *const MaglevGraphBuilder_TryReduceCollectionIteratorPrototypeNext_Lambda,
    __args_2: *mut ValueNode,
    __args_3: *mut ValueNode,
) -> ReduceResult {
    MaglevGraphBuilder_TryReduceCollectionIteratorPrototypeNext_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_d8e60(
    __args: *const MaglevGraphOptimizer_VisitCall_Lambda_1724,
    __args_2: i32,
) -> ReduceResult {
    MaglevGraphOptimizer_VisitCall_Lambda_1724::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ValueNode_ptr_Lambda_ref_ValueNode_ptr_ref_88_e72d3(
    __args: *const MaglevLoopPeeler_RemovePeeledBodyValuesFromBackedgeKNAs_Lambda,
    __args_2: *mut ValueNode,
) -> bool {
    MaglevLoopPeeler_RemovePeeledBodyValuesFromBackedgeKNAs_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_5d782(
    __args: *const maglev_MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_ca113<
        MaglevGraphOptimizer,
        Subgraph_MaglevGraphOptimizer,
    >,
) -> ReduceResult {
    maglev_MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_ca113::<
        MaglevGraphOptimizer,
        Subgraph_MaglevGraphOptimizer,
    >::maglev_call_const_a3231(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_6d030(
    __args: *const maglev_MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_ca113<
        MaglevGraphBuilder,
        Subgraph_MaglevGraphBuilder,
    >,
) -> ReduceResult {
    maglev_MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_ca113::<
        MaglevGraphBuilder,
        Subgraph_MaglevGraphBuilder,
    >::maglev_call_const_329cd(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_59a60(
    __args: *const MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1329<
        MaglevGraphBuilder,
        Subgraph_MaglevGraphBuilder,
    >,
) -> ReduceResult {
    MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1329::<MaglevGraphBuilder, Subgraph_MaglevGraphBuilder>::maglev_call_const_c109e(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_f05bc(
    __args: *const MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1329<
        MaglevGraphOptimizer,
        Subgraph_MaglevGraphOptimizer,
    >,
) -> ReduceResult {
    MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1329::<MaglevGraphOptimizer, Subgraph_MaglevGraphOptimizer>::maglev_call_const_d2ef6(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e2818(
    __args: *const MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1335<
        MaglevGraphOptimizer,
        Subgraph_MaglevGraphOptimizer,
    >,
) -> ReduceResult {
    MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1335::<
        MaglevGraphOptimizer,
        Subgraph_MaglevGraphOptimizer,
    >::maglev_call_const_45f24(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_49dd0(
    __args: *const MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1335<
        MaglevGraphBuilder,
        Subgraph_MaglevGraphBuilder,
    >,
) -> ReduceResult {
    MaglevReducer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1335::<
        MaglevGraphBuilder,
        Subgraph_MaglevGraphBuilder,
    >::maglev_call_const_6e2a9(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_6a815(
    __args: *const MaglevReducer_BuildInt32Sign_Lambda_4528<MaglevGraphOptimizer, Subgraph_MaglevGraphOptimizer>,
) -> ReduceResult {
    MaglevReducer_BuildInt32Sign_Lambda_4528::<MaglevGraphOptimizer, Subgraph_MaglevGraphOptimizer>::maglev_call_const_20ea3(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_09f26(
    __args: *const MaglevReducer_BuildInt32Sign_Lambda_4528<MaglevGraphBuilder, Subgraph_MaglevGraphBuilder>,
) -> ReduceResult {
    MaglevReducer_BuildInt32Sign_Lambda_4528::<MaglevGraphBuilder, Subgraph_MaglevGraphBuilder>::maglev_call_const_b12aa(
        __args,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_5d534(
    __args: *const MaglevReducer_BuildFloat64Sign_Lambda_4547<MaglevGraphOptimizer, Subgraph_MaglevGraphOptimizer>,
) -> ReduceResult {
    MaglevReducer_BuildFloat64Sign_Lambda_4547::<MaglevGraphOptimizer, Subgraph_MaglevGraphOptimizer>::maglev_call_const_6c6f6(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_63c33(
    __args: *const MaglevReducer_BuildFloat64Sign_Lambda_4547<MaglevGraphBuilder, Subgraph_MaglevGraphBuilder>,
) -> ReduceResult {
    MaglevReducer_BuildFloat64Sign_Lambda_4547::<MaglevGraphBuilder, Subgraph_MaglevGraphBuilder>::maglev_call_const_c1637(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b8fe7(
    __args: *const MaglevReducer_TryReduceStringPrototypeCharAt_Lambda_6767<
        MaglevGraphBuilder,
        Subgraph_MaglevGraphBuilder,
    >,
) -> ReduceResult {
    MaglevReducer_TryReduceStringPrototypeCharAt_Lambda_6767::<MaglevGraphBuilder, Subgraph_MaglevGraphBuilder>::maglev_call_const_f2170(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_1d815(
    __args: *const MaglevReducer_TryReduceStringPrototypeCharAt_Lambda_6767<
        MaglevGraphOptimizer,
        Subgraph_MaglevGraphOptimizer,
    >,
) -> ReduceResult {
    MaglevReducer_TryReduceStringPrototypeCharAt_Lambda_6767::<MaglevGraphOptimizer, Subgraph_MaglevGraphOptimizer>::maglev_call_const_8c912(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_c46fb(
    __args: *const MaglevReducer_TryReduceStringPrototypeCharCodeAt_Lambda_6824<
        MaglevGraphOptimizer,
        Subgraph_MaglevGraphOptimizer,
    >,
) -> ReduceResult {
    MaglevReducer_TryReduceStringPrototypeCharCodeAt_Lambda_6824::<MaglevGraphOptimizer, Subgraph_MaglevGraphOptimizer>::maglev_call_const_7f1e5(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_a85ac(
    __args: *const MaglevReducer_TryReduceStringPrototypeCharCodeAt_Lambda_6824<
        MaglevGraphBuilder,
        Subgraph_MaglevGraphBuilder,
    >,
) -> ReduceResult {
    MaglevReducer_TryReduceStringPrototypeCharCodeAt_Lambda_6824::<MaglevGraphBuilder, Subgraph_MaglevGraphBuilder>::maglev_call_const_1033c(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_65534(
    __args: *const MaglevReducer_TryReduceStringPrototypeCodePointAt_Lambda_6873<
        MaglevGraphBuilder,
        Subgraph_MaglevGraphBuilder,
    >,
) -> ReduceResult {
    MaglevReducer_TryReduceStringPrototypeCodePointAt_Lambda_6873::<MaglevGraphBuilder, Subgraph_MaglevGraphBuilder>::maglev_call_const_990ff(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_4114b(
    __args: *const MaglevReducer_TryReduceStringPrototypeCodePointAt_Lambda_6873<
        MaglevGraphOptimizer,
        Subgraph_MaglevGraphOptimizer,
    >,
) -> ReduceResult {
    MaglevReducer_TryReduceStringPrototypeCodePointAt_Lambda_6873::<MaglevGraphOptimizer, Subgraph_MaglevGraphOptimizer>::maglev_call_const_0abe3(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e8564(
    __args: *const MaglevReducer_TryReduceStringPrototypeSlice_Lambda_6908<
        MaglevGraphBuilder,
        Subgraph_MaglevGraphBuilder,
    >,
) -> ReduceResult {
    MaglevReducer_TryReduceStringPrototypeSlice_Lambda_6908::<MaglevGraphBuilder, Subgraph_MaglevGraphBuilder>::maglev_call_const_d0bde(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_a478a(
    __args: *const MaglevReducer_TryReduceStringPrototypeSlice_Lambda_6908<
        MaglevGraphOptimizer,
        Subgraph_MaglevGraphOptimizer,
    >,
) -> ReduceResult {
    MaglevReducer_TryReduceStringPrototypeSlice_Lambda_6908::<MaglevGraphOptimizer, Subgraph_MaglevGraphOptimizer>::maglev_call_const_184ce(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_92ed7(
    __args: *const BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_366,
) -> bool {
    BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_366::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e28b8(
    __args: *const BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_386,
) -> bool {
    BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_386::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Register_Register_Lambda_ref_Register_ref_Register_ref_88_ca993(
    __args: *const RegExpMacroAssemblerX64_SkipUntilOneOfMasked3_Lambda,
    __args_2: Register,
    __args_3: Register,
) {
    RegExpMacroAssemblerX64_SkipUntilOneOfMasked3_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Register_Register_Lambda_ref_Register_ref_Register_ref_88_5ba92(
    __args: *const RegExpMacroAssemblerX64_SkipUntilBitInTable_Lambda_756,
    __args_2: Register,
    __args_3: Register,
) {
    RegExpMacroAssemblerX64_SkipUntilBitInTable_Lambda_756::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_d8b72(
    __args: *const StackMemory_IterateWasmFXRoots_Lambda,
    __args_2: usize,
    __args_3: i32,
) {
    StackMemory_IterateWasmFXRoots_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_353db(
    __args: *const GetBufferSizeAndAlignmentFor_Lambda<CanonicalValueType>,
    __args_2: usize,
    __args_3: i32,
) {
    GetBufferSizeAndAlignmentFor_Lambda::<CanonicalValueType>::wasm_call_usize_i32_const_ba1a3(
        __args, __args_2, __args_3,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_eaf9b(
    __args: *const GetBufferSizeAndAlignmentFor_Lambda<ValueType>,
    __args_2: usize,
    __args_3: i32,
) {
    GetBufferSizeAndAlignmentFor_Lambda::<ValueType>::wasm_call_usize_i32_const_9713c(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_44f82(
    __args: *const TurboshaftGraphBuildingInterface_ContBind_Lambda,
    __args_2: usize,
    __args_3: i32,
) {
    TurboshaftGraphBuildingInterface_ContBind_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_ca5ec(
    __args: *const TurboshaftGraphBuildingInterface_UnpackResumeReturns_Lambda,
    __args_2: usize,
    __args_3: i32,
) {
    TurboshaftGraphBuildingInterface_UnpackResumeReturns_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_d09a7(
    __args: *const TurboshaftGraphBuildingInterface_Resume_Lambda,
    __args_2: usize,
    __args_3: i32,
) {
    TurboshaftGraphBuildingInterface_Resume_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_86b73(
    __args: *const TurboshaftGraphBuildingInterface_ResumeHandler_Lambda,
    __args_2: usize,
    __args_3: i32,
) {
    TurboshaftGraphBuildingInterface_ResumeHandler_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_2691c(
    __args: *const TurboshaftGraphBuildingInterface_Switch_Lambda,
    __args_2: usize,
    __args_3: i32,
) {
    TurboshaftGraphBuildingInterface_Switch_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_59a14(
    __args: *const TurboshaftGraphBuildingInterface_Suspend_Lambda_4531,
    __args_2: usize,
    __args_3: i32,
) {
    TurboshaftGraphBuildingInterface_Suspend_Lambda_4531::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_61f92(
    __args: *const TurboshaftGraphBuildingInterface_Suspend_Lambda_4544,
    __args_2: usize,
    __args_3: i32,
) {
    TurboshaftGraphBuildingInterface_Suspend_Lambda_4544::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_a8197(
    __args: *const WasmCodeManager_NewNativeModule_Lambda,
) -> bool {
    WasmCodeManager_NewNativeModule_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_5d8cc(
    __args: *const MaglevGraphBuilder_Lambda_1172,
) -> ReduceResult {
    MaglevGraphBuilder_Lambda_1172::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_aa1d9(
    __args: *const MaglevGraphBuilder_Lambda_1182,
) -> ReduceResult {
    MaglevGraphBuilder_Lambda_1182::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_member_ref_LoopInfo_ref_member_ref_LoopInfo_ref_88_f8066(
    __args: *mut rt::MemberFn,
    __args_2: *const LoopInfo,
) -> i32 {
    (*__args).get::<unsafe fn(*const LoopInfo) -> i32, _>(__args_2)((*__args).adjust(__args_2 as *mut LoopInfo))
}

#[inline]
pub unsafe fn __Cr___invoke_member_ref_LoopInfo_ref_member_ref_LoopInfo_ref_88_d0675(
    __args: *mut rt::MemberFn,
    __args_2: *mut LoopInfo,
) -> i32 {
    (*__args).get::<unsafe fn(*const LoopInfo) -> i32, _>(__args_2)((*__args).adjust(__args_2))
}

#[inline]
pub unsafe fn __invoke_4210(
    __args: *mut __bind_front_t<*const TypeCanonicalizer_CanonicalEquality, __Cr___tuple_impl_03b83>,
    __args_2: *const TypeCanonicalizer_CanonicalType,
    __args_3: *const TypeCanonicalizer_CanonicalType,
) -> bool {
    __perfect_forward_impl::<*const TypeCanonicalizer_CanonicalEquality, __Cr___tuple_impl_03b83>::call_eb76(
        __args as *mut __perfect_forward_impl<*const TypeCanonicalizer_CanonicalEquality, __Cr___tuple_impl_03b83>,
        __args_2,
        __args_3,
    )
}

#[inline]
pub unsafe fn __invoke_3bdb(
    __args: *mut __bind_front_t<*const TypeCanonicalizer_CanonicalEquality, __Cr___tuple_impl_03b83>,
    __args_2: CanonicalValueType,
    __args_3: CanonicalValueType,
) -> bool {
    __perfect_forward_impl::<*const TypeCanonicalizer_CanonicalEquality, __Cr___tuple_impl_03b83>::call_8482(
        __args as *mut __perfect_forward_impl<*const TypeCanonicalizer_CanonicalEquality, __Cr___tuple_impl_03b83>,
        __args_2,
        __args_3,
    )
}

#[inline]
pub unsafe fn __invoke_d52c(
    __args: __convert_to_bool<__Cr_equal_to_ba65a>,
    __args_2: monostate,
    __args_3: monostate,
) -> bool {
    __args.call_monostate_ref_monostate_ref(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___equal_to_ref_i8_ref_u8_ref(__args: __equal_to, __args_2: i8, __args_3: u8) -> bool {
    __args.call_i8_u8(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___equal_to_ref_35e4(
    __args: __equal_to,
    __args_2: pair_Node_ptr_ZoneCompactSet_MapRef,
    __args_3: pair_Node_ptr_ZoneCompactSet_MapRef,
) -> bool {
    __args.call_2166(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___equal_to_ref_5510(
    __args: __equal_to,
    __args_2: *const pair<*mut Node, LoadElimination_FieldInfo>,
    __args_3: *const pair<*mut Node, LoadElimination_FieldInfo>,
) -> bool {
    __args.call_fc4d(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___equal_to_ref_1c06(
    __args: __equal_to,
    __args_2: *const string,
    __args_3: *const string,
) -> bool {
    __args.call_string_string(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___equal_to_ref_u8_ref_i8_ref(__args: __equal_to, __args_2: u8, __args_3: i8) -> bool {
    __args.call_u8_i8(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___equal_to_ref_u16_ref_u16_ref(__args: __equal_to, __args_2: u16, __args_3: u16) -> bool {
    __args.call_u16_u16(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___equal_to_ref_6c3d(__args: __equal_to, __args_2: OpIndex, __args_3: OpIndex) -> bool {
    __args.call_OpIndex_OpIndex(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___equal_to_ref_7dcb(__args: __equal_to, __args_2: ValueType, __args_3: ValueType) -> bool {
    __args.call_ValueType_ValueType(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___equal_to_ref_f64_ref_f64_ref(__args: __equal_to, __args_2: f64, __args_3: f64) -> bool {
    __args.call_f64_f64(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___equal_to_ref_f32_ref_f32_ref(__args: __equal_to, __args_2: f32, __args_3: f32) -> bool {
    __args.call_f32_f32(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___equal_to_ref_u32_ref_u32_ref(__args: __equal_to, __args_2: u32, __args_3: u32) -> bool {
    __args.call_u32_u32(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___equal_to_ref_c7d8(__args: __equal_to, __args_2: MachineType, __args_3: MachineType) -> bool {
    __args.call_MachineType_MachineType(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___less_ref_u8_ref_u8_ref(__args: __Cr___less_9257e, __args_2: u8, __args_3: u8) -> bool {
    __args.__Cr_call_T_T_const_42_177b5(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___less_ref_usize_ref_usize_ref(
    __args: __Cr___less_9257e,
    __args_2: usize,
    __args_3: usize,
) -> bool {
    __args.call_usize_usize(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___less_ref_11fc(
    __args: __Cr___less_9257e,
    __args_2: SourcePositionTable_SourcePositionTuple,
    __args_3: SourcePositionTable_SourcePositionTuple,
) -> bool {
    __args.call_dee9(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___less_ref_62cb(
    __args: __Cr___less_9257e,
    __args_2: UseInterval,
    __args_3: UseInterval,
) -> bool {
    __args.call_UseInterval_UseInterval(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_1f66(
    __args: *mut __variant___value_visitor<__convert_to_bool<__Cr_equal_to_ba65a>>,
    __args_2: __alt<0, monostate>,
    __args_3: __alt<0, monostate>,
) -> bool {
    __variant___value_visitor::<__convert_to_bool<__Cr_equal_to_ba65a>>::call_b1eb(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_less_ref_u32_u32_ref(__args: __Cr_less_8c751, __args_2: u32, __args_3: u32) -> bool {
    __args.call_u32_u32_ref(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_logical_not_usize_ref_usize_ref(__args: logical_not_usize, __args_2: usize) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_less_ref_isize_ref_isize_ref(__args: less, __args_2: isize, __args_3: isize) -> bool {
    __args.call_isize_ref_isize_ref(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_3f66(
    __args: LinearScanAllocator_InactiveLiveRangeOrdering,
    __args_2: *mut LiveRange,
    __args_3: *mut LiveRange,
) -> bool {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_2c67(
    __args: LiveRangeOrdering,
    __args_2: *mut TopLevelLiveRange,
    __args_3: *mut TopLevelLiveRange,
) -> bool {
    __args.call(__args_2 as *const LiveRange, __args_3 as *const LiveRange)
}

#[inline]
pub unsafe fn __invoke_bac8(
    __args: DebugSideTable_EntryPositionLess,
    __args_2: *const DebugSideTable_Entry,
    __args_3: *const DebugSideTable_Entry,
) -> bool {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_fn_ref_4155(
    __args: Option<unsafe fn(*mut MaglevAssembler, Object_Conversion, u8, u8, *mut ToNumberOrNumeric, usize)>,
    __args_2: *mut MaglevAssembler,
    __args_3: Object_Conversion,
    __args_4: Register,
    __args_5: Register,
    __args_6: *mut ToNumberOrNumeric,
    __args_7: ZoneLabelRef,
) {
    rt::known(__args)(
        __args_2,
        __args_3,
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        __args_6,
        rt::same_bytes(__args_7),
    );
}

#[inline]
pub unsafe fn __invoke_fn_ref_d5ec(
    __args: Option<
        unsafe fn(*mut MaglevAssembler, u8, u8, u8, u8, *mut StoreContextSlotWithWriteBarrier, usize, usize),
    >,
    __args_2: *mut MaglevAssembler,
    __args_3: Register,
    __args_4: Register,
    __args_5: Register,
    __args_6: Register,
    __args_7: *mut StoreContextSlotWithWriteBarrier,
    __args_8: ZoneLabelRef,
    __args_9: ZoneLabelRef,
) {
    rt::known(__args)(
        __args_2,
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
        __args_7,
        rt::same_bytes(__args_8),
        rt::same_bytes(__args_9),
    );
}

#[inline]
pub unsafe fn __invoke_fn_ref_2bf0(
    __args: Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, RegisterSnapshot, usize)>,
    __args_2: *mut MaglevAssembler,
    __args_3: Register,
    __args_4: Register,
    __args_5: Register,
    __args_6: RegisterSnapshot,
    __args_7: ZoneLabelRef,
) {
    rt::known(__args)(
        __args_2,
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        __args_6,
        rt::same_bytes(__args_7),
    );
}

#[inline]
pub unsafe fn __invoke_fn_ref_87c5(
    __args: Option<unsafe fn(*mut MaglevAssembler, u8, u8, *mut LoadContextSlot, usize)>,
    __args_2: *mut MaglevAssembler,
    __args_3: Register,
    __args_4: Register,
    __args_5: *mut LoadContextSlot,
    __args_6: ZoneLabelRef,
) {
    rt::known(__args)(__args_2, rt::same_bytes(__args_3), rt::same_bytes(__args_4), __args_5, rt::same_bytes(__args_6));
}

#[inline]
pub unsafe fn __invoke_fn_ref_0a8e(
    __args: Option<unsafe fn(*mut MaglevAssembler, u8, u8, RegisterSnapshot, usize, bool, usize, u16)>,
    __args_2: *mut MaglevAssembler,
    __args_3: Register,
    __args_4: Register,
    __args_5: RegisterSnapshot,
    __args_6: MapRef,
    __args_7: bool,
    __args_8: ZoneLabelRef,
    __args_9: __Cr_optional_15d95<Register>,
) {
    rt::known(__args)(
        __args_2,
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        __args_5,
        rt::same_bytes(__args_6),
        __args_7,
        rt::same_bytes(__args_8),
        rt::same_bytes(__args_9),
    );
}

#[inline]
pub unsafe fn __invoke_fn_ref_5064(
    __args: Option<unsafe fn(*mut MaglevAssembler, u8, usize)>,
    __args_2: *mut MaglevAssembler,
    __args_3: Register,
    __args_4: ZoneLabelRef,
) {
    rt::known(__args)(__args_2, rt::same_bytes(__args_3), rt::same_bytes(__args_4));
}

#[inline]
pub unsafe fn __invoke_fn_ref_5d26(
    __args: Option<
        unsafe fn(
            *mut MaglevAssembler,
            BuiltinStringPrototypeCharCodeOrCodePointAt_Mode,
            RegisterSnapshot,
            usize,
            u8,
            u8,
            u8,
        ),
    >,
    __args_2: *mut MaglevAssembler,
    __args_3: BuiltinStringPrototypeCharCodeOrCodePointAt_Mode,
    __args_4: RegisterSnapshot,
    __args_5: ZoneLabelRef,
    __args_6: Register,
    __args_7: Register,
    __args_8: Register,
) {
    rt::known(__args)(
        __args_2,
        __args_3,
        __args_4,
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
        rt::same_bytes(__args_7),
        rt::same_bytes(__args_8),
    );
}

#[inline]
pub unsafe fn __invoke_fn_ref_4ff6(
    __args: Option<unsafe fn(*mut MaglevAssembler, *mut CheckValueEqualsString, usize, DeoptimizeReason)>,
    __args_2: *mut MaglevAssembler,
    __args_3: *mut CheckValueEqualsString,
    __args_4: ZoneLabelRef,
    __args_5: DeoptimizeReason,
) {
    rt::known(__args)(__args_2, __args_3, rt::same_bytes(__args_4), __args_5);
}

#[inline]
pub unsafe fn __invoke_fn_ref_aea2(
    __args: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, i32, usize)>,
    __args_2: *mut MaglevAssembler,
    __args_3: RegisterSnapshot,
    __args_4: Register,
    __args_5: Builtin,
    __args_6: i32,
    __args_7: ZoneLabelRef,
) {
    rt::known(__args)(__args_2, __args_3, rt::same_bytes(__args_4), __args_5, __args_6, rt::same_bytes(__args_7));
}

#[inline]
pub unsafe fn __invoke_fn_ref_c194(
    __args: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, Builtin, u8, usize)>,
    __args_2: *mut MaglevAssembler,
    __args_3: RegisterSnapshot,
    __args_4: Register,
    __args_5: Builtin,
    __args_6: Register,
    __args_7: ZoneLabelRef,
) {
    rt::known(__args)(
        __args_2,
        __args_3,
        rt::same_bytes(__args_4),
        __args_5,
        rt::same_bytes(__args_6),
        rt::same_bytes(__args_7),
    );
}

#[inline]
pub unsafe fn __invoke_fn_ref_a2b0(
    __args: Option<
        unsafe fn(*mut MaglevAssembler, RegisterSnapshot, u8, u8, u8, u8, u8, *mut HasInPrototypeChain, usize, usize),
    >,
    __args_2: *mut MaglevAssembler,
    __args_3: RegisterSnapshot,
    __args_4: Register,
    __args_5: Register,
    __args_6: Register,
    __args_7: Register,
    __args_8: Register,
    __args_9: *mut HasInPrototypeChain,
    __args_10: ZoneLabelRef,
    __args_11: ZoneLabelRef,
) {
    rt::known(__args)(
        __args_2,
        __args_3,
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
        rt::same_bytes(__args_7),
        rt::same_bytes(__args_8),
        __args_9,
        rt::same_bytes(__args_10),
        rt::same_bytes(__args_11),
    );
}

#[inline]
pub unsafe fn __invoke_fn_ref_12bd(
    __args: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, MapCompare, *mut CheckMapsWithMigrationAndDeopt)>,
    __args_2: *mut MaglevAssembler,
    __args_3: RegisterSnapshot,
    __args_4: *mut MapCompare,
    __args_5: *mut CheckMapsWithMigrationAndDeopt,
) {
    rt::known(__args)(__args_2, __args_3, *__args_4, __args_5);
}

#[inline]
pub unsafe fn __invoke_fn_ref_5e5e(
    __args: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, u8)>,
    __args_2: *mut MaglevAssembler,
    __args_3: RegisterSnapshot,
    __args_4: ZoneLabelRef,
    __args_5: Register,
    __args_6: Register,
    __args_7: Register,
) {
    rt::known(__args)(
        __args_2,
        __args_3,
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
        rt::same_bytes(__args_7),
    );
}

#[inline]
pub unsafe fn __invoke_fn_ref_5072(
    __args: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, u8, u8, *mut MigrateMapIfNeeded)>,
    __args_2: *mut MaglevAssembler,
    __args_3: RegisterSnapshot,
    __args_4: ZoneLabelRef,
    __args_5: Register,
    __args_6: Register,
    __args_7: *mut MigrateMapIfNeeded,
) {
    rt::known(__args)(
        __args_2,
        __args_3,
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
        __args_7,
    );
}

#[inline]
pub unsafe fn __invoke_fn_ref_9b2f(
    __args: Option<unsafe fn(*mut MaglevAssembler, RegisterSnapshot, usize, MapCompare, *mut CheckMapsWithMigration)>,
    __args_2: *mut MaglevAssembler,
    __args_3: RegisterSnapshot,
    __args_4: ZoneLabelRef,
    __args_5: *mut MapCompare,
    __args_6: *mut CheckMapsWithMigration,
) {
    rt::known(__args)(__args_2, __args_3, rt::same_bytes(__args_4), *__args_5, __args_6);
}

#[inline]
pub unsafe fn __invoke_fn_ref_94d1(
    __args: Option<
        unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, RegisterSnapshot, MaglevAssembler_ValueIsCompressed),
    >,
    __args_2: *mut MaglevAssembler,
    __args_3: ZoneLabelRef,
    __args_4: Register,
    __args_5: Register,
    __args_6: Register,
    __args_7: RegisterSnapshot,
    __args_8: MaglevAssembler_ValueIsCompressed,
) {
    rt::known(__args)(
        __args_2,
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
        __args_7,
        __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_fn_ref_6930(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, *mut CheckedInternalizedString, u8, u8)>,
    __args_2: *mut MaglevAssembler,
    __args_3: ZoneLabelRef,
    __args_4: *mut CheckedInternalizedString,
    __args_5: Register,
    __args_6: Register,
) {
    rt::known(__args)(__args_2, rt::same_bytes(__args_3), __args_4, rt::same_bytes(__args_5), rt::same_bytes(__args_6));
}

#[inline]
pub unsafe fn __invoke_fn_ref_1af5(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, *mut FunctionEntryStackCheck, Builtin, i32)>,
    __args_2: *mut MaglevAssembler,
    __args_3: ZoneLabelRef,
    __args_4: *mut FunctionEntryStackCheck,
    __args_5: Builtin,
    __args_6: i32,
) {
    rt::known(__args)(__args_2, rt::same_bytes(__args_3), __args_4, __args_5, __args_6);
}

#[inline]
pub unsafe fn __invoke_fn_ref_0120(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, *mut crate::src::maglev::maglev_ir::Node)>,
    __args_2: *mut MaglevAssembler,
    __args_3: ZoneLabelRef,
    __args_4: *mut crate::src::maglev::maglev_ir::Node,
) {
    rt::known(__args)(__args_2, rt::same_bytes(__args_3), __args_4);
}

#[inline]
pub unsafe fn __invoke_fn_ref_0157(
    __args: Option<
        unsafe fn(*mut MaglevAssembler, usize, *mut crate::src::maglev::maglev_ir::Node, ReduceInterruptBudgetType),
    >,
    __args_2: *mut MaglevAssembler,
    __args_3: ZoneLabelRef,
    __args_4: *mut crate::src::maglev::maglev_ir::Node,
    __args_5: ReduceInterruptBudgetType,
) {
    rt::known(__args)(__args_2, rt::same_bytes(__args_3), __args_4, __args_5);
}

impl __invoke_void_return_wrapper<bool> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TopLevelLiveRange_ptr_Lambda_ref_TopLevelLiveRange_ptr_ref_341_f44d6(
        __args: *mut LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3366,
        __args_2: *mut TopLevelLiveRange,
    ) -> bool {
        __Cr___invoke_Lambda_ref_TopLevelLiveRange_ptr_Lambda_ref_TopLevelLiveRange_ptr_ref_88_be376(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TopLevelLiveRange_ptr_Lambda_ref_TopLevelLiveRange_ptr_ref_341_50889(
        __args: *mut LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3369,
        __args_2: *mut TopLevelLiveRange,
    ) -> bool {
        __Cr___invoke_Lambda_ref_TopLevelLiveRange_ptr_Lambda_ref_TopLevelLiveRange_ptr_ref_88_cdbdb(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_InstanceType_Lambda_ref_InstanceType_ref_341_c3c47(
        __args: *mut MapInference_AllOfInstanceTypesAre_Lambda,
        __args_2: InstanceType,
    ) -> bool {
        __Cr___invoke_Lambda_ref_InstanceType_Lambda_ref_InstanceType_ref_88_245e9(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_InstanceType_Lambda_ref_InstanceType_ref_341_527e7(
        __args: *mut MapInference_AnyOfInstanceTypesAre_Lambda,
        __args_2: InstanceType,
    ) -> bool {
        __Cr___invoke_Lambda_ref_InstanceType_Lambda_ref_InstanceType_ref_88_1f7df(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_f0c4(
        __args: *mut PrintTurboshaftGraphForTurbolizer_Lambda_101,
        __args_2: *mut ostream,
        __args_3: *const Graph,
        __args_4: OpIndex,
    ) -> bool {
        __invoke_Lambda_ref_2eae(__args, __args_2, __args_3, __args_4)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_7779(
        __args: *mut PrintTurboshaftGraphForTurbolizer_Lambda_74,
        __args_2: *mut ostream,
        __args_3: *const Graph,
        __args_4: OpIndex,
    ) -> bool {
        __invoke_Lambda_ref_d2e2(__args, __args_2, __args_3, __args_4)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_ce7e(
        __args: *mut PrintTurboshaftGraphForTurbolizer_Lambda_82,
        __args_2: *mut ostream,
        __args_3: *const Graph,
        __args_4: OpIndex,
    ) -> bool {
        __invoke_Lambda_ref_8bbd(__args, __args_2, __args_3, __args_4)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_f56c(
        __args: *mut PrintTurboshaftGraphForTurbolizer_Lambda_93,
        __args_2: *mut ostream,
        __args_3: *const Graph,
        __args_4: OpIndex,
    ) -> bool {
        __invoke_Lambda_ref_1546(__args, __args_2, __args_3, __args_4)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_IsStaticFlag_Lambda_ref_IsStaticFlag_ref_341_72e79(
        __args: *mut GetPrivateMembers_Lambda_292,
        __args_2: IsStaticFlag,
    ) -> bool {
        __Cr___invoke_Lambda_ref_IsStaticFlag_Lambda_ref_IsStaticFlag_ref_88_e99dd(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_IsStaticFlag_Lambda_ref_IsStaticFlag_ref_341_6cfcf(
        __args: *mut GetPrivateMembers_Lambda_295,
        __args_2: IsStaticFlag,
    ) -> bool {
        __Cr___invoke_Lambda_ref_IsStaticFlag_Lambda_ref_IsStaticFlag_ref_88_1c68b(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_dbef(
        __args: *mut ScopeIterator_DeclaresLocals_Lambda,
        __args_2: DirectHandle<String_>,
        __args_3: DirectHandle<Object>,
        __args_4: ScopeIterator_ScopeType,
    ) -> bool {
        __invoke_Lambda_ref_ebb1(__args, __args_2, __args_3, __args_4)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_3f79(
        __args: *mut ScopeIterator_GetVariableInfo_Lambda,
        __args_2: DirectHandle<String_>,
        __args_3: DirectHandle<Object>,
        __args_4: ScopeIterator_ScopeType,
    ) -> bool {
        __invoke_Lambda_ref_e2a6(__args, __args_2, __args_3, __args_4)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_e6c6(
        __args: *mut ScopeIterator_ScopeObject_Lambda,
        __args_2: DirectHandle<String_>,
        __args_3: DirectHandle<Object>,
        __args_4: ScopeIterator_ScopeType,
    ) -> bool {
        __invoke_Lambda_ref_28b7(__args, __args_2, __args_3, __args_4)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_Tagged_HeapObject(
        __args: *mut ScavengerCollector_CollectGarbage_Lambda_1873,
        __args_2: Tagged_HeapObject,
    ) -> bool {
        __invoke_Lambda_ref_Tagged_HeapObject(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_InstanceType_Lambda_ref_InstanceType_ref_341_2d5ca(
        __args: *mut AllOfInstanceTypesAre_Lambda,
        __args_2: InstanceType,
    ) -> bool {
        __Cr___invoke_Lambda_ref_InstanceType_Lambda_ref_InstanceType_ref_88_f0c39(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_341_24c09(
        __args: *mut AvailableNumberingSystems_Lambda_2349,
        __args_2: *const i8,
    ) -> bool {
        __Cr___invoke_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_88_e5c38(__args, __args_2)
    }
}

impl __invoke_void_return_wrapper<f64> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_eee41(
        __args: *mut FloatOperationTyper_Add_Lambda<64>,
        __args_2: f64,
        __args_3: f64,
    ) -> f64 {
        __Cr___invoke_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_88_617e3(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_23c09(
        __args: *mut FloatOperationTyper_Subtract_Lambda<64>,
        __args_2: f64,
        __args_3: f64,
    ) -> f64 {
        __Cr___invoke_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_88_1cf95(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_45e38(
        __args: *mut FloatOperationTyper_Multiply_Lambda<64>,
        __args_2: f64,
        __args_3: f64,
    ) -> f64 {
        __Cr___invoke_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_88_482a0(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_86b3a(
        __args: *mut FloatOperationTyper_Divide_Lambda<64>,
        __args_2: f64,
        __args_3: f64,
    ) -> f64 {
        __Cr___invoke_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_88_72048(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_55d9d(
        __args: *mut FloatOperationTyper_Min_Lambda<64>,
        __args_2: f64,
        __args_3: f64,
    ) -> f64 {
        __Cr___invoke_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_88_cfa71(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_4d253(
        __args: *mut FloatOperationTyper_Max_Lambda<64>,
        __args_2: f64,
        __args_3: f64,
    ) -> f64 {
        __Cr___invoke_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_88_cfbae(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_bf284(
        __args: *mut FloatOperationTyper_Power_Lambda<64>,
        __args_2: f64,
        __args_3: f64,
    ) -> f64 {
        __Cr___invoke_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_88_dcbff(__args, __args_2, __args_3)
    }
}

impl __invoke_void_return_wrapper<f32> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_341_a08b4(
        __args: *mut FloatOperationTyper_Add_Lambda<32>,
        __args_2: f32,
        __args_3: f32,
    ) -> f32 {
        __Cr___invoke_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_88_d7a09(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_341_d662c(
        __args: *mut FloatOperationTyper_Subtract_Lambda<32>,
        __args_2: f32,
        __args_3: f32,
    ) -> f32 {
        __Cr___invoke_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_88_932de(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_341_c9964(
        __args: *mut FloatOperationTyper_Multiply_Lambda<32>,
        __args_2: f32,
        __args_3: f32,
    ) -> f32 {
        __Cr___invoke_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_88_005c3(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_341_c3046(
        __args: *mut FloatOperationTyper_Divide_Lambda<32>,
        __args_2: f32,
        __args_3: f32,
    ) -> f32 {
        __Cr___invoke_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_88_40e5c(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_341_7c0c1(
        __args: *mut FloatOperationTyper_Min_Lambda<32>,
        __args_2: f32,
        __args_3: f32,
    ) -> f32 {
        __Cr___invoke_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_88_eef05(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_341_e8916(
        __args: *mut FloatOperationTyper_Max_Lambda<32>,
        __args_2: f32,
        __args_3: f32,
    ) -> f32 {
        __Cr___invoke_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_88_f9f19(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_341_d0fca(
        __args: *mut FloatOperationTyper_Power_Lambda<32>,
        __args_2: f32,
        __args_3: f32,
    ) -> f32 {
        __Cr___invoke_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_88_e3057(__args, __args_2, __args_3)
    }
}

impl __invoke_void_return_wrapper<string> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_341_73d84(
        ret: *mut string,
        __args: *mut AvailableCollations_Lambda,
        __args_2: *const i8,
    ) {
        __Cr___invoke_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_88_9b1c6(ret, __args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_341_58a58(
        ret: *mut string,
        __args: *mut AvailableNumberingSystems_Lambda_2345,
        __args_2: *const i8,
    ) {
        __Cr___invoke_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_88_623b4(ret, __args, __args_2);
    }
}

impl __invoke_void_return_wrapper<result_c981> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_string_view_Lambda_ref_string_view_ref_341_678a6(
        ret: *mut result_c981,
        __args: *mut ToTemporalDurationRust_Lambda_2305,
        __args_2: basic_string_view<i8, char_traits_i8>,
    ) {
        __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_08536(ret, __args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_341_0bd49(
        ret: *mut result_c981,
        __args: *mut ToTemporalDurationRust_Lambda_2309,
        __args_2: basic_string_view<u16, char_traits_u16>,
    ) {
        __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_1cb50(ret, __args, __args_2);
    }
}

impl __invoke_void_return_wrapper<result_unique_ptr_Instant_TemporalError> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_string_view_Lambda_ref_string_view_ref_341_23b42(
        ret: *mut result_unique_ptr_Instant_TemporalError,
        __args: *mut ToTemporalInstant_Lambda_2402,
        __args_2: basic_string_view<i8, char_traits_i8>,
    ) {
        __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_a8293(ret, __args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_341_4bc49(
        ret: *mut result_unique_ptr_Instant_TemporalError,
        __args: *mut ToTemporalInstant_Lambda_2406,
        __args_2: basic_string_view<u16, char_traits_u16>,
    ) {
        __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_644c9(ret, __args, __args_2);
    }
}

impl __invoke_void_return_wrapper<result_d01c> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_string_view_Lambda_ref_string_view_ref_341_03296(
        ret: *mut result_d01c,
        __args: *mut ToTemporalDate_Lambda_2640,
        __args_2: basic_string_view<i8, char_traits_i8>,
    ) {
        __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_fca50(ret, __args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_341_2b1a4(
        ret: *mut result_d01c,
        __args: *mut ToTemporalDate_Lambda_2644,
        __args_2: basic_string_view<u16, char_traits_u16>,
    ) {
        __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_d934c(ret, __args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_string_view_Lambda_ref_string_view_ref_341_9c43c(
        ret: *mut result_d01c,
        __args: *mut ToTemporalYearMonth_Lambda_2861,
        __args_2: basic_string_view<i8, char_traits_i8>,
    ) {
        __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_5a984(ret, __args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_341_48980(
        ret: *mut result_d01c,
        __args: *mut ToTemporalYearMonth_Lambda_2865,
        __args_2: basic_string_view<u16, char_traits_u16>,
    ) {
        __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_e9c58(ret, __args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_string_view_Lambda_ref_string_view_ref_341_7bbab(
        ret: *mut result_d01c,
        __args: *mut ToTemporalMonthDay_Lambda_3138,
        __args_2: basic_string_view<i8, char_traits_i8>,
    ) {
        __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_78f1f(ret, __args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_341_682e5(
        ret: *mut result_d01c,
        __args: *mut ToTemporalMonthDay_Lambda_3142,
        __args_2: basic_string_view<u16, char_traits_u16>,
    ) {
        __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_d6e45(ret, __args, __args_2);
    }
}

impl __invoke_void_return_wrapper<result_a482> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_string_view_Lambda_ref_string_view_ref_341_50828(
        ret: *mut result_a482,
        __args: *mut ToTemporalDateTime_Lambda_2760,
        __args_2: basic_string_view<i8, char_traits_i8>,
    ) {
        __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_2064f(ret, __args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_341_5c3da(
        ret: *mut result_a482,
        __args: *mut ToTemporalDateTime_Lambda_2764,
        __args_2: basic_string_view<u16, char_traits_u16>,
    ) {
        __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_e3f23(ret, __args, __args_2);
    }
}

impl __invoke_void_return_wrapper<result_03af> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_string_view_Lambda_ref_string_view_ref_341_b98c2(
        ret: *mut result_03af,
        __args: *mut ToTemporalZonedDateTime_Lambda_3024,
        __args_2: basic_string_view<i8, char_traits_i8>,
    ) {
        __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_47e64(ret, __args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_341_16fd2(
        ret: *mut result_03af,
        __args: *mut ToTemporalZonedDateTime_Lambda_3029,
        __args_2: basic_string_view<u16, char_traits_u16>,
    ) {
        __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_bac2b(ret, __args, __args_2);
    }
}

impl __invoke_void_return_wrapper<result_a136> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_string_view_Lambda_ref_string_view_ref_341_cbb85(
        ret: *mut result_a136,
        __args: *mut ToTemporalTime_Lambda_2508,
        __args_2: basic_string_view<i8, char_traits_i8>,
    ) {
        __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_a5803(ret, __args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_341_8bc18(
        ret: *mut result_a136,
        __args: *mut ToTemporalTime_Lambda_2512,
        __args_2: basic_string_view<u16, char_traits_u16>,
    ) {
        __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_7f9f5(ret, __args, __args_2);
    }
}

impl __invoke_void_return_wrapper<result_OwnedRelativeTo_TemporalError> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_string_view_Lambda_ref_string_view_ref_341_7f80f(
        ret: *mut result_OwnedRelativeTo_TemporalError,
        __args: *mut GetTemporalRelativeToOptionHandleUndefined_Lambda_3399,
        __args_2: basic_string_view<i8, char_traits_i8>,
    ) {
        __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_c0154(ret, __args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_341_3c0e0(
        ret: *mut result_OwnedRelativeTo_TemporalError,
        __args: *mut GetTemporalRelativeToOptionHandleUndefined_Lambda_3404,
        __args_2: basic_string_view<u16, char_traits_u16>,
    ) {
        __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_a85fc(ret, __args, __args_2);
    }
}

impl __invoke_void_return_wrapper<Handle<Object>> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_0f0d7(
        __args: *mut AccessInfoFactory_ComputeAccessorDescriptorAccessInfo_Lambda,
    ) -> Handle<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_f5ecb(__args)
    }
}

impl __invoke_void_return_wrapper<MaybeHandle<Map>> {
    #[inline]
    pub unsafe fn __call_Lambda_ref_Handle_Map(
        __args: *mut KeyedStoreIC_UpdateStoreElement_Lambda,
        __args_2: Handle<Map>,
    ) -> MaybeHandle<Map> {
        __invoke_Lambda_ref_Handle_Map(__args, __args_2)
    }
}

impl __invoke_void_return_wrapper<TNode<Boolean>> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_e6d55(
        __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2120,
        __args_2: TNode_Number,
    ) -> TNode<Boolean> {
        __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_71249(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_93b89(
        __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2124,
        __args_2: TNode_Number,
    ) -> TNode<Boolean> {
        __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_3b1ef(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_9eb59(
        __args: *mut JSCallReducerAssembler_ForZeroUntil_Lambda_305,
        __args_2: TNode_Number,
    ) -> TNode<Boolean> {
        __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_a15a5(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_dc1e0(
        __args: *mut JSCallReducerAssembler_Forever_Lambda,
        __args_2: TNode_Number,
    ) -> TNode<Boolean> {
        __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_fea99(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_dbbce(
        __args: *mut JSCallReducerAssembler_For1ZeroUntil_Lambda_389,
        __args_2: TNode_Number,
    ) -> TNode<Boolean> {
        __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_33397(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_3095d(
        __args: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4339,
    ) -> TNode<Boolean> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_9246a(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_ac22c(
        __args: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4340,
    ) -> TNode<Boolean> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_69745(__args)
    }
}

impl __invoke_void_return_wrapper<TNode<Object>> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_783d1(
        __args: *mut JSGraphAssembler_JSCallRuntime1_Lambda,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_52c8c(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_74fc0(
        __args: *mut JSGraphAssembler_JSCallRuntime2_Lambda,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_e680a(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_6e237(
        __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1497,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_cbecf(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_b6214(
        __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_2011,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_92731(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_3885b(
        __args: *mut JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5892,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_c1ab7(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_49737(
        __args: *mut JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5901,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_1ed53(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_3ba9b(
        __args: *mut PromiseBuiltinReducerAssembler_CallPromiseExecutor_Lambda,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_2bd3b(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_b7276(
        __args: *mut PromiseBuiltinReducerAssembler_CallPromiseReject_Lambda,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_94eb4(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_eeaf3(
        __args: *mut JSCallReducerAssembler_JSCall2_Lambda,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_d46fd(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_eb770(
        __args: *mut JSCallReducerAssembler_JSCall3_Lambda,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_dbbfb(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_433ee(
        __args: *mut JSCallReducerAssembler_JSCall4_Lambda,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_623f9(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_e76c6(
        __args: *mut JSCallReducerAssembler_CopyNode_Lambda,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_3ca06(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_a08d7(
        __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_1665,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_515fe(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_175df(
        __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_1666,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_ebab9(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_2ada4(
        __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1670,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_e858d(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_bd4a0(
        __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1680,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_52d76(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_43d12(
        __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1685,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_4ec1e(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_42256(
        __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1689,
    ) -> TNode<Object> {
        TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(__Cr___invoke_Lambda_ref_Lambda_ref_88_a344e(
            __args,
        ))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_7827c(
        __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1694,
    ) -> TNode<Object> {
        TNode::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(__Cr___invoke_Lambda_ref_Lambda_ref_88_5f3b7(
            __args,
        ))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_860f8(
        __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1703,
    ) -> TNode<Object> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_e19dd(__args)
    }
}

impl __invoke_void_return_wrapper<TNode<String_>> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_84593(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1252,
    ) -> TNode<String_> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_a84a2(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_69bf9(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1253,
    ) -> TNode<String_> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_8f8c0(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_bcc22(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1255,
    ) -> TNode<String_> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_ebc4a(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_e7066(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1261,
    ) -> TNode<String_> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_6d877(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_85218(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1326,
    ) -> TNode<String_> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_f623f(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_7f2e4(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1327,
    ) -> TNode<String_> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_ffca1(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_4f15a(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1368,
    ) -> TNode<String_> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_98ffa(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_a21c0(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1369,
    ) -> TNode<String_> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_db856(__args)
    }
}

impl __invoke_void_return_wrapper<TNode<UintPtrT>> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_8c61f(
        __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_629,
    ) -> TNode<UintPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_79e64(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_3da38(
        __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_678,
    ) -> TNode<UintPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_b49aa(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_32d72(
        __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_693,
    ) -> TNode<UintPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_e5a78(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_39a17(
        __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_694,
    ) -> TNode<UintPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_287ac(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_65957(
        __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_700,
    ) -> TNode<UintPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_7e0eb(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_0e66a(
        __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_713,
    ) -> TNode<UintPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_19824(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_23489(
        __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_718,
    ) -> TNode<UintPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_393ba(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_c95b5(
        __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_724,
    ) -> TNode<UintPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_ea66f(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_2b91b(
        __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_741,
    ) -> TNode<UintPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_b7264(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_7898d(
        __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_746,
    ) -> TNode<UintPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_e25b7(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_bc707(
        __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_752,
    ) -> TNode<UintPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_94997(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_6a6ec(
        __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_758,
    ) -> TNode<UintPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_f172a(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_54436(
        __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_773,
    ) -> TNode<UintPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_ab2ce(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_de03b(
        __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_800,
    ) -> TNode<UintPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_11559(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_45f8c(
        __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_814,
    ) -> TNode<UintPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_02849(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_c2d5c(
        __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_815,
    ) -> TNode<UintPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_0a9fe(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_6ff5d(
        __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_837,
    ) -> TNode<UintPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_68039(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_5968d(
        __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_850,
    ) -> TNode<UintPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_b6fdd(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_4bed1(
        __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_854,
    ) -> TNode<UintPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_274e2(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_a22da(
        __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_860,
    ) -> TNode<UintPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_87939(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_5f09b(
        __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_877,
    ) -> TNode<UintPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_ba8db(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_adab2(
        __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_881,
    ) -> TNode<UintPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_c4211(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_c9f4b(
        __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_887,
    ) -> TNode<UintPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_c64a0(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_65a35(
        __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_893,
    ) -> TNode<UintPtrT> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_232f7(__args)
    }
}

impl __invoke_void_return_wrapper<TNode_Number> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_1ab64(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1008,
    ) -> TNode_Number {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_378a9(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_81c67(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1009,
    ) -> TNode_Number {
        TNode_Number::new_T::<Smi>(__Cr___invoke_Lambda_ref_Lambda_ref_88_316dd(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_f06b6(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1129,
    ) -> TNode_Number {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_1c238(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_664fa(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1130,
    ) -> TNode_Number {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_726cb(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_8cf28(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1176,
    ) -> TNode_Number {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_b7fb7(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_e4d46(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1177,
    ) -> TNode_Number {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_fb324(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_9fa4d(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1286,
    ) -> TNode_Number {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_95302(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_eb6eb(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1287,
    ) -> TNode_Number {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_6823b(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_9a6de(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1289,
    ) -> TNode_Number {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_8c156(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_d17ee(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1293,
    ) -> TNode_Number {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_a512d(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_6d7d1(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1341,
    ) -> TNode_Number {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_dc54c(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_02f54(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1342,
    ) -> TNode_Number {
        TNode_Number::new_T::<Smi>(__Cr___invoke_Lambda_ref_Lambda_ref_88_a6e09(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_3c719(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1349,
    ) -> TNode_Number {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_fe471(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_05f0f(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1350,
    ) -> TNode_Number {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_05a86(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_08c23(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1359,
    ) -> TNode_Number {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_b5480(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_94a2f(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1360,
    ) -> TNode_Number {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_a745c(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_d8393(
        __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1451,
    ) -> TNode_Number {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_5c43b(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_25e5c(
        __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1452,
    ) -> TNode_Number {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_1b7fd(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_7819b(
        __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2119,
        __args_2: TNode_Number,
    ) -> TNode_Number {
        __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_2f9f4(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_844b7(
        __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2123,
        __args_2: TNode_Number,
    ) -> TNode_Number {
        __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_2ecc8(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_255ae(
        __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2762,
    ) -> TNode_Number {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_ab84e(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_9dc02(
        __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2766,
    ) -> TNode_Number {
        TNode_Number::new_T::<Smi>(__Cr___invoke_Lambda_ref_Lambda_ref_88_e9a66(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_79ef9(
        __args: *mut JSCallReducerAssembler_ForZeroUntil_Lambda_308,
        __args_2: TNode_Number,
    ) -> TNode_Number {
        __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_29874(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_3a5d8(
        __args: *mut JSCallReducerAssembler_For1ZeroUntil_Lambda_392,
        __args_2: TNode_Number,
    ) -> TNode_Number {
        __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_5755c(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_1ace5(
        __args: *mut JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8729,
    ) -> TNode_Number {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_821d3(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_4f68d(
        __args: *mut JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8730,
    ) -> TNode_Number {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_a9be2(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_4bfa8(
        __args: *mut JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8819,
    ) -> TNode_Number {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_feaba(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_ca359(
        __args: *mut JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8820,
    ) -> TNode_Number {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_b8014(__args)
    }
}

impl __invoke_void_return_wrapper<TNode<Word32T>> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_c2197(
        __args: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_927,
    ) -> TNode<Word32T> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_e3770(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_ef6f2(
        __args: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_939,
    ) -> TNode<Word32T> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_98938(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_ff000(
        __args: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_958,
    ) -> TNode<Word32T> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_0a22c(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_3e1fb(
        __args: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_964,
    ) -> TNode<Word32T> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_ad69c(__args)
    }
}

impl __invoke_void_return_wrapper<Tagged_Smi> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_i32_Lambda_ref_i32_ref_341_8e783(
        __args: *mut DeoptimizationLiteral_Read_Lambda_142,
        __args_2: i32,
    ) -> Tagged_Smi {
        __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_91b11(__args, __args_2)
    }
}

impl __invoke_void_return_wrapper<*mut CallDescriptor> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_341_ff16b(
        __args: *mut Pipeline_NewCSLinkageCodeStubBuiltinCompilationJob_Lambda,
        __args_2: *mut Zone,
    ) -> *mut CallDescriptor {
        __Cr___invoke_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_88_06242(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_341_c1787(
        __args: *mut Pipeline_NewJSLinkageCodeStubBuiltinCompilationJob_Lambda,
        __args_2: *mut Zone,
    ) -> *mut CallDescriptor {
        __Cr___invoke_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_88_32ef7(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_341_499e5(
        __args: *mut Pipeline_NewBytecodeHandlerCompilationJob_Lambda,
        __args_2: *mut Zone,
    ) -> *mut CallDescriptor {
        __Cr___invoke_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_88_7b498(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_341_6b3cb(
        __args: *mut Pipeline_NewBytecodeHandlerCompilationJobTSA_Lambda,
        __args_2: *mut Zone,
    ) -> *mut CallDescriptor {
        __Cr___invoke_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_88_365a6(__args, __args_2)
    }
}

impl __invoke_void_return_wrapper<Type> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_341_e0535(
        __args: *mut TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_414,
        __args_2: OpIndex,
    ) -> Type {
        __Cr___invoke_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_88_366f1(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_341_cd3d3(
        __args: *mut TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_245,
        __args_2: OpIndex,
    ) -> Type {
        __Cr___invoke_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_88_14547(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_341_0527f(
        __args: *mut TypeInferenceReducer_RefineTypesAfterBranch_Lambda_245<EmitProjectionReducer_511d>,
        __args_2: OpIndex,
    ) -> Type {
        __Cr___invoke_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_88_2df91(__args, __args_2)
    }
}

impl __invoke_void_return_wrapper_V_Word32_0 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_a0186(
        __args: *mut MachineLoweringReducer_d739_ReduceNewArray_Lambda,
    ) -> V<WordWithBits<32>> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_b7d6c(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_c4128(
        __args: *mut MachineLoweringReducer_d739_ReduceDoubleArrayMinMax_Lambda,
    ) -> V<WordWithBits<32>> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_992ef(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_052ce(
        __args: *mut MachineLoweringReducer_d739_CreateSubstring_Lambda_2904,
    ) -> V<WordWithBits<32>> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_d3596(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_cdcbb(
        __args: *mut MachineLoweringReducer_d739_CreateSubstring_Lambda_2915,
    ) -> V<WordWithBits<32>> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_eccac(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_4d3d3(
        __args: *mut MachineLoweringReducer_d739_ReduceStringLocaleCompareIntl_Lambda_3259,
    ) -> V<WordWithBits<32>> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_77d46(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_1c3a5(
        __args: *mut TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5818,
    ) -> V<WordWithBits<32>> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_174d5(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_447c8(
        __args: *mut TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5837,
    ) -> V<WordWithBits<32>> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_683f7(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_73e04(
        __args: *mut TurboshaftGraphBuildingInterface_ArrayFillImpl_Lambda,
    ) -> V<WordWithBits<32>> {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_f0a7f(__args)
    }
}

impl __invoke_void_return_wrapper<*mut BasicBlock> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_22b8b(
        __args: *mut MaglevGraphBuilder_VisitJumpLoop_Lambda,
    ) -> *mut BasicBlock {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_c07b4(__args)
    }
}

impl __invoke_void_return_wrapper<*mut rt::c_void> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_usize_Lambda_ref_usize_ref_341_f24c7(
        __args: *mut BackingStore_Allocate_Lambda,
        __args_2: usize,
    ) -> *mut rt::c_void {
        __invoke_Lambda_ref_usize(__args, __args_2)
    }
}

impl __invoke_void_return_wrapper_void_1 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_ac179(__args: *mut CallOnce_1bec_Lambda) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_061c1(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_b80c6(__args: *mut CallOnce_Lambda) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_abe29(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_349_b1294(
        __args: *mut BaselineCompiler_VisitToBooleanLogicalNot_Lambda,
        __args_2: *mut Label,
        __args_3: Label_Distance,
    ) {
        __Cr___invoke_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_88_0791a(
            __args, __args_2, __args_3,
        );
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_349_36d18(
        __args: *mut BaselineCompiler_VisitLogicalNot_Lambda,
        __args_2: *mut Label,
        __args_3: Label_Distance,
    ) {
        __Cr___invoke_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_88_968a6(
            __args, __args_2, __args_3,
        );
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_349_a125b(
        __args: *mut BaselineCompiler_VisitTestReferenceEqual_Lambda,
        __args_2: *mut Label,
        __args_3: Label_Distance,
    ) {
        __Cr___invoke_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_88_4db3d(
            __args, __args_2, __args_3,
        );
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_349_89b84(
        __args: *mut BaselineCompiler_VisitTestNull_Lambda,
        __args_2: *mut Label,
        __args_3: Label_Distance,
    ) {
        __Cr___invoke_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_88_3a540(
            __args, __args_2, __args_3,
        );
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_349_53f21(
        __args: *mut BaselineCompiler_VisitTestUndefined_Lambda,
        __args_2: *mut Label,
        __args_3: Label_Distance,
    ) {
        __Cr___invoke_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_88_f1e5c(
            __args, __args_2, __args_3,
        );
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_f64(
        __args: *mut LazyCompileDispatcher_ScheduleIdleTaskFromAnyThread_Lambda,
        __args_2: f64,
    ) {
        __invoke_Lambda_ref_f64(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_LiveRange_ptr_Lambda_ref_LiveRange_ptr_ref_349_6b0d8(
        __args: *mut LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3439,
        __args_2: *mut LiveRange,
    ) {
        __Cr___invoke_Lambda_ref_LiveRange_ptr_Lambda_ref_LiveRange_ptr_ref_88_28d26(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_LiveRange_ptr_Lambda_ref_LiveRange_ptr_ref_349_bfe1a(
        __args: *mut LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3452,
        __args_2: *mut LiveRange,
    ) {
        __Cr___invoke_Lambda_ref_LiveRange_ptr_Lambda_ref_LiveRange_ptr_ref_88_772d3(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_8d54(
        __args: *mut EscapeAnalysis_ctor_Lambda,
        __args_2: *mut Node,
        __args_3: *mut EffectGraphReducer_Reduction,
    ) {
        __invoke_Lambda_ref_b449(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_349_4d37f(
        __args: *mut InstanceSizeWithMinSlack_Lambda,
        __args_2: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        __Cr___invoke_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_88_afcf4(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_349_e7f66(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeStartsWith_Lambda,
        __args_2: TNode_Number,
    ) {
        __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_3f8b3(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_349_3e1bd(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1190,
        __args_2: TNode_Number,
    ) {
        __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_0ae59(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_349_34add(
        __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeForEach_Lambda,
        __args_2: TNode_Number,
    ) {
        __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_dd22a(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_349_a1c50(
        __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1842,
        __args_2: TNode_Number,
    ) {
        __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_b654b(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_349_8cbcc(
        __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1982,
        __args_2: TNode_Number,
    ) {
        __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_d5bfe(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_349_98cc8(
        __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2143,
        __args_2: TNode_Number,
    ) {
        __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_4bff3(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_cbbc(
        __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2168,
        __args_2: TNode_Number,
        __args_3: *mut TNode<Object>,
    ) {
        __invoke_Lambda_ref_c018(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_349_f70b5(
        __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeMap_Lambda,
        __args_2: TNode_Number,
    ) {
        __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_85cb4(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_12bd(
        __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFilter_Lambda,
        __args_2: TNode_Number,
        __args_3: *mut TNode<Object>,
    ) {
        __invoke_Lambda_ref_f4ef(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_349_e84f3(
        __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFind_Lambda,
        __args_2: TNode_Number,
    ) {
        __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_1dd06(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_349_87639(
        __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeEverySome_Lambda,
        __args_2: TNode_Number,
    ) {
        __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_2ea4f(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_2c892(
        __args: *mut PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2887,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_48035(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_72a7a(
        __args: *mut PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2932,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_57711(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_349_47f20(
        __args: *mut PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2934,
        __args_2: TNode<Object>,
    ) {
        __invoke_Lambda_ref_TNode_Object(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_24ae8(
        __args: *mut JSCallReducerAssembler_ThrowIfNotCallable_Lambda,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_0a340(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_349_67171(
        __args: *mut JSCallReducerAssembler_ctor_Lambda,
        __args_2: *mut Node,
    ) {
        __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_a8d59(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_349_1c35b(
        __args: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4063,
        __args_2: *mut Node,
    ) {
        __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_94e51(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_349_31375(
        __args: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4085,
        __args_2: *mut Node,
    ) {
        __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_ace8a(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_349_42ac7(
        __args: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4169,
        __args_2: *mut Node,
    ) {
        __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_9dbbd(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_349_47997(
        __args: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4336,
        __args_2: *mut Node,
    ) {
        __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_19bf8(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_38154(
        __args: *mut JSTypedLowering_ReduceJSStoreContext_Lambda_1759,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_78122(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_c992b(
        __args: *mut JSTypedLowering_ReduceJSStoreContext_Lambda_1763,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_0030b(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_51857(
        __args: *mut JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1767,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_ff915(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_e077a(
        __args: *mut JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1772,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_59e80(__args);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_OpIndex_Type_ref(
        __args: *mut TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_415,
        __args_2: OpIndex,
        __args_3: *const Type,
    ) {
        __invoke_Lambda_ref_OpIndex_Type_ref(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_4ba6(
        __args: *mut GetPrivateMembers_Lambda_314,
        __args_2: VariableMode,
        __args_3: Handle<String_>,
        __args_4: Handle<Object>,
    ) {
        __invoke_Lambda_ref_ec36(__args, __args_2, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_34d5(
        __args: *mut GetPrivateMembers_Lambda_359,
        __args_2: VariableMode,
        __args_3: Handle<String_>,
        __args_4: Handle<Object>,
    ) {
        __invoke_Lambda_ref_28fe(__args, __args_2, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_349_a7cda(
        __args: *mut Debug_ClearAllBreakPoints_Lambda,
        __args_2: Handle<DebugInfo>,
    ) {
        __Cr___invoke_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_88_b8337(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_349_40464(
        __args: *mut Debug_RemoveAllCoverageInfos_Lambda,
        __args_2: Handle<DebugInfo>,
    ) {
        __Cr___invoke_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_88_f3a21(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_349_f1d9d(
        __args: *mut Debug_ClearAllDebuggerHints_Lambda,
        __args_2: Handle<DebugInfo>,
    ) {
        __Cr___invoke_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_88_1ad4f(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_PromiseHandler(
        __args: *mut Debug_OnException_Lambda,
        __args_2: Isolate_PromiseHandler,
    ) {
        __invoke_Lambda_ref_PromiseHandler(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_ef4aa(
        __args: *mut GlobalHandles_PostGarbageCollectionProcessing_Lambda,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_003ce(__args);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_44b2(
        __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2835,
        __args_2: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        __invoke_Lambda_ref_118e(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_b892(
        __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2864,
        __args_2: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        __invoke_Lambda_ref_20e5(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_b2f7(
        __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2875,
        __args_2: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        __invoke_Lambda_ref_07b9(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_7d7f(
        __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2896,
        __args_2: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        __invoke_Lambda_ref_67d2(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_136c(
        __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2911,
        __args_2: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        __invoke_Lambda_ref_a18f(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_a734(
        __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2925,
        __args_2: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        __invoke_Lambda_ref_a5af(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_8434(
        __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2968,
        __args_2: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        __invoke_Lambda_ref_b4ca(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_23c4(
        __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2976,
        __args_2: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        __invoke_Lambda_ref_f809(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_9459(
        __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2988,
        __args_2: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        __invoke_Lambda_ref_b203(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_2dd6(
        __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3000,
        __args_2: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        __invoke_Lambda_ref_72f7(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_4a3e(
        __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3021,
        __args_2: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        __invoke_Lambda_ref_9aa2(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_7658(
        __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3042,
        __args_2: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        __invoke_Lambda_ref_efe9(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_0894(
        __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3063,
        __args_2: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        __invoke_Lambda_ref_c3a3(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_64a6(
        __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3102,
        __args_2: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        __invoke_Lambda_ref_1bc0(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_1fe4(
        __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3121,
        __args_2: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        __invoke_Lambda_ref_860c(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_b2d5(
        __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3130,
        __args_2: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        __invoke_Lambda_ref_530e(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_f8b2(
        __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3138,
        __args_2: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        __invoke_Lambda_ref_bbb3(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_f50b(
        __args: *mut MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3301,
        __args_2: Tagged_HeapObject,
        __args_3: CompressedObjectSlot,
        __args_4: Tagged_HeapObject,
    ) {
        __invoke_Lambda_ref_e54f(__args, __args_2, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_145c(
        __args: *mut MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3372,
        __args_2: Tagged_HeapObject,
        __args_3: CompressedObjectSlot,
        __args_4: Tagged_HeapObject,
    ) {
        __invoke_Lambda_ref_fd50(__args, __args_2, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_752f(
        __args: *mut MarkCompactCollector_FlushSFI_Lambda,
        __args_2: Tagged_HeapObject,
        __args_3: CompressedObjectSlot,
        __args_4: Tagged_HeapObject,
    ) {
        __invoke_Lambda_ref_267e(__args, __args_2, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_14ee(
        __args: *mut MarkCompactCollector_ClearFlushedJsFunctions_Lambda,
        __args_2: Tagged_HeapObject,
        __args_3: CompressedObjectSlot,
        __args_4: Tagged_HeapObject,
    ) {
        __invoke_Lambda_ref_91be(__args, __args_2, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_616d(
        __args: *mut MarkCompactCollector_ProcessJSWeakRefs_Lambda,
        __args_2: Tagged_HeapObject,
        __args_3: CompressedObjectSlot,
        __args_4: Tagged_HeapObject,
    ) {
        __invoke_Lambda_ref_f03a(__args, __args_2, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_f14e8(
        __args: *mut MemoryMeasurement_ScheduleReportingTask_Lambda,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_a1c6f(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_2fe45(__args: *mut MemoryMeasurement_ScheduleGCTask_Lambda) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_d753b(__args);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_099d(
        __args: *mut ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222,
        __args_2: Tagged_HeapObject,
        __args_3: CompressedObjectSlot,
        __args_4: Tagged_HeapObject,
    ) {
        __invoke_Lambda_ref_eb35(__args, __args_2, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_bd1c(
        __args: *mut V8ConsoleMessageStorage_addMessage_Lambda,
        __args_2: *mut V8InspectorSessionImpl,
    ) {
        __invoke_Lambda_ref_27a8(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_a1fe(
        __args: *mut V8ConsoleMessageStorage_clear_Lambda,
        __args_2: *mut V8InspectorSessionImpl,
    ) {
        __invoke_Lambda_ref_c8ed(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_f927(__args: *mut V8Console_Profile_Lambda, __args_2: *mut V8InspectorSessionImpl) {
        __invoke_Lambda_ref_7552(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_319f(
        __args: *mut V8Console_ProfileEnd_Lambda,
        __args_2: *mut V8InspectorSessionImpl,
    ) {
        __invoke_Lambda_ref_2f93(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_6367(
        __args: *mut V8Debugger_disable_Lambda,
        __args_2: *mut V8InspectorSessionImpl,
    ) {
        __invoke_Lambda_ref_3f8f(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_5480(
        __args: *mut V8Debugger_captureStackTrace_Lambda,
        __args_2: *mut V8InspectorSessionImpl,
    ) {
        __invoke_Lambda_ref_081a(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_f109(
        __args: *mut V8Debugger_quitMessageLoopIfAgentsFinishedInstrumentation_Lambda,
        __args_2: *mut V8InspectorSessionImpl,
    ) {
        __invoke_Lambda_ref_93e8(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_02a5(
        __args: *mut V8Debugger_handleProgramBreak_Lambda_528,
        __args_2: *mut V8InspectorSessionImpl,
    ) {
        __invoke_Lambda_ref_cfd4(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_b40c(
        __args: *mut V8Debugger_handleProgramBreak_Lambda_552,
        __args_2: *mut V8InspectorSessionImpl,
    ) {
        __invoke_Lambda_ref_98dc(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_0193(
        __args: *mut V8Debugger_handleProgramBreak_Lambda_564,
        __args_2: *mut V8InspectorSessionImpl,
    ) {
        __invoke_Lambda_ref_c540(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_648b(
        __args: *mut V8Debugger_handleProgramBreak_Lambda_574,
        __args_2: *mut V8InspectorSessionImpl,
    ) {
        __invoke_Lambda_ref_972f(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_d1fe(
        __args: *mut V8Debugger_ScriptCompiled_Lambda,
        __args_2: *mut V8InspectorSessionImpl,
    ) {
        __invoke_Lambda_ref_44ae(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_541f(
        __args: *mut V8Debugger_BreakOnInstrumentation_Lambda_670,
        __args_2: *mut V8InspectorSessionImpl,
    ) {
        __invoke_Lambda_ref_bf0f(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_06fa(
        __args: *mut V8Debugger_BreakOnInstrumentation_Lambda_680,
        __args_2: *mut V8InspectorSessionImpl,
    ) {
        __invoke_Lambda_ref_5d69(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_a90e(
        __args: *mut V8Debugger_BreakOnInstrumentation_Lambda_699,
        __args_2: *mut V8InspectorSessionImpl,
    ) {
        __invoke_Lambda_ref_bfb1(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_399f(
        __args: *mut V8Debugger_IsFunctionBlackboxed_Lambda,
        __args_2: *mut V8InspectorSessionImpl,
    ) {
        __invoke_Lambda_ref_cb22(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_7387(
        __args: *mut V8Debugger_ShouldBeSkipped_Lambda,
        __args_2: *mut V8InspectorSessionImpl,
    ) {
        __invoke_Lambda_ref_ca6c(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_867f(
        __args: *mut V8Debugger_ShouldEnterFunction_Lambda,
        __args_2: *mut V8InspectorSessionImpl,
    ) {
        __invoke_Lambda_ref_ee40(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_2ecd(
        __args: *mut V8InspectorImpl_contextCreated_Lambda,
        __args_2: *mut V8InspectorSessionImpl,
    ) {
        __invoke_Lambda_ref_6157(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_32d2(
        __args: *mut V8InspectorImpl_contextCollected_Lambda,
        __args_2: *mut V8InspectorSessionImpl,
    ) {
        __invoke_Lambda_ref_f97d(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_1ada(
        __args: *mut V8InspectorImpl_resetContextGroup_Lambda,
        __args_2: *mut V8InspectorSessionImpl,
    ) {
        __invoke_Lambda_ref_4d2f(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_InspectedContext_ptr_Lambda_ref_InspectedContext_ptr_ref_349_bf14a(
        __args: *mut V8InspectorSessionImpl_discardInjectedScripts_Lambda,
        __args_2: *mut InspectedContext,
    ) {
        __Cr___invoke_Lambda_ref_InspectedContext_ptr_Lambda_ref_InspectedContext_ptr_ref_88_e8dd5(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_InspectedContext_ptr_Lambda_ref_InspectedContext_ptr_ref_349_08400(
        __args: *mut V8InspectorSessionImpl_releaseObjectGroup_Lambda,
        __args_2: *mut InspectedContext,
    ) {
        __Cr___invoke_Lambda_ref_InspectedContext_ptr_Lambda_ref_InspectedContext_ptr_ref_88_912b7(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_InspectedContext_ptr_Lambda_ref_InspectedContext_ptr_ref_349_b27a9(
        __args: *mut V8InspectorSessionImpl_setCustomObjectFormatterEnabled_Lambda,
        __args_2: *mut InspectedContext,
    ) {
        __Cr___invoke_Lambda_ref_InspectedContext_ptr_Lambda_ref_InspectedContext_ptr_ref_88_f92ae(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_InspectedContext_ptr_Lambda_ref_InspectedContext_ptr_ref_349_5d201(
        __args: *mut V8InspectorSessionImpl_reportAllContexts_Lambda,
        __args_2: *mut InspectedContext,
    ) {
        __Cr___invoke_Lambda_ref_InspectedContext_ptr_Lambda_ref_InspectedContext_ptr_ref_88_da085(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_InspectedContext_ptr_Lambda_ref_InspectedContext_ptr_ref_349_1168f(
        __args: *mut V8RuntimeAgentImpl_addBinding_Lambda,
        __args_2: *mut InspectedContext,
    ) {
        __Cr___invoke_Lambda_ref_InspectedContext_ptr_Lambda_ref_InspectedContext_ptr_ref_88_435da(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_1a7d(
        __args: *mut V8RuntimeAgentImpl_bindingCallback_Lambda,
        __args_2: *mut V8InspectorSessionImpl,
    ) {
        __invoke_Lambda_ref_d132(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_InspectedContext_ptr_Lambda_ref_InspectedContext_ptr_ref_349_6570e(
        __args: *mut V8RuntimeAgentImpl_restore_Lambda,
        __args_2: *mut InspectedContext,
    ) {
        __Cr___invoke_Lambda_ref_InspectedContext_ptr_Lambda_ref_InspectedContext_ptr_ref_88_f7eff(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_InspectedContext_ptr_Lambda_ref_InspectedContext_ptr_ref_349_f0675(
        __args: *mut V8RuntimeAgentImpl_reset_Lambda,
        __args_2: *mut InspectedContext,
    ) {
        __Cr___invoke_Lambda_ref_InspectedContext_ptr_Lambda_ref_InspectedContext_ptr_ref_88_55f91(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_Bytecode_OperandScale(
        __args: *mut Interpreter_Initialize_Lambda,
        __args_2: Bytecode,
        __args_3: OperandScale,
    ) {
        __invoke_Lambda_ref_Bytecode_OperandScale(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_349_89404(
        __args: *mut MapUpdater_CompleteInobjectSlackTracking_Lambda_475,
        __args_2: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        __Cr___invoke_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_88_0ce69(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_349_788e1(
        __args: *mut MapUpdater_CompleteInobjectSlackTracking_Lambda_493,
        __args_2: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        __Cr___invoke_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_88_6f78a(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_349_6eb01(
        __args: *mut Map_ComputeMinObjectSlack_Lambda,
        __args_2: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) {
        __Cr___invoke_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_88_8bfee(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_Handle_NativeContext(
        __args: *mut V8HeapExplorer_CollectTemporaryNativeContextTags_Lambda,
        __args_2: Handle<NativeContext>,
    ) {
        __invoke_Lambda_ref_Handle_NativeContext(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_da01(
        __args: *mut WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda,
        __args_2: shared_ptr<NativeModule, *mut NativeModule>,
    ) {
        __invoke_Lambda_ref_8bfa(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_acb5(
        __args: *mut WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda,
        __args_2: shared_ptr<NativeModule, *mut NativeModule>,
    ) {
        __invoke_Lambda_ref_4c16(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_fn_ref_Heap_ptr_usize_usize_bool(
        __args: Option<unsafe fn(*mut Heap, usize, usize, bool)>,
        __args_2: *mut Heap,
        __args_3: usize,
        __args_4: usize,
        __args_5: bool,
    ) {
        __invoke_fn_ref_T_T_T_T_88::<Heap, usize, usize, bool>(__args, __args_2, __args_3, __args_4, __args_5);
    }
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_654d(
    __args: *mut LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3366,
    __args_2: *mut TopLevelLiveRange,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_TopLevelLiveRange_ptr_Lambda_ref_TopLevelLiveRange_ptr_ref_341_f44d6(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_5cc4(
    __args: *mut LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3369,
    __args_2: *mut TopLevelLiveRange,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_TopLevelLiveRange_ptr_Lambda_ref_TopLevelLiveRange_ptr_ref_341_50889(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_InstanceType_Lambda_ref_InstanceType_ref_355_859e6(
    __args: *mut MapInference_AllOfInstanceTypesAre_Lambda,
    __args_2: InstanceType,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_InstanceType_Lambda_ref_InstanceType_ref_341_c3c47(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_InstanceType_Lambda_ref_InstanceType_ref_355_b3541(
    __args: *mut MapInference_AnyOfInstanceTypesAre_Lambda,
    __args_2: InstanceType,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_InstanceType_Lambda_ref_InstanceType_ref_341_527e7(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_02f1(
    __args: *mut PrintTurboshaftGraphForTurbolizer_Lambda_101,
    __args_2: *mut ostream,
    __args_3: *const Graph,
    __args_4: OpIndex,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__call_Lambda_ref_f0c4(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_cd75(
    __args: *mut PrintTurboshaftGraphForTurbolizer_Lambda_74,
    __args_2: *mut ostream,
    __args_3: *const Graph,
    __args_4: OpIndex,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__call_Lambda_ref_7779(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_1786(
    __args: *mut PrintTurboshaftGraphForTurbolizer_Lambda_82,
    __args_2: *mut ostream,
    __args_3: *const Graph,
    __args_4: OpIndex,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__call_Lambda_ref_ce7e(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_0dfe(
    __args: *mut PrintTurboshaftGraphForTurbolizer_Lambda_93,
    __args_2: *mut ostream,
    __args_3: *const Graph,
    __args_4: OpIndex,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__call_Lambda_ref_f56c(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_IsStaticFlag_Lambda_ref_IsStaticFlag_ref_355_1d6d5(
    __args: *mut GetPrivateMembers_Lambda_292,
    __args_2: IsStaticFlag,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_IsStaticFlag_Lambda_ref_IsStaticFlag_ref_341_72e79(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_IsStaticFlag_Lambda_ref_IsStaticFlag_ref_355_70e84(
    __args: *mut GetPrivateMembers_Lambda_295,
    __args_2: IsStaticFlag,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_IsStaticFlag_Lambda_ref_IsStaticFlag_ref_341_6cfcf(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_54dd(
    __args: *mut ScopeIterator_DeclaresLocals_Lambda,
    __args_2: DirectHandle<String_>,
    __args_3: DirectHandle<Object>,
    __args_4: ScopeIterator_ScopeType,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__call_Lambda_ref_dbef(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_b8f4(
    __args: *mut ScopeIterator_GetVariableInfo_Lambda,
    __args_2: DirectHandle<String_>,
    __args_3: DirectHandle<Object>,
    __args_4: ScopeIterator_ScopeType,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__call_Lambda_ref_3f79(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_8513(
    __args: *mut ScopeIterator_ScopeObject_Lambda,
    __args_2: DirectHandle<String_>,
    __args_3: DirectHandle<Object>,
    __args_4: ScopeIterator_ScopeType,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__call_Lambda_ref_e6c6(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_55bf(
    __args: *mut ScavengerCollector_CollectGarbage_Lambda_1873,
    __args_2: Tagged_HeapObject,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__call_Lambda_ref_Tagged_HeapObject(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_InstanceType_Lambda_ref_InstanceType_ref_355_a5aed(
    __args: *mut AllOfInstanceTypesAre_Lambda,
    __args_2: InstanceType,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_InstanceType_Lambda_ref_InstanceType_ref_341_2d5ca(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_const_i8_ptr(
    __args: *mut AvailableNumberingSystems_Lambda_2349,
    __args_2: *const i8,
) -> bool {
    __invoke_void_return_wrapper::<bool>::__Cr___call_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_341_24c09(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_f64_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_355_207f1(
    __args: *mut FloatOperationTyper_Add_Lambda<64>,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    __invoke_void_return_wrapper::<f64>::__Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_eee41(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_f64_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_355_0cf22(
    __args: *mut FloatOperationTyper_Subtract_Lambda<64>,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    __invoke_void_return_wrapper::<f64>::__Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_23c09(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_f64_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_355_bec4c(
    __args: *mut FloatOperationTyper_Multiply_Lambda<64>,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    __invoke_void_return_wrapper::<f64>::__Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_45e38(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_f64_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_355_494a3(
    __args: *mut FloatOperationTyper_Divide_Lambda<64>,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    __invoke_void_return_wrapper::<f64>::__Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_86b3a(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_f64_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_355_43874(
    __args: *mut FloatOperationTyper_Min_Lambda<64>,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    __invoke_void_return_wrapper::<f64>::__Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_55d9d(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_f64_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_355_75e49(
    __args: *mut FloatOperationTyper_Max_Lambda<64>,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    __invoke_void_return_wrapper::<f64>::__Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_4d253(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_f64_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_355_52bf7(
    __args: *mut FloatOperationTyper_Power_Lambda<64>,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    __invoke_void_return_wrapper::<f64>::__Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_bf284(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_f32_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_355_2604a(
    __args: *mut FloatOperationTyper_Add_Lambda<32>,
    __args_2: f32,
    __args_3: f32,
) -> f32 {
    __invoke_void_return_wrapper::<f32>::__Cr___call_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_341_a08b4(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_f32_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_355_d1cb3(
    __args: *mut FloatOperationTyper_Subtract_Lambda<32>,
    __args_2: f32,
    __args_3: f32,
) -> f32 {
    __invoke_void_return_wrapper::<f32>::__Cr___call_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_341_d662c(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_f32_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_355_a579e(
    __args: *mut FloatOperationTyper_Multiply_Lambda<32>,
    __args_2: f32,
    __args_3: f32,
) -> f32 {
    __invoke_void_return_wrapper::<f32>::__Cr___call_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_341_c9964(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_f32_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_355_c6f19(
    __args: *mut FloatOperationTyper_Divide_Lambda<32>,
    __args_2: f32,
    __args_3: f32,
) -> f32 {
    __invoke_void_return_wrapper::<f32>::__Cr___call_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_341_c3046(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_f32_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_355_309af(
    __args: *mut FloatOperationTyper_Min_Lambda<32>,
    __args_2: f32,
    __args_3: f32,
) -> f32 {
    __invoke_void_return_wrapper::<f32>::__Cr___call_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_341_7c0c1(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_f32_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_355_950c2(
    __args: *mut FloatOperationTyper_Max_Lambda<32>,
    __args_2: f32,
    __args_3: f32,
) -> f32 {
    __invoke_void_return_wrapper::<f32>::__Cr___call_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_341_e8916(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_f32_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_355_2dbfc(
    __args: *mut FloatOperationTyper_Power_Lambda<32>,
    __args_2: f32,
    __args_3: f32,
) -> f32 {
    __invoke_void_return_wrapper::<f32>::__Cr___call_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_341_d0fca(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_string_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_355_37977(
    ret: *mut string,
    __args: *mut AvailableCollations_Lambda,
    __args_2: *const i8,
) {
    __invoke_void_return_wrapper::<string>::__Cr___call_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_341_73d84(
        ret, __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_string_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_355_67a7d(
    ret: *mut string,
    __args: *mut AvailableNumberingSystems_Lambda_2345,
    __args_2: *const i8,
) {
    __invoke_void_return_wrapper::<string>::__Cr___call_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_341_58a58(
        ret, __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_a58b(
    ret: *mut result_c981,
    __args: *mut ToTemporalDurationRust_Lambda_2305,
    __args_2: basic_string_view<i8, char_traits_i8>,
) {
    __invoke_void_return_wrapper::<result_c981>::__Cr___call_Lambda_ref_string_view_Lambda_ref_string_view_ref_341_678a6(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_4c38(
    ret: *mut result_c981,
    __args: *mut ToTemporalDurationRust_Lambda_2309,
    __args_2: basic_string_view<u16, char_traits_u16>,
) {
    __invoke_void_return_wrapper::<result_c981>::__Cr___call_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_341_0bd49(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_de13(
    ret: *mut result_unique_ptr_Instant_TemporalError,
    __args: *mut ToTemporalInstant_Lambda_2402,
    __args_2: basic_string_view<i8, char_traits_i8>,
) {
    __invoke_void_return_wrapper::<result_unique_ptr_Instant_TemporalError>::__Cr___call_Lambda_ref_string_view_Lambda_ref_string_view_ref_341_23b42(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_ef74(
    ret: *mut result_unique_ptr_Instant_TemporalError,
    __args: *mut ToTemporalInstant_Lambda_2406,
    __args_2: basic_string_view<u16, char_traits_u16>,
) {
    __invoke_void_return_wrapper::<result_unique_ptr_Instant_TemporalError>::__Cr___call_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_341_4bc49(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_1dfd(
    ret: *mut result_d01c,
    __args: *mut ToTemporalDate_Lambda_2640,
    __args_2: basic_string_view<i8, char_traits_i8>,
) {
    __invoke_void_return_wrapper::<result_d01c>::__Cr___call_Lambda_ref_string_view_Lambda_ref_string_view_ref_341_03296(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_7483(
    ret: *mut result_d01c,
    __args: *mut ToTemporalDate_Lambda_2644,
    __args_2: basic_string_view<u16, char_traits_u16>,
) {
    __invoke_void_return_wrapper::<result_d01c>::__Cr___call_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_341_2b1a4(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_4f51(
    ret: *mut result_d01c,
    __args: *mut ToTemporalYearMonth_Lambda_2861,
    __args_2: basic_string_view<i8, char_traits_i8>,
) {
    __invoke_void_return_wrapper::<result_d01c>::__Cr___call_Lambda_ref_string_view_Lambda_ref_string_view_ref_341_9c43c(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_1ead(
    ret: *mut result_d01c,
    __args: *mut ToTemporalYearMonth_Lambda_2865,
    __args_2: basic_string_view<u16, char_traits_u16>,
) {
    __invoke_void_return_wrapper::<result_d01c>::__Cr___call_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_341_48980(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_867f(
    ret: *mut result_d01c,
    __args: *mut ToTemporalMonthDay_Lambda_3138,
    __args_2: basic_string_view<i8, char_traits_i8>,
) {
    __invoke_void_return_wrapper::<result_d01c>::__Cr___call_Lambda_ref_string_view_Lambda_ref_string_view_ref_341_7bbab(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_9799(
    ret: *mut result_d01c,
    __args: *mut ToTemporalMonthDay_Lambda_3142,
    __args_2: basic_string_view<u16, char_traits_u16>,
) {
    __invoke_void_return_wrapper::<result_d01c>::__Cr___call_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_341_682e5(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_fcb3(
    ret: *mut result_a482,
    __args: *mut ToTemporalDateTime_Lambda_2760,
    __args_2: basic_string_view<i8, char_traits_i8>,
) {
    __invoke_void_return_wrapper::<result_a482>::__Cr___call_Lambda_ref_string_view_Lambda_ref_string_view_ref_341_50828(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_bd50(
    ret: *mut result_a482,
    __args: *mut ToTemporalDateTime_Lambda_2764,
    __args_2: basic_string_view<u16, char_traits_u16>,
) {
    __invoke_void_return_wrapper::<result_a482>::__Cr___call_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_341_5c3da(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_73a0(
    ret: *mut result_03af,
    __args: *mut ToTemporalZonedDateTime_Lambda_3024,
    __args_2: basic_string_view<i8, char_traits_i8>,
) {
    __invoke_void_return_wrapper::<result_03af>::__Cr___call_Lambda_ref_string_view_Lambda_ref_string_view_ref_341_b98c2(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_daf5(
    ret: *mut result_03af,
    __args: *mut ToTemporalZonedDateTime_Lambda_3029,
    __args_2: basic_string_view<u16, char_traits_u16>,
) {
    __invoke_void_return_wrapper::<result_03af>::__Cr___call_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_341_16fd2(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_9c39(
    ret: *mut result_a136,
    __args: *mut ToTemporalTime_Lambda_2508,
    __args_2: basic_string_view<i8, char_traits_i8>,
) {
    __invoke_void_return_wrapper::<result_a136>::__Cr___call_Lambda_ref_string_view_Lambda_ref_string_view_ref_341_cbb85(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_b51f(
    ret: *mut result_a136,
    __args: *mut ToTemporalTime_Lambda_2512,
    __args_2: basic_string_view<u16, char_traits_u16>,
) {
    __invoke_void_return_wrapper::<result_a136>::__Cr___call_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_341_8bc18(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_ec08(
    ret: *mut result_OwnedRelativeTo_TemporalError,
    __args: *mut GetTemporalRelativeToOptionHandleUndefined_Lambda_3399,
    __args_2: basic_string_view<i8, char_traits_i8>,
) {
    __invoke_void_return_wrapper::<result_OwnedRelativeTo_TemporalError>::__Cr___call_Lambda_ref_string_view_Lambda_ref_string_view_ref_341_7f80f(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_0e8a(
    ret: *mut result_OwnedRelativeTo_TemporalError,
    __args: *mut GetTemporalRelativeToOptionHandleUndefined_Lambda_3404,
    __args_2: basic_string_view<u16, char_traits_u16>,
) {
    __invoke_void_return_wrapper::<result_OwnedRelativeTo_TemporalError>::__Cr___call_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_341_3c0e0(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_Handle_Object_Lambda_ref(
    __args: *mut AccessInfoFactory_ComputeAccessorDescriptorAccessInfo_Lambda,
) -> Handle<Object> {
    __invoke_void_return_wrapper::<Handle<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_0f0d7(__args)
}

#[inline]
pub unsafe fn __invoke_r_MaybeHandle_Map_a003(
    __args: *mut KeyedStoreIC_UpdateStoreElement_Lambda,
    __args_2: Handle<Map>,
) -> MaybeHandle<Map> {
    __invoke_void_return_wrapper::<MaybeHandle<Map>>::__call_Lambda_ref_Handle_Map(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Boolean_f95b(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2120,
    __args_2: TNode_Number,
) -> TNode<Boolean> {
    __invoke_void_return_wrapper::<TNode<Boolean>>::__Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_e6d55(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Boolean_5cd4(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2124,
    __args_2: TNode_Number,
) -> TNode<Boolean> {
    __invoke_void_return_wrapper::<TNode<Boolean>>::__Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_93b89(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Boolean_576b(
    __args: *mut JSCallReducerAssembler_ForZeroUntil_Lambda_305,
    __args_2: TNode_Number,
) -> TNode<Boolean> {
    __invoke_void_return_wrapper::<TNode<Boolean>>::__Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_9eb59(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Boolean_2e09(
    __args: *mut JSCallReducerAssembler_Forever_Lambda,
    __args_2: TNode_Number,
) -> TNode<Boolean> {
    __invoke_void_return_wrapper::<TNode<Boolean>>::__Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_dc1e0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Boolean_aed7(
    __args: *mut JSCallReducerAssembler_For1ZeroUntil_Lambda_389,
    __args_2: TNode_Number,
) -> TNode<Boolean> {
    __invoke_void_return_wrapper::<TNode<Boolean>>::__Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_dbbce(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Boolean_Lambda_ref_Lambda_ref_355_587d4(
    __args: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4339,
) -> TNode<Boolean> {
    __invoke_void_return_wrapper::<TNode<Boolean>>::__Cr___call_Lambda_ref_Lambda_ref_341_3095d(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Boolean_Lambda_ref_Lambda_ref_355_bf530(
    __args: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4340,
) -> TNode<Boolean> {
    __invoke_void_return_wrapper::<TNode<Boolean>>::__Cr___call_Lambda_ref_Lambda_ref_341_ac22c(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_407a4(
    __args: *mut JSGraphAssembler_JSCallRuntime1_Lambda,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_783d1(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_50af4(
    __args: *mut JSGraphAssembler_JSCallRuntime2_Lambda,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_74fc0(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_92d52(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1497,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_6e237(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_f6a69(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_2011,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_b6214(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_ed59e(
    __args: *mut JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5892,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_3885b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_f5497(
    __args: *mut JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5901,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_49737(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_71cba(
    __args: *mut PromiseBuiltinReducerAssembler_CallPromiseExecutor_Lambda,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_3ba9b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_78867(
    __args: *mut PromiseBuiltinReducerAssembler_CallPromiseReject_Lambda,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_b7276(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_4c680(
    __args: *mut JSCallReducerAssembler_JSCall2_Lambda,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_eeaf3(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_cd914(
    __args: *mut JSCallReducerAssembler_JSCall3_Lambda,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_eb770(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_11642(
    __args: *mut JSCallReducerAssembler_JSCall4_Lambda,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_433ee(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_0e412(
    __args: *mut JSCallReducerAssembler_CopyNode_Lambda,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_e76c6(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_3ad58(
    __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_1665,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_a08d7(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_7aa9d(
    __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_1666,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_175df(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_79ad1(
    __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1670,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_2ada4(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_09da4(
    __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1680,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_bd4a0(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_207fe(
    __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1685,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_43d12(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_404a2(
    __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1689,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_42256(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_1c240(
    __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1694,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_7827c(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_0d88c(
    __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1703,
) -> TNode<Object> {
    __invoke_void_return_wrapper::<TNode<Object>>::__Cr___call_Lambda_ref_Lambda_ref_341_860f8(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_c6488(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1252,
) -> TNode<String_> {
    __invoke_void_return_wrapper::<TNode<String_>>::__Cr___call_Lambda_ref_Lambda_ref_341_84593(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_b1e02(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1253,
) -> TNode<String_> {
    __invoke_void_return_wrapper::<TNode<String_>>::__Cr___call_Lambda_ref_Lambda_ref_341_69bf9(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_4d0a3(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1255,
) -> TNode<String_> {
    __invoke_void_return_wrapper::<TNode<String_>>::__Cr___call_Lambda_ref_Lambda_ref_341_bcc22(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_b29ab(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1261,
) -> TNode<String_> {
    __invoke_void_return_wrapper::<TNode<String_>>::__Cr___call_Lambda_ref_Lambda_ref_341_e7066(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_e4287(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1326,
) -> TNode<String_> {
    __invoke_void_return_wrapper::<TNode<String_>>::__Cr___call_Lambda_ref_Lambda_ref_341_85218(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_9c4a1(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1327,
) -> TNode<String_> {
    __invoke_void_return_wrapper::<TNode<String_>>::__Cr___call_Lambda_ref_Lambda_ref_341_7f2e4(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_1c02a(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1368,
) -> TNode<String_> {
    __invoke_void_return_wrapper::<TNode<String_>>::__Cr___call_Lambda_ref_Lambda_ref_341_4f15a(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_0f834(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1369,
) -> TNode<String_> {
    __invoke_void_return_wrapper::<TNode<String_>>::__Cr___call_Lambda_ref_Lambda_ref_341_a21c0(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_3861a(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_629,
) -> TNode<UintPtrT> {
    __invoke_void_return_wrapper::<TNode<UintPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_8c61f(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_ce7b4(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_678,
) -> TNode<UintPtrT> {
    __invoke_void_return_wrapper::<TNode<UintPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_3da38(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_06f3d(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_693,
) -> TNode<UintPtrT> {
    __invoke_void_return_wrapper::<TNode<UintPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_32d72(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_69ff5(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_694,
) -> TNode<UintPtrT> {
    __invoke_void_return_wrapper::<TNode<UintPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_39a17(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_ac338(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_700,
) -> TNode<UintPtrT> {
    __invoke_void_return_wrapper::<TNode<UintPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_65957(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_adb04(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_713,
) -> TNode<UintPtrT> {
    __invoke_void_return_wrapper::<TNode<UintPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_0e66a(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_1c723(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_718,
) -> TNode<UintPtrT> {
    __invoke_void_return_wrapper::<TNode<UintPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_23489(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_1a3c7(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_724,
) -> TNode<UintPtrT> {
    __invoke_void_return_wrapper::<TNode<UintPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_c95b5(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_59ed0(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_741,
) -> TNode<UintPtrT> {
    __invoke_void_return_wrapper::<TNode<UintPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_2b91b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_4e53a(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_746,
) -> TNode<UintPtrT> {
    __invoke_void_return_wrapper::<TNode<UintPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_7898d(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_816a3(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_752,
) -> TNode<UintPtrT> {
    __invoke_void_return_wrapper::<TNode<UintPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_bc707(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_82ce8(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_758,
) -> TNode<UintPtrT> {
    __invoke_void_return_wrapper::<TNode<UintPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_6a6ec(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_e24c9(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_773,
) -> TNode<UintPtrT> {
    __invoke_void_return_wrapper::<TNode<UintPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_54436(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_4f6bd(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_800,
) -> TNode<UintPtrT> {
    __invoke_void_return_wrapper::<TNode<UintPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_de03b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_86d42(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_814,
) -> TNode<UintPtrT> {
    __invoke_void_return_wrapper::<TNode<UintPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_45f8c(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_a0355(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_815,
) -> TNode<UintPtrT> {
    __invoke_void_return_wrapper::<TNode<UintPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_c2d5c(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_14e7d(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_837,
) -> TNode<UintPtrT> {
    __invoke_void_return_wrapper::<TNode<UintPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_6ff5d(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_9c121(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_850,
) -> TNode<UintPtrT> {
    __invoke_void_return_wrapper::<TNode<UintPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_5968d(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_24e67(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_854,
) -> TNode<UintPtrT> {
    __invoke_void_return_wrapper::<TNode<UintPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_4bed1(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_fcbe5(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_860,
) -> TNode<UintPtrT> {
    __invoke_void_return_wrapper::<TNode<UintPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_a22da(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_f0a30(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_877,
) -> TNode<UintPtrT> {
    __invoke_void_return_wrapper::<TNode<UintPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_5f09b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_50e6a(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_881,
) -> TNode<UintPtrT> {
    __invoke_void_return_wrapper::<TNode<UintPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_adab2(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_417a0(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_887,
) -> TNode<UintPtrT> {
    __invoke_void_return_wrapper::<TNode<UintPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_c9f4b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_65391(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_893,
) -> TNode<UintPtrT> {
    __invoke_void_return_wrapper::<TNode<UintPtrT>>::__Cr___call_Lambda_ref_Lambda_ref_341_65a35(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_a34c9(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1008,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_1ab64(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_22bee(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1009,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_81c67(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_8e2d9(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1129,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_f06b6(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_dab33(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1130,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_664fa(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_2c808(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1176,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_8cf28(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_458b3(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1177,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_e4d46(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_dc734(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1286,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_9fa4d(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_b22dc(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1287,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_eb6eb(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_d4d66(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1289,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_9a6de(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_8bda6(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1293,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_d17ee(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_60b8c(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1341,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_6d7d1(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_e2bcd(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1342,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_02f54(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_bef5f(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1349,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_3c719(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_0cbb1(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1350,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_05f0f(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_adf0b(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1359,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_08c23(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_36fa2(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1360,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_94a2f(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_a6d33(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1451,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_d8393(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_22697(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1452,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_25e5c(__args)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Number_7964(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2119,
    __args_2: TNode_Number,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_7819b(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Number_796d(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2123,
    __args_2: TNode_Number,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_844b7(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_3c5b0(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2762,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_255ae(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_5ef6a(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2766,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_9dc02(__args)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Number_3967(
    __args: *mut JSCallReducerAssembler_ForZeroUntil_Lambda_308,
    __args_2: TNode_Number,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_79ef9(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Number_ec15(
    __args: *mut JSCallReducerAssembler_For1ZeroUntil_Lambda_392,
    __args_2: TNode_Number,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_3a5d8(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_26df1(
    __args: *mut JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8729,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_1ace5(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_1e8f4(
    __args: *mut JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8730,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_4f68d(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_3147b(
    __args: *mut JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8819,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_4bfa8(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_4fdb0(
    __args: *mut JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8820,
) -> TNode_Number {
    __invoke_void_return_wrapper::<TNode_Number>::__Cr___call_Lambda_ref_Lambda_ref_341_ca359(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Word32T_Lambda_ref_Lambda_ref_355_85eb4(
    __args: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_927,
) -> TNode<Word32T> {
    __invoke_void_return_wrapper::<TNode<Word32T>>::__Cr___call_Lambda_ref_Lambda_ref_341_c2197(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Word32T_Lambda_ref_Lambda_ref_355_50de4(
    __args: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_939,
) -> TNode<Word32T> {
    __invoke_void_return_wrapper::<TNode<Word32T>>::__Cr___call_Lambda_ref_Lambda_ref_341_ef6f2(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Word32T_Lambda_ref_Lambda_ref_355_05258(
    __args: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_958,
) -> TNode<Word32T> {
    __invoke_void_return_wrapper::<TNode<Word32T>>::__Cr___call_Lambda_ref_Lambda_ref_341_ff000(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Word32T_Lambda_ref_Lambda_ref_355_eb9af(
    __args: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_964,
) -> TNode<Word32T> {
    __invoke_void_return_wrapper::<TNode<Word32T>>::__Cr___call_Lambda_ref_Lambda_ref_341_3e1fb(__args)
}

#[inline]
pub unsafe fn __invoke_r_Tagged_Smi_Lambda_ref_i32(
    __args: *mut DeoptimizationLiteral_Read_Lambda_142,
    __args_2: i32,
) -> Tagged_Smi {
    __invoke_void_return_wrapper::<Tagged_Smi>::__Cr___call_Lambda_ref_i32_Lambda_ref_i32_ref_341_8e783(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_r_dcad(
    __args: *mut Pipeline_NewCSLinkageCodeStubBuiltinCompilationJob_Lambda,
    __args_2: *mut Zone,
) -> *mut CallDescriptor {
    __invoke_void_return_wrapper::<*mut CallDescriptor>::__Cr___call_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_341_ff16b(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_4fc9(
    __args: *mut Pipeline_NewJSLinkageCodeStubBuiltinCompilationJob_Lambda,
    __args_2: *mut Zone,
) -> *mut CallDescriptor {
    __invoke_void_return_wrapper::<*mut CallDescriptor>::__Cr___call_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_341_c1787(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_b056(
    __args: *mut Pipeline_NewBytecodeHandlerCompilationJob_Lambda,
    __args_2: *mut Zone,
) -> *mut CallDescriptor {
    __invoke_void_return_wrapper::<*mut CallDescriptor>::__Cr___call_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_341_499e5(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_e4b4(
    __args: *mut Pipeline_NewBytecodeHandlerCompilationJobTSA_Lambda,
    __args_2: *mut Zone,
) -> *mut CallDescriptor {
    __invoke_void_return_wrapper::<*mut CallDescriptor>::__Cr___call_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_341_6b3cb(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_355_43d40(
    __args: *mut TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_414,
    __args_2: OpIndex,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_341_e0535(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_355_f0dcf(
    __args: *mut TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_245,
    __args_2: OpIndex,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_341_cd3d3(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_355_66704(
    __args: *mut TypeInferenceReducer_RefineTypesAfterBranch_Lambda_245<EmitProjectionReducer_511d>,
    __args_2: OpIndex,
) -> Type {
    __invoke_void_return_wrapper::<Type>::__Cr___call_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_341_0527f(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_d1601(
    __args: *mut MachineLoweringReducer_d739_ReduceNewArray_Lambda,
) -> V<WordWithBits<32>> {
    __invoke_void_return_wrapper_V_Word32_0::__Cr___call_Lambda_ref_Lambda_ref_341_a0186(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_60afc(
    __args: *mut MachineLoweringReducer_d739_ReduceDoubleArrayMinMax_Lambda,
) -> V<WordWithBits<32>> {
    __invoke_void_return_wrapper_V_Word32_0::__Cr___call_Lambda_ref_Lambda_ref_341_c4128(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_b56f8(
    __args: *mut MachineLoweringReducer_d739_CreateSubstring_Lambda_2904,
) -> V<WordWithBits<32>> {
    __invoke_void_return_wrapper_V_Word32_0::__Cr___call_Lambda_ref_Lambda_ref_341_052ce(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_184f9(
    __args: *mut MachineLoweringReducer_d739_CreateSubstring_Lambda_2915,
) -> V<WordWithBits<32>> {
    __invoke_void_return_wrapper_V_Word32_0::__Cr___call_Lambda_ref_Lambda_ref_341_cdcbb(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_d687e(
    __args: *mut MachineLoweringReducer_d739_ReduceStringLocaleCompareIntl_Lambda_3259,
) -> V<WordWithBits<32>> {
    __invoke_void_return_wrapper_V_Word32_0::__Cr___call_Lambda_ref_Lambda_ref_341_4d3d3(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_c755c(
    __args: *mut TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5818,
) -> V<WordWithBits<32>> {
    __invoke_void_return_wrapper_V_Word32_0::__Cr___call_Lambda_ref_Lambda_ref_341_1c3a5(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_9f3a3(
    __args: *mut TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5837,
) -> V<WordWithBits<32>> {
    __invoke_void_return_wrapper_V_Word32_0::__Cr___call_Lambda_ref_Lambda_ref_341_447c8(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_47f29(
    __args: *mut TurboshaftGraphBuildingInterface_ArrayFillImpl_Lambda,
) -> V<WordWithBits<32>> {
    __invoke_void_return_wrapper_V_Word32_0::__Cr___call_Lambda_ref_Lambda_ref_341_73e04(__args)
}

#[inline]
pub unsafe fn __invoke_r_BasicBlock_ptr_Lambda_ref(
    __args: *mut MaglevGraphBuilder_VisitJumpLoop_Lambda,
) -> *mut BasicBlock {
    __invoke_void_return_wrapper::<*mut BasicBlock>::__Cr___call_Lambda_ref_Lambda_ref_341_22b8b(__args)
}

#[inline]
pub unsafe fn __invoke_r_void_ptr_Lambda_ref_usize(
    __args: *mut BackingStore_Allocate_Lambda,
    __args_2: usize,
) -> *mut rt::c_void {
    __invoke_void_return_wrapper::<*mut rt::c_void>::__Cr___call_Lambda_ref_usize_Lambda_ref_usize_ref_341_f24c7(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_14172(__args: *mut CallOnce_1bec_Lambda) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_ac179(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_5a14e(__args: *mut CallOnce_Lambda) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_b80c6(__args);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_2f1a(
    __args: *mut BaselineCompiler_VisitToBooleanLogicalNot_Lambda,
    __args_2: *mut Label,
    __args_3: Label_Distance,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_349_b1294(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_8381(
    __args: *mut BaselineCompiler_VisitLogicalNot_Lambda,
    __args_2: *mut Label,
    __args_3: Label_Distance,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_349_36d18(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_6e7a(
    __args: *mut BaselineCompiler_VisitTestReferenceEqual_Lambda,
    __args_2: *mut Label,
    __args_3: Label_Distance,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_349_a125b(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_a006(
    __args: *mut BaselineCompiler_VisitTestNull_Lambda,
    __args_2: *mut Label,
    __args_3: Label_Distance,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_349_89b84(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_fdc0(
    __args: *mut BaselineCompiler_VisitTestUndefined_Lambda,
    __args_2: *mut Label,
    __args_3: Label_Distance,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_349_53f21(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_f64(
    __args: *mut LazyCompileDispatcher_ScheduleIdleTaskFromAnyThread_Lambda,
    __args_2: f64,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_f64(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_LiveRange_ptr_Lambda_ref_LiveRange_ptr_ref_355_42725(
    __args: *mut LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3439,
    __args_2: *mut LiveRange,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_LiveRange_ptr_Lambda_ref_LiveRange_ptr_ref_349_6b0d8(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_LiveRange_ptr_Lambda_ref_LiveRange_ptr_ref_355_3c62d(
    __args: *mut LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3452,
    __args_2: *mut LiveRange,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_LiveRange_ptr_Lambda_ref_LiveRange_ptr_ref_349_bfe1a(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_00ab(
    __args: *mut EscapeAnalysis_ctor_Lambda,
    __args_2: *mut Node,
    __args_3: *mut EffectGraphReducer_Reduction,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_8d54(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_355_9243c(
    __args: *mut InstanceSizeWithMinSlack_Lambda,
    __args_2: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_349_4d37f(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_355_99fad(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeStartsWith_Lambda,
    __args_2: TNode_Number,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_349_e7f66(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_355_a2d31(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1190,
    __args_2: TNode_Number,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_349_3e1bd(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_355_ec4cd(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeForEach_Lambda,
    __args_2: TNode_Number,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_349_34add(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_355_fa80f(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1842,
    __args_2: TNode_Number,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_349_a1c50(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_355_e7dc8(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1982,
    __args_2: TNode_Number,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_349_8cbcc(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_355_3937a(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2143,
    __args_2: TNode_Number,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_349_98cc8(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_0a7e(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2168,
    __args_2: TNode_Number,
    __args_3: *mut TNode<Object>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_cbbc(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_355_e948a(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeMap_Lambda,
    __args_2: TNode_Number,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_349_f70b5(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_9180(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFilter_Lambda,
    __args_2: TNode_Number,
    __args_3: *mut TNode<Object>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_12bd(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_355_4fb9c(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFind_Lambda,
    __args_2: TNode_Number,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_349_e84f3(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_355_c6327(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeEverySome_Lambda,
    __args_2: TNode_Number,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_349_87639(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_0f42a(
    __args: *mut PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2887,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_2c892(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_f7f83(
    __args: *mut PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2932,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_72a7a(__args);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_TNode_Object(
    __args: *mut PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2934,
    __args_2: TNode<Object>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_Object_Lambda_ref_TNode_Object_ref_349_47f20(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_20dc4(
    __args: *mut JSCallReducerAssembler_ThrowIfNotCallable_Lambda,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_24ae8(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_0d62a(
    __args: *mut JSCallReducerAssembler_ctor_Lambda,
    __args_2: *mut Node,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_349_67171(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_58885(
    __args: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4063,
    __args_2: *mut Node,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_349_1c35b(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_fed6e(
    __args: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4085,
    __args_2: *mut Node,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_349_31375(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_6953c(
    __args: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4169,
    __args_2: *mut Node,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_349_42ac7(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_9e99a(
    __args: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4336,
    __args_2: *mut Node,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_349_47997(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_02cdb(
    __args: *mut JSTypedLowering_ReduceJSStoreContext_Lambda_1759,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_38154(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_6d3ec(
    __args: *mut JSTypedLowering_ReduceJSStoreContext_Lambda_1763,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_c992b(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_b24ac(
    __args: *mut JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1767,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_51857(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_aef65(
    __args: *mut JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1772,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_e077a(__args);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_OpIndex_Type_ref(
    __args: *mut TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_415,
    __args_2: OpIndex,
    __args_3: *const Type,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_OpIndex_Type_ref(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_0e9e(
    __args: *mut GetPrivateMembers_Lambda_314,
    __args_2: VariableMode,
    __args_3: Handle<String_>,
    __args_4: Handle<Object>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_4ba6(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_3098(
    __args: *mut GetPrivateMembers_Lambda_359,
    __args_2: VariableMode,
    __args_3: Handle<String_>,
    __args_4: Handle<Object>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_34d5(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_355_f2934(
    __args: *mut Debug_ClearAllBreakPoints_Lambda,
    __args_2: Handle<DebugInfo>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_349_a7cda(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_355_32437(
    __args: *mut Debug_RemoveAllCoverageInfos_Lambda,
    __args_2: Handle<DebugInfo>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_349_40464(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_355_d110f(
    __args: *mut Debug_ClearAllDebuggerHints_Lambda,
    __args_2: Handle<DebugInfo>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_349_f1d9d(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_PromiseHandler(
    __args: *mut Debug_OnException_Lambda,
    __args_2: Isolate_PromiseHandler,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_PromiseHandler(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_fd7e0(
    __args: *mut GlobalHandles_PostGarbageCollectionProcessing_Lambda,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_ef4aa(__args);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_6890(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2835,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_44b2(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_ebd0(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2864,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_b892(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_fa14(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2875,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_b2f7(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_0c15(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2896,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_7d7f(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_dd4a(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2911,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_136c(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_8c03(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2925,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_a734(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_e704(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2968,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_8434(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_40b6(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2976,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_23c4(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_6a97(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2988,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_9459(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_d67f(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3000,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_2dd6(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_147e(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3021,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_4a3e(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_a04d(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3042,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_7658(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_fcc4(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3063,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_0894(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_c31d(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3102,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_64a6(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_34ce(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3121,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_1fe4(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_b6a8(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3130,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_b2d5(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_90ff(
    __args: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3138,
    __args_2: *mut ParallelItem,
    __args_3: *mut JobDelegate,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_f8b2(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_2f0d(
    __args: *mut MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3301,
    __args_2: Tagged_HeapObject,
    __args_3: CompressedObjectSlot,
    __args_4: Tagged_HeapObject,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_f50b(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_a56c(
    __args: *mut MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3372,
    __args_2: Tagged_HeapObject,
    __args_3: CompressedObjectSlot,
    __args_4: Tagged_HeapObject,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_145c(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_03fa(
    __args: *mut MarkCompactCollector_FlushSFI_Lambda,
    __args_2: Tagged_HeapObject,
    __args_3: CompressedObjectSlot,
    __args_4: Tagged_HeapObject,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_752f(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_05ac(
    __args: *mut MarkCompactCollector_ClearFlushedJsFunctions_Lambda,
    __args_2: Tagged_HeapObject,
    __args_3: CompressedObjectSlot,
    __args_4: Tagged_HeapObject,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_14ee(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_62aa(
    __args: *mut MarkCompactCollector_ProcessJSWeakRefs_Lambda,
    __args_2: Tagged_HeapObject,
    __args_3: CompressedObjectSlot,
    __args_4: Tagged_HeapObject,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_616d(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_eae51(
    __args: *mut MemoryMeasurement_ScheduleReportingTask_Lambda,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_f14e8(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_70dd9(
    __args: *mut MemoryMeasurement_ScheduleGCTask_Lambda,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_2fe45(__args);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_5f9d(
    __args: *mut ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222,
    __args_2: Tagged_HeapObject,
    __args_3: CompressedObjectSlot,
    __args_4: Tagged_HeapObject,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_099d(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_bc24(
    __args: *mut V8ConsoleMessageStorage_addMessage_Lambda,
    __args_2: *mut V8InspectorSessionImpl,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_bd1c(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_0b86(
    __args: *mut V8ConsoleMessageStorage_clear_Lambda,
    __args_2: *mut V8InspectorSessionImpl,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_a1fe(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_774c(
    __args: *mut V8Console_Profile_Lambda,
    __args_2: *mut V8InspectorSessionImpl,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_f927(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_d7f0(
    __args: *mut V8Console_ProfileEnd_Lambda,
    __args_2: *mut V8InspectorSessionImpl,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_319f(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_c0b8(
    __args: *mut V8Debugger_disable_Lambda,
    __args_2: *mut V8InspectorSessionImpl,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_6367(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_e706(
    __args: *mut V8Debugger_captureStackTrace_Lambda,
    __args_2: *mut V8InspectorSessionImpl,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_5480(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_2b62(
    __args: *mut V8Debugger_quitMessageLoopIfAgentsFinishedInstrumentation_Lambda,
    __args_2: *mut V8InspectorSessionImpl,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_f109(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_cfe9(
    __args: *mut V8Debugger_handleProgramBreak_Lambda_528,
    __args_2: *mut V8InspectorSessionImpl,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_02a5(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_5751(
    __args: *mut V8Debugger_handleProgramBreak_Lambda_552,
    __args_2: *mut V8InspectorSessionImpl,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_b40c(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_534d(
    __args: *mut V8Debugger_handleProgramBreak_Lambda_564,
    __args_2: *mut V8InspectorSessionImpl,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_0193(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_a08d(
    __args: *mut V8Debugger_handleProgramBreak_Lambda_574,
    __args_2: *mut V8InspectorSessionImpl,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_648b(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_4826(
    __args: *mut V8Debugger_ScriptCompiled_Lambda,
    __args_2: *mut V8InspectorSessionImpl,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_d1fe(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_7e11(
    __args: *mut V8Debugger_BreakOnInstrumentation_Lambda_670,
    __args_2: *mut V8InspectorSessionImpl,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_541f(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_2fc1(
    __args: *mut V8Debugger_BreakOnInstrumentation_Lambda_680,
    __args_2: *mut V8InspectorSessionImpl,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_06fa(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_d470(
    __args: *mut V8Debugger_BreakOnInstrumentation_Lambda_699,
    __args_2: *mut V8InspectorSessionImpl,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_a90e(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_503a(
    __args: *mut V8Debugger_IsFunctionBlackboxed_Lambda,
    __args_2: *mut V8InspectorSessionImpl,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_399f(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_96de(
    __args: *mut V8Debugger_ShouldBeSkipped_Lambda,
    __args_2: *mut V8InspectorSessionImpl,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_7387(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_eb06(
    __args: *mut V8Debugger_ShouldEnterFunction_Lambda,
    __args_2: *mut V8InspectorSessionImpl,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_867f(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_c04d(
    __args: *mut V8InspectorImpl_contextCreated_Lambda,
    __args_2: *mut V8InspectorSessionImpl,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_2ecd(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_8abb(
    __args: *mut V8InspectorImpl_contextCollected_Lambda,
    __args_2: *mut V8InspectorSessionImpl,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_32d2(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_8193(
    __args: *mut V8InspectorImpl_resetContextGroup_Lambda,
    __args_2: *mut V8InspectorSessionImpl,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_1ada(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_ac54(
    __args: *mut V8InspectorSessionImpl_discardInjectedScripts_Lambda,
    __args_2: *mut InspectedContext,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_InspectedContext_ptr_Lambda_ref_InspectedContext_ptr_ref_349_bf14a(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_a2ef(
    __args: *mut V8InspectorSessionImpl_releaseObjectGroup_Lambda,
    __args_2: *mut InspectedContext,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_InspectedContext_ptr_Lambda_ref_InspectedContext_ptr_ref_349_08400(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_4c57(
    __args: *mut V8InspectorSessionImpl_setCustomObjectFormatterEnabled_Lambda,
    __args_2: *mut InspectedContext,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_InspectedContext_ptr_Lambda_ref_InspectedContext_ptr_ref_349_b27a9(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_3570(
    __args: *mut V8InspectorSessionImpl_reportAllContexts_Lambda,
    __args_2: *mut InspectedContext,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_InspectedContext_ptr_Lambda_ref_InspectedContext_ptr_ref_349_5d201(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_2cc9(
    __args: *mut V8RuntimeAgentImpl_addBinding_Lambda,
    __args_2: *mut InspectedContext,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_InspectedContext_ptr_Lambda_ref_InspectedContext_ptr_ref_349_1168f(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_fed9(
    __args: *mut V8RuntimeAgentImpl_bindingCallback_Lambda,
    __args_2: *mut V8InspectorSessionImpl,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_1a7d(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_dcdc(
    __args: *mut V8RuntimeAgentImpl_restore_Lambda,
    __args_2: *mut InspectedContext,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_InspectedContext_ptr_Lambda_ref_InspectedContext_ptr_ref_349_6570e(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_996c(
    __args: *mut V8RuntimeAgentImpl_reset_Lambda,
    __args_2: *mut InspectedContext,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_InspectedContext_ptr_Lambda_ref_InspectedContext_ptr_ref_349_f0675(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_e61f(
    __args: *mut Interpreter_Initialize_Lambda,
    __args_2: Bytecode,
    __args_3: OperandScale,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_Bytecode_OperandScale(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_355_19669(
    __args: *mut MapUpdater_CompleteInobjectSlackTracking_Lambda_475,
    __args_2: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_349_89404(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_355_5ef46(
    __args: *mut MapUpdater_CompleteInobjectSlackTracking_Lambda_493,
    __args_2: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_349_788e1(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_355_9f5e2(
    __args: *mut Map_ComputeMinObjectSlack_Lambda,
    __args_2: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_349_6eb01(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_c0b1(
    __args: *mut V8HeapExplorer_CollectTemporaryNativeContextTags_Lambda,
    __args_2: Handle<NativeContext>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_Handle_NativeContext(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_14bb(
    __args: *mut WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda,
    __args_2: shared_ptr<NativeModule, *mut NativeModule>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_da01(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_1dec(
    __args: *mut WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda,
    __args_2: shared_ptr<NativeModule, *mut NativeModule>,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_acb5(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_fn_ref_35f4(
    __args: Option<unsafe fn(*mut Heap, usize, usize, bool)>,
    __args_2: *mut Heap,
    __args_3: usize,
    __args_4: usize,
    __args_5: bool,
) {
    __invoke_void_return_wrapper_void_1::__call_fn_ref_Heap_ptr_usize_usize_bool(
        __args, __args_2, __args_3, __args_4, __args_5,
    );
}
