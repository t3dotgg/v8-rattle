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

use crate::include::cppgc::persistent::BasicPersistent_MicrotaskQueue_1c92;
use crate::include::v8_internal::ExternalPointerTag;
use crate::include::v8_local_handle::MaybeLocal_Value;
use crate::include::v8_platform::JobDelegate;
use crate::include::v8_unwinder::MemoryRange;
use crate::lib::__algorithm::comp::{__equal_to, __less};
use crate::lib::__algorithm::ranges_max_element::__max_element_call_isize_array_ref_identity_less_Lambda;
use crate::lib::__algorithm::ranges_upper_bound::__upper_bound_call_7e34_Lambda;
use crate::lib::__functional::bind_front::{__bind_front_t_member_448a, __bind_front_t_member_4648};
use crate::lib::__functional::identity::{__identity, identity};
use crate::lib::__functional::operations::less;
use crate::lib::__functional::perfect_forward::{
    __perfect_forward_impl___bind_front_op_2092, __perfect_forward_impl___bind_front_op_7509,
};
use crate::lib::__memory::shared_ptr::{__Cr_shared_ptr_BackingStore_908c5, shared_ptr_NativeModule};
use crate::lib::__ostream::basic_ostream::ostream;
use crate::lib::__ranges::transform_view::{
    ranges_transform_view_iota_view_i32_i32_Lambda_5fc42, ranges_transform_view_iota_view_i32_i32_Lambda_7d220,
    ranges_transform_view_iota_view_i32_i32_Lambda_9a615,
};
use crate::lib::__type_traits::invoke::{__invoke_void_return_wrapper_bool_0, __invoke_void_return_wrapper_void_1};
use crate::lib::__utility::pair::pair_i32_i32;
use crate::lib::__variant::monostate::monostate;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::FormattedValue;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{result_03af,
result_OwnedRelativeTo_TemporalError, result_a136, result_a482, result_c981, result_d01c, result_unique_ptr_Instant_TemporalError};
use crate::lib::tuple::tuple;
use crate::lib::variant::{
    __alt_0_Ok__OwnedRelativeTo, __alt_0_Ok__string, __alt_0_Ok__unique_ptr_Duration, __alt_0_Ok__unique_ptr_Instant,
    __alt_0_Ok__unique_ptr_ParsedDate, __alt_0_Ok__unique_ptr_ParsedDateTime, __alt_0_Ok__unique_ptr_PlainDate,
    __alt_0_Ok__unique_ptr_PlainDateTime, __alt_0_Ok__unique_ptr_PlainMonthDay, __alt_0_Ok__unique_ptr_PlainTime,
    __alt_0_Ok__unique_ptr_PlainYearMonth, __alt_0_Ok__unique_ptr_Provider, __alt_0_Ok__unique_ptr_ZonedDateTime,
    __alt_0_cfa0, __alt_0_monostate, __alt_1_CompareOperationHint, __alt_2_BinaryOperationHint,
    __convert_to_bool_equal_to, __dtor_18ac___destroy_Lambda, __dtor_208a___destroy_Lambda,
    __dtor_217f___destroy_Lambda, __dtor_2379___destroy_Lambda, __dtor_37d9___destroy_Lambda,
    __dtor_5192___destroy_Lambda, __dtor_7ffd___destroy_Lambda, __dtor_8d8c___destroy_Lambda,
    __dtor_9234___destroy_Lambda, __dtor_92ab___destroy_Lambda, __dtor_9a8d___destroy_Lambda,
    __dtor_e400___destroy_Lambda, __dtor_f6d5___destroy_Lambda, __dtor_fdb0___destroy_Lambda,
    __variant___value_visitor___convert_to_bool_equal_to,
};
use crate::src::api::api::Isolate_RetryCustomAllocate_Lambda;
use crate::src::base::container_utils::{
    all_equal_Uses_Node_ptr_Lambda, all_equal_Vector_const_OpIndex_Lambda, all_of_Vector_const_bool_Lambda,
};
use crate::src::base::small_vector::SmallVector_OpIndex_1;
use crate::src::base::string_format::{
    FormattedStringPart_u32, FormattedStringPart_usize, impl__FormattedStringPart_i8_array_19ae7,
    impl__FormattedStringPart_i8_array_22504, impl__FormattedStringPart_i8_array_2ff66,
    impl__FormattedStringPart_i8_array_3188d, impl__FormattedStringPart_i8_array_4494f,
    impl__FormattedStringPart_i8_array_515a8, impl__FormattedStringPart_i8_array_5c014,
    impl__FormattedStringPart_i8_array_60473, impl__FormattedStringPart_i8_array_8ae2f,
    impl__FormattedStringPart_i8_array_a4f1a, impl__FormattedStringPart_i8_array_adb19,
    impl__FormattedStringPart_i8_array_c6431, impl__FormattedStringPart_i8_array_d024e,
    impl__FormattedStringPart_i8_array_d0ffb, impl__FormattedStringPart_i8_array_e1fce,
    impl__FormattedStringPart_i8_array_ec7eb,
};
use crate::src::baseline::baseline_compiler::{
    BaselineCompiler_TryEmitInlineSmiCompare_16_642_636_Lambda,
    BaselineCompiler_TryEmitInlineSmiCompare_17_652_645_Lambda,
    BaselineCompiler_TryEmitInlineSmiCompare_18_660_655_Lambda,
    BaselineCompiler_TryEmitInlineSmiCompare_19_668_657_Lambda,
    BaselineCompiler_TryEmitInlineSmiCompare_20_664_656_Lambda,
    BaselineCompiler_TryEmitInlineSmiCompare_21_672_658_Lambda, BaselineCompiler_VisitLogicalNot_Lambda,
    BaselineCompiler_VisitTestNull_Lambda, BaselineCompiler_VisitTestReferenceEqual_Lambda,
    BaselineCompiler_VisitTestUndefined_Lambda, BaselineCompiler_VisitToBooleanLogicalNot_Lambda,
};
use crate::src::builtins::builtins::Builtin;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::compiler::TurbofanCompilationJob;
use crate::src::codegen::label::{Label, Label_Distance};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{
    TNode_Boolean, TNode_Number, TNode_Object, TNode_Smi, TNode_String_, TNode_UintPtrT, TNode_Word32T,
};
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::{ExternalArrayType, IsStaticFlag, VariableMode};
use crate::src::common::operation::Operation;
use crate::src::compiler::access_info::AccessInfoFactory_ComputeAccessorDescriptorAccessInfo_Lambda;
use crate::src::compiler::backend::instruction::{
    Instruction, InstructionOperand, InstructionSequence_ComputeAssemblyOrder_Lambda, RpoNumber,
};
use crate::src::compiler::backend::instruction_scheduler::{
    InstructionScheduler_ScheduleGraphNode, InstructionScheduler_Schedule_Lambda_332,
    InstructionScheduler_Schedule_Lambda_338, InstructionScheduler_Schedule_Lambda_350,
    InstructionScheduler_SchedulingQueue_0_PopBestCandidate_0_Lambda_108,
    InstructionScheduler_SchedulingQueue_0_PopBestCandidate_1_Lambda_108,
    InstructionScheduler_SchedulingQueue_1_PopBestCandidate_1_Lambda_108,
};
use crate::src::compiler::backend::instruction_selector_impl::{CaseInfo, SwitchInfo_CasesSortedByValue_Lambda};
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
    MapRef, NameRef, ObjectData, OptionalObjectRef,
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
use crate::src::compiler::map_inference::{
    MapInference_AllOfInstanceTypesAre_Lambda, MapInference_AllOfInstanceTypesUnsafe_Lambda,
    MapInference_AnyOfInstanceTypesAre_Lambda, MapInference_AnyOfInstanceTypesUnsafe_Lambda,
    MapInference_RelyOnMapsHelper_Lambda,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::pipeline::{
    Pipeline_NewBytecodeHandlerCompilationJobTSA_Lambda, Pipeline_NewBytecodeHandlerCompilationJob_Lambda,
    Pipeline_NewCSLinkageCodeStubBuiltinCompilationJob_Lambda,
    Pipeline_NewJSLinkageCodeStubBuiltinCompilationJob_Lambda,
};
use crate::src::compiler::property_access_builder::PropertyAccessBuilder_TryFoldLoadConstantDataField_Lambda;
use crate::src::compiler::turbofan_graph::GraphDecorator;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_3260_WasmCallBuiltinThroughJumptable_WasmStringAsWtf16_Lambda,
    AssemblerOpInterface_8e3a_WasmCallBuiltinThroughJumptable_WasmStringAsWtf16_Lambda,
    Assembler_3cdf_SplitEdge_Lambda, Assembler_728f_SplitEdge_Lambda, Assembler_9a5c_SplitEdge_Lambda,
    Assembler_GraphVisitor_0103_SplitEdge_Lambda, Assembler_GraphVisitor_0a00_SplitEdge_Lambda,
    Assembler_GraphVisitor_1865_SplitEdge_Lambda, Assembler_GraphVisitor_18f2_SplitEdge_Lambda,
    Assembler_GraphVisitor_23d7_SplitEdge_Lambda, Assembler_GraphVisitor_242c_SplitEdge_Lambda,
    Assembler_GraphVisitor_46d9_SplitEdge_Lambda, Assembler_GraphVisitor_5b86_SplitEdge_Lambda,
    Assembler_GraphVisitor_7bc5_SplitEdge_Lambda, Assembler_GraphVisitor_8128_SplitEdge_Lambda,
    Assembler_GraphVisitor_81c9_SplitEdge_Lambda, Assembler_GraphVisitor_83cf_SplitEdge_Lambda,
    Assembler_GraphVisitor_9720_SplitEdge_Lambda, Assembler_GraphVisitor_9ab6_SplitEdge_Lambda,
    Assembler_GraphVisitor_SplitEdge_Lambda, Assembler_GraphVisitor_WasmRevecReducer_SplitEdge_Lambda,
    Assembler_GraphVisitor_WasmShuffleReducer_SplitEdge_Lambda, Assembler_GraphVisitor_a13d_SplitEdge_Lambda,
    Assembler_GraphVisitor_a18e_SplitEdge_Lambda, Assembler_GraphVisitor_ba3d_SplitEdge_Lambda,
    Assembler_GraphVisitor_bef9_SplitEdge_Lambda, Assembler_GraphVisitor_c1bf_SplitEdge_Lambda,
    Assembler_GraphVisitor_c47c_SplitEdge_Lambda, Assembler_GraphVisitor_e513_SplitEdge_Lambda,
    Assembler_ReschedulingReducer_GraphVisitor_SplitEdge_Lambda, Assembler_ee4f_SplitEdge_Lambda,
    ResolveAll_03ef_Lambda, ResolveAll_077c_Lambda, ResolveAll_1088_Lambda, ResolveAll_1563_Lambda,
    ResolveAll_18cd_Lambda, ResolveAll_1982_Lambda, ResolveAll_1a2d_Lambda, ResolveAll_33aa_Lambda,
    ResolveAll_344c_Lambda, ResolveAll_4247_Lambda, ResolveAll_4e1a_Lambda, ResolveAll_508f_Lambda,
    ResolveAll_50d4_Lambda, ResolveAll_50e4_Lambda, ResolveAll_6626_Lambda, ResolveAll_6f02_Lambda,
    ResolveAll_75ee_Lambda, ResolveAll_7ce5_Lambda, ResolveAll_7ea5_Lambda, ResolveAll_850a_Lambda,
    ResolveAll_88d3_Lambda, ResolveAll_8ce9_Lambda, ResolveAll_9097_Lambda, ResolveAll_929e_Lambda,
    ResolveAll_93ef_Lambda, ResolveAll_97a4_Lambda, ResolveAll_9922_Lambda, ResolveAll_9b77_Lambda,
    ResolveAll_a5ac_Lambda, ResolveAll_a7be_Lambda, ResolveAll_ab29_Lambda, ResolveAll_af50_Lambda,
    ResolveAll_b20e_Lambda, ResolveAll_b8f7_Lambda, ResolveAll_ba01_Lambda, ResolveAll_baf8_Lambda,
    ResolveAll_bd2b_Lambda, ResolveAll_d24a_Lambda, ResolveAll_d61b_Lambda, ResolveAll_d70a_Lambda,
    ResolveAll_dc3b_Lambda, ResolveAll_ddf0_Lambda, ResolveAll_ed5e_Lambda, ResolveAll_eebd_Lambda,
    ResolveAll_f399_Lambda, ResolveAll_f49e_Lambda, ResolveAll_f82e_Lambda, ResolveAll_ff8a_Lambda,
};
use crate::src::compiler::turboshaft::graph::{Block, Graph, Graph_BlockOf_Lambda_686, Graph_BlockOf_Lambda_691};
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::{
    IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253,
    IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_256,
};
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Float64_f64, ConstOrV_Smi_Tagged_Smi, ConstOrV_Word32_u32, ConstOrV_Word64_usize, OpIndex, V_4d42, V_Any,
    V_BigInt, V_Boolean, V_HeapObject, V_InternalizedString, V_Map, V_Number, V_Object, V_String_,
    V_Union_HeapNumber_Undefined, V_Union_Smi_HeapNumber_Undefined, V_WasmFuncRef, V_Word32,
};
use crate::src::compiler::turboshaft::machine_lowering_reducer::{
    MachineLoweringReducer_d739_CreateSubstring_Lambda_2904, MachineLoweringReducer_d739_CreateSubstring_Lambda_2915,
    MachineLoweringReducer_d739_ReduceDoubleArrayMinMax_Lambda, MachineLoweringReducer_d739_ReduceNewArray_Lambda,
    MachineLoweringReducer_d739_ReduceStringLocaleCompareIntl_Lambda_3259,
};
use crate::src::compiler::turboshaft::machine_optimization_reducer::{
    MachineOptimizationReducer_01f6_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_3d27_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_4207_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_421c_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_50fd_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_7662_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_7bc5_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_816a_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_9061_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_a85d_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_d5a1_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_de0b_TryMatchHeapObject_Lambda,
    MachineOptimizationReducer_fce5_TryMatchHeapObject_Lambda,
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
    TypeInferenceReducer_5838_Analyze_Lambda, TypeInferenceReducer_5838_RefineTypesAfterBranch_Lambda_245,
    TypeInferenceReducer_5838_RefineTypesAfterBranch_Lambda_246, TypeInferenceReducer_7c92_Analyze_Lambda,
    TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_245,
    TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_246,
};
use crate::src::compiler::turboshaft::typer::{
    FloatOperationTyper_32_Add_Lambda, FloatOperationTyper_32_Divide_Lambda, FloatOperationTyper_32_Max_Lambda,
    FloatOperationTyper_32_Min_Lambda, FloatOperationTyper_32_Multiply_Lambda, FloatOperationTyper_32_Power_Lambda,
    FloatOperationTyper_32_ProductSet_Lambda_496, FloatOperationTyper_32_ProductSet_Lambda_499,
    FloatOperationTyper_32_Set_Lambda_427, FloatOperationTyper_32_Set_Lambda_430,
    FloatOperationTyper_32_Subtract_Lambda, FloatOperationTyper_64_Add_Lambda, FloatOperationTyper_64_Divide_Lambda,
    FloatOperationTyper_64_Max_Lambda, FloatOperationTyper_64_Min_Lambda, FloatOperationTyper_64_Multiply_Lambda,
    FloatOperationTyper_64_Power_Lambda, FloatOperationTyper_64_ProductSet_Lambda_496,
    FloatOperationTyper_64_ProductSet_Lambda_499, FloatOperationTyper_64_Set_Lambda_427,
    FloatOperationTyper_64_Set_Lambda_430, FloatOperationTyper_64_Subtract_Lambda,
};
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::GetWindows_Lambda;
use crate::src::compiler::turboshaft::wasm_wrappers::{
    WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_675,
    WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_695,
};
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::{
    LazyCompileDispatcher_Job, LazyCompileDispatcher_ScheduleIdleTaskFromAnyThread_Lambda,
};
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::{
    OptimizingCompileInputQueue_FlushJobsForIsolate_Lambda, OptimizingCompileInputQueue_HasJobForIsolate_Lambda,
    OptimizingCompileInputQueue_Prioritize_Lambda_397, OptimizingCompileInputQueue_Prioritize_Lambda_407,
};
use crate::src::copies::base::iterator::{
    TupleIterator_1605_op_deref_Lambda, TupleIterator_1605_op_inc_Lambda,
    TupleIterator_const_MapRef_ptr_33e1_op_deref_Lambda, TupleIterator_const_MapRef_ptr_33e1_op_inc_Lambda,
};
use crate::src::copies::base::once::{CallOnce_1bec_Lambda, CallOnce_Lambda, CallOnce_StartupData_ptr_Lambda};
use crate::src::copies::lib::__algorithm::all_of::{
    __all_of_0405_Lambda, __all_of_0409_Lambda, __all_of_0b78_Lambda, __all_of_118d_Lambda, __all_of_2680_Lambda,
    __all_of_348a_Lambda, __all_of_3ba2_Lambda, __all_of_3e0a_Lambda, __all_of_4947_Lambda, __all_of_4a0b_Lambda,
    __all_of_58c5_Lambda, __all_of_590e_Lambda, __all_of_6cd4_Lambda, __all_of_6e47_Lambda, __all_of_6fb8_Lambda,
    __all_of_7852_Lambda, __all_of_7bf2_Lambda, __all_of_7e2e_Lambda, __all_of_818a_Lambda, __all_of_8dff_Lambda,
    __all_of_98ab_Lambda, __all_of_b3ae_Lambda, __all_of_c18d_Lambda, __all_of_const_bool_ptr_cca4_Lambda,
    __all_of_const_iterator_0c21_Lambda, __all_of_const_iterator_2549_Lambda, __all_of_const_iterator_45c4_Lambda,
    __all_of_const_iterator_467f_Lambda, __all_of_const_iterator_4895_Lambda, __all_of_const_iterator_5170_Lambda,
    __all_of_const_iterator_5bc8_Lambda, __all_of_const_iterator_afa3_Lambda, __all_of_const_iterator_b186_Lambda,
    __all_of_const_u8_ptr_35f3_Lambda, __all_of_const_u8_ptr_54e0_Lambda, __all_of_const_usize_ptr_c07f_Lambda,
    __all_of_d50d_Lambda, __all_of_e240_Lambda, __all_of_e494_Lambda, __all_of_f0c7_Lambda,
    __all_of_u32_ptr_u32_ptr_1c1a_Lambda, __all_of_u32_ptr_u32_ptr_81b5_Lambda, __all_of_u32_ptr_u32_ptr_8956_Lambda,
    __all_of_usize_ptr_a582_Lambda,
};
use crate::src::copies::lib::__algorithm::find::{
    __find_generic_0c27_Lambda, __find_generic_0f90_Lambda, __find_generic_1052_Lambda, __find_generic_18d6_Lambda,
    __find_generic_1ee7_Lambda, __find_generic_271c_Lambda, __find_generic_288f_Lambda, __find_generic_4597_Lambda,
    __find_generic_4c90_Lambda, __find_generic_50fb_Lambda, __find_generic_51b7_Lambda, __find_generic_63bb_Lambda,
    __find_generic_715b_Lambda, __find_generic_7cd6_Lambda, __find_generic_8c16_Lambda, __find_generic_8d26_Lambda,
    __find_generic_8d5b_Lambda, __find_generic_HeapBase_ptr_ptr_c2a6_Lambda,
    __find_generic_Isolate_ptr_ptr_9993_Lambda, __find_generic_Job_ptr_ptr_aa6a_Lambda,
    __find_generic_Node_ptr_ptr_3df7_Lambda, __find_generic_Sampler_ptr_ptr_fa7e_Lambda,
    __find_generic_String16_ptr_3d0d_Lambda, __find_generic_Zone_ptr_ptr_d928_Lambda, __find_generic_a597_Lambda,
    __find_generic_b779_Lambda, __find_generic_c35c_Lambda, __find_generic_const_MapRef_ptr_874b_Lambda,
    __find_generic_const_iterator_3e61_Lambda, __find_generic_const_u16_ptr_0182_Lambda,
    __find_generic_const_u16_ptr_f076_Lambda, __find_generic_const_u8_ptr_2342_Lambda,
    __find_generic_const_usize_ptr_6fe7_Lambda, __find_generic_dc94_Lambda, __find_generic_e422_Lambda,
    __find_generic_e70b_Lambda, __find_generic_fd94_Lambda, __find_generic_fn_ptr_fn_ptr_fn___identity_Lambda,
    __find_generic_string_ptr_acbf_Lambda, __find_generic_usize_ptr_9c99_Lambda,
};
use crate::src::copies::lib::__functional::operations::logical_not_usize;
use crate::src::copies::lib::__memory::unique_ptr::{
    unique_ptr_CompilationEventCallback, unique_ptr_CpuProfile, unique_ptr_HeapSnapshot,
    unique_ptr_array_PersistentNode_256,
};
use crate::src::copies::lib::__optional::optional::optional_Register;
use crate::src::copies::lib::__tree::__tree_const_iterator_const_Block_ptr_9e07;
use crate::src::copies::lib::__type_traits::integral_constant::{
    __Cr_integral_constant_Operand_0_01704, __Cr_integral_constant_Operand_0_073ae,
    __Cr_integral_constant_Operand_0_0fd61, __Cr_integral_constant_Operand_0_1a8fb,
    __Cr_integral_constant_Operand_0_23b62, __Cr_integral_constant_Operand_0_25fe5,
    __Cr_integral_constant_Operand_0_2b53e, __Cr_integral_constant_Operand_0_2cdf1,
    __Cr_integral_constant_Operand_0_30e22, __Cr_integral_constant_Operand_0_3236e,
    __Cr_integral_constant_Operand_0_3a810, __Cr_integral_constant_Operand_0_3b4b2,
    __Cr_integral_constant_Operand_0_3e3bb, __Cr_integral_constant_Operand_0_3edd5,
    __Cr_integral_constant_Operand_0_3f4e1, __Cr_integral_constant_Operand_0_3fc58,
    __Cr_integral_constant_Operand_0_419ab, __Cr_integral_constant_Operand_0_47f22,
    __Cr_integral_constant_Operand_0_48856, __Cr_integral_constant_Operand_0_4a1bf,
    __Cr_integral_constant_Operand_0_4b42c, __Cr_integral_constant_Operand_0_4c48d,
    __Cr_integral_constant_Operand_0_5054b, __Cr_integral_constant_Operand_0_56ad1,
    __Cr_integral_constant_Operand_0_57e32, __Cr_integral_constant_Operand_0_5fb1a,
    __Cr_integral_constant_Operand_0_62aba, __Cr_integral_constant_Operand_0_6adcc,
    __Cr_integral_constant_Operand_0_6ba44, __Cr_integral_constant_Operand_0_6da46,
    __Cr_integral_constant_Operand_0_6db59, __Cr_integral_constant_Operand_0_6dd5a,
    __Cr_integral_constant_Operand_0_7ad3d, __Cr_integral_constant_Operand_0_7dfd6,
    __Cr_integral_constant_Operand_0_82928, __Cr_integral_constant_Operand_0_82ada,
    __Cr_integral_constant_Operand_0_87995, __Cr_integral_constant_Operand_0_8dd96,
    __Cr_integral_constant_Operand_0_93b07, __Cr_integral_constant_Operand_0_9ed80,
    __Cr_integral_constant_Operand_0_a71af, __Cr_integral_constant_Operand_0_b7636,
    __Cr_integral_constant_Operand_0_bfeeb, __Cr_integral_constant_Operand_0_c009e,
    __Cr_integral_constant_Operand_0_cb9df, __Cr_integral_constant_Operand_0_d2d18,
    __Cr_integral_constant_Operand_0_d4803, __Cr_integral_constant_Operand_0_e04f6,
    __Cr_integral_constant_Operand_0_e142f, __Cr_integral_constant_Operand_0_e2c40,
    __Cr_integral_constant_Operand_0_e618b, __Cr_integral_constant_Operand_0_e8e77,
    __Cr_integral_constant_Operand_0_ea09a, __Cr_integral_constant_Operand_0_f111e,
    __Cr_integral_constant_Operand_0_f49ce, __Cr_integral_constant_Operand_0_fa2a4,
    __Cr_integral_constant_Operand_10_1614e, __Cr_integral_constant_Operand_10_bb25b,
    __Cr_integral_constant_Operand_11_1a069, __Cr_integral_constant_Operand_11_4a447,
    __Cr_integral_constant_Operand_1_034f9, __Cr_integral_constant_Operand_1_1d35c,
    __Cr_integral_constant_Operand_1_2595e, __Cr_integral_constant_Operand_1_2831b,
    __Cr_integral_constant_Operand_1_2cf43, __Cr_integral_constant_Operand_1_35e36,
    __Cr_integral_constant_Operand_1_3d933, __Cr_integral_constant_Operand_1_4050f,
    __Cr_integral_constant_Operand_1_418fa, __Cr_integral_constant_Operand_1_479cc,
    __Cr_integral_constant_Operand_1_48df3, __Cr_integral_constant_Operand_1_4af44,
    __Cr_integral_constant_Operand_1_4f3ee, __Cr_integral_constant_Operand_1_5ee1c,
    __Cr_integral_constant_Operand_1_60e12, __Cr_integral_constant_Operand_1_67e68,
    __Cr_integral_constant_Operand_1_69609, __Cr_integral_constant_Operand_1_6c66f,
    __Cr_integral_constant_Operand_1_75611, __Cr_integral_constant_Operand_1_758e2,
    __Cr_integral_constant_Operand_1_77354, __Cr_integral_constant_Operand_1_78841,
    __Cr_integral_constant_Operand_1_84dd7, __Cr_integral_constant_Operand_1_86524,
    __Cr_integral_constant_Operand_1_94f19, __Cr_integral_constant_Operand_1_96421,
    __Cr_integral_constant_Operand_1_9a2f8, __Cr_integral_constant_Operand_1_a291a,
    __Cr_integral_constant_Operand_1_a8ae3, __Cr_integral_constant_Operand_1_ad654,
    __Cr_integral_constant_Operand_1_b82ee, __Cr_integral_constant_Operand_1_b94e0,
    __Cr_integral_constant_Operand_1_bc771, __Cr_integral_constant_Operand_1_c6201,
    __Cr_integral_constant_Operand_1_c9cef, __Cr_integral_constant_Operand_1_cbb11,
    __Cr_integral_constant_Operand_1_d52c1, __Cr_integral_constant_Operand_1_d7452,
    __Cr_integral_constant_Operand_1_e2104, __Cr_integral_constant_Operand_1_ec36b,
    __Cr_integral_constant_Operand_1_ed09c, __Cr_integral_constant_Operand_1_f44d1,
    __Cr_integral_constant_Operand_1_f4ee0, __Cr_integral_constant_Operand_2_003ec,
    __Cr_integral_constant_Operand_2_05c73, __Cr_integral_constant_Operand_2_0dd4e,
    __Cr_integral_constant_Operand_2_3408f, __Cr_integral_constant_Operand_2_34f1c,
    __Cr_integral_constant_Operand_2_3c1fb, __Cr_integral_constant_Operand_2_414b4,
    __Cr_integral_constant_Operand_2_4557d, __Cr_integral_constant_Operand_2_4daa1,
    __Cr_integral_constant_Operand_2_626f3, __Cr_integral_constant_Operand_2_77ae8,
    __Cr_integral_constant_Operand_2_7f1db, __Cr_integral_constant_Operand_2_84f80,
    __Cr_integral_constant_Operand_2_a857b, __Cr_integral_constant_Operand_2_a88ca,
    __Cr_integral_constant_Operand_2_b90f2, __Cr_integral_constant_Operand_2_ba331,
    __Cr_integral_constant_Operand_2_f5827, __Cr_integral_constant_Operand_2_faca5,
    __Cr_integral_constant_Operand_3_1877b, __Cr_integral_constant_Operand_3_5046a,
    __Cr_integral_constant_Operand_3_77bb1, __Cr_integral_constant_Operand_3_91644,
    __Cr_integral_constant_Operand_3_975d4, __Cr_integral_constant_Operand_3_b9fde,
    __Cr_integral_constant_Operand_3_c2ec6, __Cr_integral_constant_Operand_3_f2816,
    __Cr_integral_constant_Operand_4_27986, __Cr_integral_constant_Operand_4_4e736,
    __Cr_integral_constant_Operand_4_87536, __Cr_integral_constant_Operand_4_a7044,
    __Cr_integral_constant_Operand_4_d2893, __Cr_integral_constant_Operand_4_f0553,
    __Cr_integral_constant_Operand_4_f6283, __Cr_integral_constant_Operand_5_35f80,
    __Cr_integral_constant_Operand_5_45252, __Cr_integral_constant_Operand_5_7f29e,
    __Cr_integral_constant_Operand_5_95683, __Cr_integral_constant_Operand_5_aad88,
    __Cr_integral_constant_Operand_5_c4008, __Cr_integral_constant_Operand_5_cb703,
    __Cr_integral_constant_Operand_6_3e766, __Cr_integral_constant_Operand_6_90c0a,
    __Cr_integral_constant_Operand_6_c5074, __Cr_integral_constant_Operand_6_c6997,
    __Cr_integral_constant_Operand_6_e2148, __Cr_integral_constant_Operand_7_87eb5,
    __Cr_integral_constant_Operand_7_89e57, __Cr_integral_constant_Operand_8_17634,
    __Cr_integral_constant_Operand_8_77a1d, __Cr_integral_constant_Operand_9_0b1e2,
    __Cr_integral_constant_Operand_9_39746, integral_constant_Operand_12, integral_constant_Operand_13,
    integral_constant_Operand_14, integral_constant_Operand_15, integral_constant_Operand_16,
    integral_constant_Operand_17, integral_constant_Operand_18, integral_constant_Operand_19,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_const_Node_ptr_FieldInfo_6db4b, __Cr_pair_fn_void_ptr_77475, __Cr_pair_fn_void_ptr_b2c61,
    __Cr_pair_span_const_u8_member_022b3, __Cr_pair_span_const_u8_member_1a949, __Cr_pair_span_const_u8_member_1bc98,
    __Cr_pair_span_const_u8_member_220ec, __Cr_pair_span_const_u8_member_5423f, __Cr_pair_span_const_u8_member_f376f,
    pair_InstanceType_MapRef, pair_String16_5977, pair_const_Node_ptr_89b7, pair_const_usize_u32,
    pair_const_void_ptr_const_void_ptr, pair_i32_Node_ptr, pair_i32_V8StackTraceId, pair_span_const_u8_f2cd,
    pair_span_const_u8_span_const_u8, pair_u32_i32, pair_u32_u32,
};
use crate::src::copies::lib::array::{
    array_i8_108, array_i8_110, array_i8_34, array_i8_38, array_i8_53, array_i8_56, array_i8_58, array_i8_73,
    array_i8_78, array_i8_93,
};
use crate::src::copies::lib::span::{span_const_i8, span_const_u8};
use crate::src::copies::lib::string_view::u16string_view;
use crate::src::copies::lib::tuple::{
    tuple_8ce3, tuple_Block_ptr_ref_Block_ptr_ref, tuple_Label_ptr, tuple_Label_ptr_ZoneVector_u8,
    tuple_MapRef_ref_OptionalObjectRef_ref, tuple_StandardCharacterSet_Label_ptr, tuple_StandardCharacterSet_u32,
    tuple_V_BigInt, tuple_V_Boolean, tuple_V_Float64, tuple_V_HeapObject, tuple_V_InternalizedString, tuple_V_Map,
    tuple_V_Number, tuple_V_Object, tuple_V_Object_V_Word32_V_Word32, tuple_V_Object_V_Word64_V_Word32, tuple_V_Smi,
    tuple_V_String_, tuple_V_Union_HeapNumber_Undefined, tuple_V_Union_Smi_HeapNumber_Undefined, tuple_V_WasmFuncRef,
    tuple_V_Word32, tuple_V_Word32_V_Word32, tuple_V_Word64, tuple_ValueNode_ptr_i32, tuple_i16, tuple_i16_Label_ptr,
    tuple_i16_i16_3642, tuple_i16_i16_586d, tuple_i16_i16_8909, tuple_i16_i16_const_u8_ptr_i32_u32_u32,
    tuple_i16_i16_u16_3bcd, tuple_i16_i16_u16_50c0, tuple_i16_i16_u16_i32_318b, tuple_i16_i16_u16_i32_u32_u32,
    tuple_i16_i16_u16_u16_381b, tuple_i16_i16_u16_u16_i32_u32_u32, tuple_i16_i16_u16_u32_186c,
    tuple_i16_i16_u16_u32_i32_u32_u32, tuple_i16_i16_u32_u32_35e8, tuple_i16_i16_u32_u32_5949, tuple_i16_i32_Label_ptr,
    tuple_i16_i32_u32, tuple_i16_u32, tuple_u16, tuple_u16_Label_ptr, tuple_u16_StackCheckFlag, tuple_u16_i16,
    tuple_u16_i32, tuple_u16_i32_Label_ptr, tuple_u16_i32_u32, tuple_u16_u16, tuple_u16_u16_Label_ptr,
    tuple_u16_u16_u16_Label_ptr, tuple_u16_u16_u16_u32, tuple_u16_u16_u32, tuple_u16_u32, tuple_u16_u32_Label_ptr,
    tuple_u16_u32_u32, tuple_u32, tuple_u32_Label_ptr, tuple_u32_const_u8_ptr, tuple_u32_u32, tuple_u32_u32_Label_ptr,
    tuple_u32_u32_u32,
};
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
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
    HashKey_Hash_8f1e, HashKey_Hash_8f59, HashKey_Hash_901d, HashKey_Hash_9160, HashKey_Hash_9445, HashKey_Hash_986c,
    HashKey_Hash_9909, HashKey_Hash_9963, HashKey_Hash_9987, HashKey_Hash_9ab0, HashKey_Hash_9b15, HashKey_Hash_9f32,
    HashKey_Hash_Abort_ptr_1_0, HashKey_Hash_AllocationBlock_ptr_1_0, HashKey_Hash_ArgumentsElements_ptr_1_0,
    HashKey_Hash_ArgumentsLength_ptr_1_0, HashKey_Hash_AssertInt32_ptr_1_0, HashKey_Hash_AssertPeeled_ptr_1_0,
    HashKey_Hash_AssertRangeFloat64_ptr_1_0, HashKey_Hash_AssertRangeInt32_ptr_1_0, HashKey_Hash_AssumeMap_ptr_1_0,
    HashKey_Hash_AssumeType_ptr_1_0, HashKey_Hash_BasicBlock_ptr_1_0, HashKey_Hash_BigIntCompare_ptr_1_0,
    HashKey_Hash_BigIntNegate_ptr_1_0, HashKey_Hash_BlockIndex_BlockIndex_1_0, HashKey_Hash_Block_ptr_1_0,
    HashKey_Hash_BranchIfJSReceiver_ptr_1_0, HashKey_Hash_BranchIfSmi_ptr_1_0, HashKey_Hash_CallBuiltin_ptr_1_0,
    HashKey_Hash_CallForwardVarargs_ptr_1_0, HashKey_Hash_CallKnownBuiltin_ptr_1_0,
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
    HashKey_Hash_DeoptFrame_ptr_1_0, HashKey_Hash_Deopt_ptr_1_0, HashKey_Hash_FastCreateClosure_ptr_1_0,
    HashKey_Hash_Float64Abs_ptr_1_0, HashKey_Hash_Float64Add_ptr_1_0, HashKey_Hash_Float64Compare_ptr_1_0,
    HashKey_Hash_Float64Constant_ptr_1_0, HashKey_Hash_Float64Divide_ptr_1_0, HashKey_Hash_Float64Exponentiate_ptr_1_0,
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
    HashKey_Hash_InlinedAllocation_ptr_1_0, HashKey_Hash_Int32Add_ptr_1_0, HashKey_Hash_Int32BitwiseAnd_ptr_1_0,
    HashKey_Hash_Int32BitwiseNot_ptr_1_0, HashKey_Hash_Int32BitwiseOr_ptr_1_0, HashKey_Hash_Int32BitwiseXor_ptr_1_0,
    HashKey_Hash_Int32Compare_ptr_1_0, HashKey_Hash_Int32Constant_ptr_1_0, HashKey_Hash_Int32Decrement_ptr_1_0,
    HashKey_Hash_Int32Divide_ptr_1_0, HashKey_Hash_Int32Increment_ptr_1_0, HashKey_Hash_Int32Multiply_ptr_1_0,
    HashKey_Hash_Int32ShiftLeft_ptr_1_0, HashKey_Hash_Int32ShiftRight_ptr_1_0, HashKey_Hash_Int32Subtract_ptr_1_0,
    HashKey_Hash_Int32ToBoolean_ptr_1_0, HashKey_Hash_Int32ToNumber_ptr_1_0, HashKey_Hash_Int32ToString_ptr_1_0,
    HashKey_Hash_Int32ToUint8Clamped_ptr_1_0, HashKey_Hash_IntPtrConstant_ptr_1_0,
    HashKey_Hash_IntPtrToBoolean_ptr_1_0, HashKey_Hash_IntPtrToNumber_ptr_1_0, HashKey_Hash_Isolate_ptr_1_0,
    HashKey_Hash_JumpLoop_ptr_1_0, HashKey_Hash_Jump_ptr_1_0, HashKey_Hash_LoadContextSlot_ptr_1_0,
    HashKey_Hash_LoadDictionaryField_ptr_1_0, HashKey_Hash_LoadEnumCacheLength_ptr_1_0,
    HashKey_Hash_LoadFloat64_ptr_1_0, HashKey_Hash_LoadGlobal_ptr_1_0, HashKey_Hash_LoadInt32_ptr_1_0,
    HashKey_Hash_LoadNamedGeneric_ptr_1_0, HashKey_Hash_LogicalNot_ptr_1_0, HashKey_Hash_MapPrototypeGet_ptr_1_0,
    HashKey_Hash_MigrateMapIfNeeded_ptr_1_0, HashKey_Hash_NewConsString_ptr_1_0, HashKey_Hash_NormalPage_ptr_1_0,
    HashKey_Hash_NumberToString_ptr_1_0, HashKey_Hash_ObjectField_ObjectField_1_0, HashKey_Hash_ObjectIsArray_ptr_1_0,
    HashKey_Hash_OpIndex_OpIndex_1_0, HashKey_Hash_ProcessWasmArgument_ptr_1_0, HashKey_Hash_RegisterInput_ptr_1_0,
    HashKey_Hash_RestLength_ptr_1_0, HashKey_Hash_Retain_ptr_1_0, HashKey_Hash_Return_ptr_1_0,
    HashKey_Hash_ReturnedValue_ptr_1_0, HashKey_Hash_RootConstant_ptr_1_0, HashKey_Hash_SetKeyedGeneric_ptr_1_0,
    HashKey_Hash_SetNamedGeneric_ptr_1_0, HashKey_Hash_SetPendingMessage_ptr_1_0, HashKey_Hash_SetPrototypeHas_ptr_1_0,
    HashKey_Hash_SmiConstant_ptr_1_0, HashKey_Hash_SmiToString_ptr_1_0, HashKey_Hash_StoreFloat64_ptr_1_0,
    HashKey_Hash_StoreGlobal_ptr_1_0, HashKey_Hash_StoreInt32_ptr_1_0, HashKey_Hash_StoreMap_ptr_1_0,
    HashKey_Hash_StoreSmiContextCell_ptr_1_0, HashKey_Hash_StringAt_ptr_1_0, HashKey_Hash_StringConcat_ptr_1_0,
    HashKey_Hash_StringEqual_ptr_1_0, HashKey_Hash_StringIndexOf_ptr_1_0, HashKey_Hash_StringLength_ptr_1_0,
    HashKey_Hash_StringSlice_ptr_1_0, HashKey_Hash_StringSubstring_ptr_1_0, HashKey_Hash_Switch_ptr_1_0,
    HashKey_Hash_TaggedEqual_ptr_1_0, HashKey_Hash_TaggedIndexConstant_ptr_1_0, HashKey_Hash_TaggedNotEqual_ptr_1_0,
    HashKey_Hash_TestInstanceOf_ptr_1_0, HashKey_Hash_TestTypeOf_ptr_1_0, HashKey_Hash_TestUndetectable_ptr_1_0,
    HashKey_Hash_ThrowIfNotCallable_ptr_1_0, HashKey_Hash_Throw_ptr_1_0, HashKey_Hash_ToBooleanLogicalNot_ptr_1_0,
    HashKey_Hash_ToBoolean_ptr_1_0, HashKey_Hash_ToName_ptr_1_0, HashKey_Hash_ToNumberOrNumeric_ptr_1_0,
    HashKey_Hash_ToObject_ptr_1_0, HashKey_Hash_ToString_ptr_1_0, HashKey_Hash_Trap_ptr_1_0,
    HashKey_Hash_TrustedConstant_ptr_1_0, HashKey_Hash_Uint32Constant_ptr_1_0, HashKey_Hash_Uint32ToNumber_ptr_1_0,
    HashKey_Hash_UnsafeInt32ToUint32_ptr_1_0, HashKey_Hash_UnsafeSmiTagFloat64_ptr_1_0,
    HashKey_Hash_UnsafeSmiTagInt32_ptr_1_0, HashKey_Hash_UnsafeSmiTagIntPtr_ptr_1_0,
    HashKey_Hash_UnsafeSmiTagUint32_ptr_1_0, HashKey_Hash_UnsafeSmiUntag_ptr_1_0,
    HashKey_Hash_UnwrapStringWrapper_ptr_1_0, HashKey_Hash_UpdateJSArrayLength_ptr_1_0,
    HashKey_Hash_V_None__V_None__1_0, HashKey_Hash_V_String__V_String__1_0, HashKey_Hash_ValueNode_ptr_1_0,
    HashKey_Hash_WeakMapPrototypeGet_ptr_1_0, HashKey_Hash_a21e, HashKey_Hash_a3fd, HashKey_Hash_a507,
    HashKey_Hash_a900, HashKey_Hash_a94a, HashKey_Hash_a9dc, HashKey_Hash_ab4e, HashKey_Hash_ae49, HashKey_Hash_b218,
    HashKey_Hash_b365, HashKey_Hash_b3e4, HashKey_Hash_b739, HashKey_Hash_bfcc, HashKey_Hash_c041, HashKey_Hash_c3d4,
    HashKey_Hash_c614, HashKey_Hash_c6c4, HashKey_Hash_c6f9, HashKey_Hash_c7bb, HashKey_Hash_c8af, HashKey_Hash_cbeb,
    HashKey_Hash_cd65, HashKey_Hash_cde9, HashKey_Hash_cf4b, HashKey_Hash_const_AllocateOp_ptr_1_0,
    HashKey_Hash_const_AstRawString_ptr_1_0, HashKey_Hash_const_BasicBlock_ptr_1_0,
    HashKey_Hash_const_Instruction_ptr_1_0, HashKey_Hash_const_NodeBase_ptr_1_0, HashKey_Hash_const_PackNode_ptr_1_0,
    HashKey_Hash_d36a, HashKey_Hash_d3cf, HashKey_Hash_d3ea, HashKey_Hash_d6f9, HashKey_Hash_d7d3, HashKey_Hash_db35,
    HashKey_Hash_dd00, HashKey_Hash_dd82, HashKey_Hash_df4c, HashKey_Hash_e132, HashKey_Hash_e137, HashKey_Hash_e1b1,
    HashKey_Hash_e2a5, HashKey_Hash_e4ff, HashKey_Hash_e533, HashKey_Hash_e8bf, HashKey_Hash_e9e4, HashKey_Hash_ea4a,
    HashKey_Hash_eade, HashKey_Hash_eafa, HashKey_Hash_ecd3, HashKey_Hash_ed95, HashKey_Hash_ef4b, HashKey_Hash_ef65,
    HashKey_Hash_f08b, HashKey_Hash_f44b, HashKey_Hash_f4e9, HashKey_Hash_f6d3, HashKey_Hash_f7a3, HashKey_Hash_f7d6,
    HashKey_Hash_fa41, HashKey_Hash_fb54, HashKey_Hash_ff0f, HashKey_Hash_ff29, HashKey_Hash_i32_i32_1_0,
    HashKey_Hash_u32_u32_1_0, HashKey_Hash_usize_usize_1_0, HashKey_Hasher_93d2,
    HashKey_Hasher_Tagged_ExternalString_0_8, HashKey_Hasher_Tagged_HeapObject_0_8, HashKey_Hasher_Tagged_JSObject_0_8,
    HashKey_Hasher_Tagged_String__0_8, HashKey_Hasher_c28c, HashKey_StringHash_string_view_1_0, HashKey_d413,
    HashKey_d41a, HashKey_e0ec, container_internal_HashKey_Hash_HeapObjectHeader_ptr_1_0_a17f6,
    container_internal_HashKey_Hash_HeapObjectHeader_ptr_1_0_d32be,
    container_internal_HashKey_Hash_LoadTaggedField_ptr_1_0_1c3a4,
    container_internal_HashKey_Hash_LoadTaggedField_ptr_1_0_a034f, container_internal_HashKey_Hash_Phi_ptr_1_0_63fad,
    container_internal_HashKey_Hash_Phi_ptr_1_0_700d5, container_internal_HashKey_Hash_VirtualObject_ptr_1_0_18328,
    container_internal_HashKey_Hash_VirtualObject_ptr_1_0_9145d,
};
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
use crate::src::flags::flags::{FindFlagByPointer_Lambda, GetFlagByName_Lambda};
use crate::src::flags::flags_impl::Flag;
use crate::src::handles::global_handles::GlobalHandles_PostGarbageCollectionProcessing_Lambda;
use crate::src::handles::handles::{
    DirectHandle_DebugInfo, DirectHandle_NativeContext, DirectHandle_Object, DirectHandle_String_, Handle_DebugInfo,
    Handle_FeedbackVector, Handle_Map, Handle_NativeContext, Handle_Object, Handle_String_,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_JSArray, MaybeDirectHandle_String_, MaybeHandle_Map};
use crate::src::handles::traced_handles::ConservativeTracedHandlesNodeScanner_TryFindNode_Lambda;
use crate::src::heap::allocation_observer::{
    AllocationCounter_AllocationObserverCounter, AllocationCounter_InvokeAllocationObservers_Lambda,
    AllocationCounter_RemoveAllocationObserver_Lambda,
};
use crate::src::heap::base::worklist::Worklist_Tagged_HeapObject_64_Local;
use crate::src::heap::cppgc_internal::free_list::{FreeList_Entry, FreeList_IsEmpty_Lambda};
use crate::src::heap::cppgc_internal::heap_base::{HeapBase, MoveListener};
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
    PrepareForSweepVisitor_VisitNormalPageSpace_Lambda_932, Sweeper_SweeperImpl_FinishIfOutOfWork_Lambda,
    Sweeper_SweepingOnMutatorThreadObserver, SweepingState,
};
use crate::src::heap::factory_base::{
    FactoryBase_Factory_NewJSDispatchHandle_Lambda, FactoryBase_LocalFactory_NewJSDispatchHandle_Lambda,
};
use crate::src::heap::gc_callbacks::{
    GCCallbacksInSafepoint_CallbackData, GCCallbacksInSafepoint_FindCallback_Lambda, GCCallbacks_CallbackData,
    GCCallbacks_FindCallback_Lambda, GCRootsProvider,
};
use crate::src::heap::heap::{
    Heap, HeapObjectAllocationTracker, Heap_AllocateExternalBackingStore_Lambda, Heap_CollectGarbageWithRetry_Lambda,
};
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
    MemoryPool_PoolImpl_PooledPage_ReleaseUpTo_Lambda, MemoryPool_PoolImpl_PooledVirtualMemory_ReleaseUpTo_Lambda,
    MemoryPool_PooledVirtualMemory, PooledPage,
};
use crate::src::heap::mutable_page::MutablePage;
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
use crate::src::inspector::v8_heap_profiler_agent_impl::V8HeapProfilerAgentImpl_HeapSnapshotTask;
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
use crate::src::json::json_parser::{
    JsonParser_u16_GetNextNonWhitespaceToken_Lambda, JsonParser_u16_ScanJsonPropertyKey_Lambda,
    JsonParser_u8_GetNextNonWhitespaceToken_Lambda, JsonParser_u8_ScanJsonPropertyKey_Lambda,
};
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::code_events::LogEventListener;
use crate::src::maglev::maglev_assembler::{
    MaglevAssembler, MaglevAssembler_ValueIsCompressed, MapCompare, PushArgumentsForBuiltin_41fe_Lambda,
    PushArgumentsForBuiltin_8678_Lambda, PushArgumentsForBuiltin_a8a4_Lambda, PushArgumentsForBuiltin_ae4c_Lambda,
    PushArgumentsForBuiltin_c05e_Lambda, PushArgumentsForBuiltin_ede6_Lambda, PushArgumentsForBuiltin_f8fd_Lambda,
    ZoneLabelRef,
};
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_cse::{
    HashNode_038f_Lambda, HashNode_21b5_Lambda, HashNode_3e7f_Lambda, HashNode_4151_Lambda, HashNode_42db_Lambda,
    HashNode_577b_Lambda, HashNode_AssertEscapeAnalysisElided_Lambda, HashNode_AssertInt32_Lambda,
    HashNode_AssertPeeled_Lambda, HashNode_AssertRangeFloat64_Lambda, HashNode_AssertRangeInt32_Lambda,
    HashNode_BigIntBinaryOperation_Lambda, HashNode_BigIntCompare_Lambda, HashNode_BigIntNegate_Lambda,
    HashNode_BuiltinStringFromCharCode_Lambda, HashNode_ChangeFloat64ToHoleyFloat64_Lambda,
    HashNode_ChangeInt32ToFloat64_Lambda, HashNode_ChangeInt32ToHoleyFloat64_Lambda,
    HashNode_ChangeIntPtrToFloat64_Lambda, HashNode_ChangeUint32ToFloat64_Lambda,
    HashNode_ChangeUint32ToHoleyFloat64_Lambda, HashNode_CheckConstructResult_Lambda,
    HashNode_CheckDerivedConstructResult_Lambda, HashNode_CheckDetectableCallable_Lambda,
    HashNode_CheckDynamicValue_Lambda, HashNode_CheckFloat64IsSmi_Lambda, HashNode_CheckFloat64SameValue_Lambda,
    HashNode_CheckHeapObject_Lambda, HashNode_CheckHoleyFloat64IsSmi_Lambda, HashNode_CheckInstanceType_Lambda,
    HashNode_CheckInt32Condition_Lambda, HashNode_CheckInt32IsSmi_Lambda, HashNode_CheckIntPtrIsSmi_Lambda,
    HashNode_CheckJSDataViewBounds_Lambda, HashNode_CheckJSReceiverOrNullOrUndefined_Lambda,
    HashNode_CheckNotHole_Lambda, HashNode_CheckNotUndefined_Lambda, HashNode_CheckNumber_Lambda,
    HashNode_CheckSmi_Lambda, HashNode_CheckStringOrOddball_Lambda, HashNode_CheckStringOrStringWrapper_Lambda,
    HashNode_CheckString_Lambda, HashNode_CheckSymbol_Lambda, HashNode_CheckTypedArrayBounds_Lambda,
    HashNode_CheckUint32IsSmi_Lambda, HashNode_CheckValueEqualsInt32_Lambda, HashNode_CheckValueEqualsString_Lambda,
    HashNode_CheckValue_Lambda, HashNode_CheckedFloat64ToInt32_Lambda, HashNode_CheckedFloat64ToSmiSizedInt32_Lambda,
    HashNode_CheckedFloat64ToUint32_Lambda, HashNode_CheckedHoleyFloat64ToFloat64_Lambda,
    HashNode_CheckedHoleyFloat64ToInt32_Lambda, HashNode_CheckedHoleyFloat64ToUint32_Lambda,
    HashNode_CheckedInt32ToUint32_Lambda, HashNode_CheckedIntPtrToInt32_Lambda, HashNode_CheckedIntPtrToUint32_Lambda,
    HashNode_CheckedInternalizedString_Lambda, HashNode_CheckedNumberOrOddballToFloat64_Lambda,
    HashNode_CheckedNumberToFloat64_Lambda, HashNode_CheckedNumberToInt32_Lambda, HashNode_CheckedObjectToIndex_Lambda,
    HashNode_CheckedSmiDecrement_Lambda, HashNode_CheckedSmiIncrement_Lambda, HashNode_CheckedSmiSizedInt32_Lambda,
    HashNode_CheckedSmiTagFloat64_Lambda, HashNode_CheckedSmiTagHoleyFloat64_Lambda,
    HashNode_CheckedSmiTagInt32_Lambda, HashNode_CheckedSmiTagIntPtr_Lambda, HashNode_CheckedSmiTagUint32_Lambda,
    HashNode_CheckedSmiUntag_Lambda, HashNode_CheckedUint32ToInt32_Lambda, HashNode_ConsStringMap_Lambda,
    HashNode_ConstantGapMove_Lambda, HashNode_ConvertHoleToUndefined_Lambda, HashNode_Dead_Lambda,
    HashNode_Float64Abs_Lambda, HashNode_Float64Add_Lambda, HashNode_Float64Compare_Lambda,
    HashNode_Float64CountLeadingZeros_Lambda, HashNode_Float64Divide_Lambda, HashNode_Float64Exponentiate_Lambda,
    HashNode_Float64Ieee754Binary_Lambda, HashNode_Float64Ieee754Unary_Lambda, HashNode_Float64Max_Lambda,
    HashNode_Float64Min_Lambda, HashNode_Float64Modulus_Lambda, HashNode_Float64Multiply_Lambda,
    HashNode_Float64Negate_Lambda, HashNode_Float64RoundToFloat32_Lambda, HashNode_Float64Round_Lambda,
    HashNode_Float64SameValue_Lambda, HashNode_Float64SpeculateSafeAdd_Lambda, HashNode_Float64Sqrt_Lambda,
    HashNode_Float64Subtract_Lambda, HashNode_Float64ToBoolean_Lambda, HashNode_Float64ToSilencedFloat64_Lambda,
    HashNode_Float64ToString_Lambda, HashNode_Float64ToTagged_Lambda, HashNode_Float64ToUint8Clamped_Lambda,
    HashNode_GapMove_Lambda, HashNode_HoleyFloat64IsUndefinedOrHole_Lambda, HashNode_HoleyFloat64ToTagged_Lambda,
    HashNode_Int32AbsWithOverflow_Lambda, HashNode_Int32AddWithOverflow_Lambda, HashNode_Int32Add_Lambda,
    HashNode_Int32BitwiseAnd_Lambda, HashNode_Int32BitwiseNot_Lambda, HashNode_Int32BitwiseOr_Lambda,
    HashNode_Int32BitwiseXor_Lambda, HashNode_Int32Compare_Lambda, HashNode_Int32CountLeadingZeros_Lambda,
    HashNode_Int32DecrementWithOverflow_Lambda, HashNode_Int32Decrement_Lambda,
    HashNode_Int32DivideWithOverflow_Lambda, HashNode_Int32Divide_Lambda, HashNode_Int32IncrementWithOverflow_Lambda,
    HashNode_Int32Increment_Lambda, HashNode_Int32ModulusWithOverflow_Lambda,
    HashNode_Int32MultiplyOverflownBits_Lambda, HashNode_Int32MultiplyWithOverflow_Lambda,
    HashNode_Int32Multiply_Lambda, HashNode_Int32NegateWithOverflow_Lambda, HashNode_Int32ShiftLeft_Lambda,
    HashNode_Int32ShiftRightLogical_Lambda, HashNode_Int32ShiftRight_Lambda, HashNode_Int32SubtractWithOverflow_Lambda,
    HashNode_Int32Subtract_Lambda, HashNode_Int32ToBoolean_Lambda, HashNode_Int32ToNumber_Lambda,
    HashNode_Int32ToString_Lambda, HashNode_Int32ToUint8Clamped_Lambda, HashNode_IntPtrToBoolean_Lambda,
    HashNode_IntPtrToNumber_Lambda, HashNode_LogicalNot_Lambda, HashNode_NewConsString_Lambda,
    HashNode_NumberToString_Lambda, HashNode_SmiToString_Lambda, HashNode_StringConcat_Lambda,
    HashNode_StringEqual_Lambda, HashNode_TaggedCountLeadingZeros_Lambda, HashNode_TaggedEqual_Lambda,
    HashNode_TaggedNotEqual_Lambda, HashNode_TestTypeOf_Lambda, HashNode_TestUndetectable_Lambda,
    HashNode_ThrowIfNotCallable_Lambda, HashNode_ThrowIfNotSuperConstructor_Lambda,
    HashNode_ThrowReferenceErrorIfTdzHole_Lambda, HashNode_ThrowSuperNotCalledIfTdzHole_Lambda,
    HashNode_ToBooleanLogicalNot_Lambda, HashNode_ToBoolean_Lambda, HashNode_Trap_Lambda,
    HashNode_TruncateFloat64AsSafeIntToInt32_Lambda, HashNode_TruncateFloat64ToInt32_Lambda,
    HashNode_TruncateHoleyFloat64ToInt32_Lambda, HashNode_TurbofanStaticAssert_Lambda, HashNode_Uint32ToNumber_Lambda,
    HashNode_Uint32ToUint8Clamped_Lambda, HashNode_UnsafeFloat64ToInt32_Lambda,
    HashNode_UnsafeHoleyFloat64ToInt32_Lambda, HashNode_UnsafeInt32ToUint32_Lambda,
    HashNode_UnsafeNumberOrOddballToFloat64_Lambda, HashNode_UnsafeNumberToFloat64_Lambda,
    HashNode_UnsafeSmiTagFloat64_Lambda, HashNode_UnsafeSmiTagHoleyFloat64_Lambda, HashNode_UnsafeSmiTagInt32_Lambda,
    HashNode_UnsafeSmiTagIntPtr_Lambda, HashNode_UnsafeSmiTagUint32_Lambda, HashNode_UnsafeSmiUntag_Lambda,
    HashNode_UnwrapStringWrapper_Lambda, HashNode_a6e5_Lambda, HashNode_c78b_Lambda, HashNode_cfbf_Lambda,
    HashNode_d947_Lambda, HashNode_ec75_Lambda,
};
use crate::src::maglev::maglev_graph::MaglevLoopPeelInfo;
use crate::src::maglev::maglev_graph_builder::{
    AllOfInstanceTypesAre_Lambda, AllOfInstanceTypesUnsafe_Lambda,
    MaglevGraphBuilder_BuildCallKnownJSFunction_Lambda_11115, MaglevGraphBuilder_BuildCallKnownJSFunction_Lambda_11137,
    MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11233,
    MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11238,
    MaglevGraphBuilder_BuildCheckInternalizedStringValueOrByReference_Lambda_11242,
    MaglevGraphBuilder_BuildCollectionIteratorStep_Lambda_call_Lambda,
    MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5284,
    MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5333,
    MaglevGraphBuilder_BuildElementLoadOnJSArrayOrJSObject_Lambda_5337,
    MaglevGraphBuilder_BuildVirtualArgumentsObject_0_Lambda_14129,
    MaglevGraphBuilder_BuildVirtualArgumentsObject_0_Lambda_14134,
    MaglevGraphBuilder_BuildVirtualArgumentsObject_0_Lambda_14135,
    MaglevGraphBuilder_BuildVirtualArgumentsObject_1_Lambda_14129,
    MaglevGraphBuilder_BuildVirtualArgumentsObject_1_Lambda_14134,
    MaglevGraphBuilder_BuildVirtualArgumentsObject_1_Lambda_14135,
    MaglevGraphBuilder_BuildVirtualArgumentsObject_2_Lambda_14129,
    MaglevGraphBuilder_BuildVirtualArgumentsObject_2_Lambda_14134,
    MaglevGraphBuilder_BuildVirtualArgumentsObject_2_Lambda_14135, MaglevGraphBuilder_Lambda_1172,
    MaglevGraphBuilder_Lambda_1182, MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4926,
    MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4938,
    MaglevGraphBuilder_TryBuildElementAccessOnString_Lambda_4942,
    MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5167,
    MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5189,
    MaglevGraphBuilder_TryBuildElementAccessOnTypedArray_Lambda_5194,
    MaglevGraphBuilder_TryBuildNamedAccess_FunctionRef_fn_ref_Lambda,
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
    MaglevGraphBuilder_VisitSetPrivateField_Lambda,
    maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_45e06,
    maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_b30ee,
    maglev_MaglevGraphBuilder_BuildForOfNextFallback_Lambda_16310_f07b9,
    maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_38d0e,
    maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_4c8a9,
    maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_5c7ff,
    maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_90181,
    maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_a9797,
    maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_e4008,
    maglev_MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1964_23bda,
    maglev_MaglevGraphBuilder_TryBuildNewConsString_Lambda_call_Lambda_1964_59f3d,
    maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6385_2150c,
    maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6385_71620,
    maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6385_dc62f,
    maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6389_b56ff,
    maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6389_edba5,
    maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6389_ef63e,
    maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6390_02dd2,
    maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6390_4c40d,
    maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6390_deb26,
    maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_2d407,
    maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_d8846,
    maglev_MaglevGraphBuilder_TryReduceArrayIteratorForOfNext_Lambda_16108_edef0,
    maglev_MaglevGraphBuilder_TryReduceArrayPrototypeSort_Lambda_call_Lambda_9772_a28de,
};
use crate::src::maglev::maglev_graph_optimizer::MaglevGraphOptimizer_VisitCall_Lambda_1724;
use crate::src::maglev::maglev_interpreter_frame_state::LoopEffects_WritesContextSlotOffset_Lambda;
use crate::src::maglev::maglev_ir::{
    AssertCondition, AssertEscapeAnalysisElided, AssertInt32, AssertPeeled, AssertRangeFloat64, AssertRangeInt32,
    BigIntBinaryOperation, BigIntCompare, BigIntNegate, BuiltinStringFromCharCode,
    BuiltinStringPrototypeCharCodeOrCodePointAt_Mode, CallBuiltin_stack_args_Lambda,
    CallWithSpread_args_no_spread_Lambda, ChangeFloat64ToHoleyFloat64, ChangeInt32ToFloat64, ChangeInt32ToHoleyFloat64,
    ChangeIntPtrToFloat64, ChangeUint32ToFloat64, ChangeUint32ToHoleyFloat64, CheckConstructResult,
    CheckDerivedConstructResult, CheckDetectableCallable, CheckDynamicValue, CheckFloat64IsSmi, CheckFloat64SameValue,
    CheckHeapObject, CheckHoleyFloat64IsSmi, CheckHoleyFloat64NotHoleOrUndefined, CheckInstanceType,
    CheckInt32Condition, CheckInt32IsSmi, CheckIntPtrIsSmi, CheckJSDataViewBounds, CheckJSReceiverOrNullOrUndefined,
    CheckMapsWithMigration, CheckMapsWithMigrationAndDeopt, CheckNotHole, CheckNotUndefined, CheckNumber, CheckSmi,
    CheckString, CheckStringOrOddball, CheckStringOrStringWrapper, CheckSymbol, CheckType, CheckTypedArrayBounds,
    CheckUint32IsSmi, CheckValue, CheckValueEqualsInt32, CheckValueEqualsString, CheckedFloat64ToInt32,
    CheckedFloat64ToSmiSizedInt32, CheckedFloat64ToUint32, CheckedHoleyFloat64ToFloat64, CheckedHoleyFloat64ToInt32,
    CheckedHoleyFloat64ToSmiSizedInt32, CheckedHoleyFloat64ToUint32, CheckedInt32ToUint32, CheckedIntPtrToInt32,
    CheckedIntPtrToUint32, CheckedInternalizedString, CheckedNumberOrOddballToFloat64,
    CheckedNumberOrOddballToHoleyFloat64, CheckedNumberOrOddballToUint8Clamped, CheckedNumberToFloat64,
    CheckedNumberToInt32, CheckedObjectToIndex, CheckedSmiDecrement, CheckedSmiIncrement, CheckedSmiSizedInt32,
    CheckedSmiTagFloat64, CheckedSmiTagHoleyFloat64, CheckedSmiTagInt32, CheckedSmiTagIntPtr, CheckedSmiTagUint32,
    CheckedSmiUntag, CheckedUint32ToInt32, ConsStringMap, ConstInput, ConstantGapMove,
    ConstructWithSpread_args_no_spread_Lambda, ConvertHoleToUndefined, Dead, Float64Abs, Float64Add, Float64Compare,
    Float64CountLeadingZeros, Float64Divide, Float64Exponentiate, Float64Ieee754Binary,
    Float64Ieee754Binary_Ieee754Function, Float64Ieee754Unary, Float64Ieee754Unary_Ieee754Function, Float64Max,
    Float64Min, Float64Modulus, Float64Multiply, Float64Negate, Float64Round, Float64RoundToFloat32, Float64Round_Kind,
    Float64SameValue, Float64SpeculateSafeAdd, Float64Sqrt, Float64Subtract, Float64ToBoolean,
    Float64ToSilencedFloat64, Float64ToString, Float64ToTagged, Float64ToUint8Clamped, FunctionEntryStackCheck,
    GapMove, HasInPrototypeChain, HoleyFloat64IsUndefinedOrHole, HoleyFloat64ToTagged, Input, Int32AbsWithOverflow,
    Int32Add, Int32AddWithOverflow, Int32BitwiseAnd, Int32BitwiseNot, Int32BitwiseOr, Int32BitwiseXor, Int32Compare,
    Int32CountLeadingZeros, Int32Decrement, Int32DecrementWithOverflow, Int32Divide, Int32DivideWithOverflow,
    Int32Increment, Int32IncrementWithOverflow, Int32ModulusWithOverflow, Int32Multiply, Int32MultiplyOverflownBits,
    Int32MultiplyWithOverflow, Int32NegateWithOverflow, Int32ShiftLeft, Int32ShiftRight, Int32ShiftRightLogical,
    Int32Subtract, Int32SubtractWithOverflow, Int32ToBoolean, Int32ToNumber, Int32ToString, Int32ToUint8Clamped,
    IntPtrToBoolean, IntPtrToNumber, LoadContextSlot, LoadDictionaryField, LogicalNot, MaybeGrowFastElements,
    MigrateMapIfNeeded, NewConsString, NodeBase_inputs_Lambda_2206, NodeBase_inputs_Lambda_2212, NumberConversionMode,
    NumberToString, ReduceInterruptBudgetForLoop, RegisterSnapshot, RootConstant, SmiConstant, SmiToString,
    StoreContextSlotWithWriteBarrier, StringConcat, StringEqual, StringEqualInputMode, TaggedCountLeadingZeros,
    TaggedEqual, TaggedNotEqual, TestTypeOf, TestUndetectable, ThrowIfNotCallable, ThrowIfNotSuperConstructor,
    ThrowReferenceErrorIfTdzHole, ThrowSuperAlreadyCalledIfNotTdzHole, ThrowSuperNotCalledIfTdzHole, ToBoolean,
    ToBooleanLogicalNot, ToNumberOrNumeric, Trap, TruncateCheckedNumberAsSafeIntToInt32,
    TruncateCheckedNumberOrOddballToInt32, TruncateFloat64AsSafeIntToInt32, TruncateFloat64ToInt32,
    TruncateHoleyFloat64AsSafeIntToInt32, TruncateHoleyFloat64ToInt32, TruncateUnsafeNumberAsSafeIntToInt32,
    TruncateUnsafeNumberOrOddballToInt32, TurbofanStaticAssert, Uint32ToNumber, Uint32ToUint8Clamped,
    UnsafeFloat64ToInt32, UnsafeHoleyFloat64ToInt32, UnsafeInt32ToUint32, UnsafeNumberOrOddballToFloat64,
    UnsafeNumberOrOddballToHoleyFloat64, UnsafeNumberToFloat64, UnsafeSmiTagFloat64, UnsafeSmiTagHoleyFloat64,
    UnsafeSmiTagInt32, UnsafeSmiTagIntPtr, UnsafeSmiTagUint32, UnsafeSmiUntag, UnwrapStringWrapper, ValueNode,
    VarargsNodeTMixin_1_260e_args_from_to_Lambda, VarargsNodeTMixin_1_8cf1_args_from_to_Lambda,
    VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call_args_from_to_Lambda,
    VarargsNodeTMixin_2_dc14_args_from_to_Lambda, VarargsNodeTMixin_3_35b0_args_from_to_Lambda,
    VarargsNodeTMixin_3_5bfd_args_from_to_Lambda, VarargsNodeTMixin_4_3d54_args_from_to_Lambda,
    VarargsNodeTMixin_4_a083_args_from_to_Lambda, VarargsNodeTMixin_4_b56e_args_from_to_Lambda,
};
use crate::src::maglev::maglev_known_node_aspects::{
    KnownMapsMerger_Vector_const_MapRef_RequestedMapsAdmitSmis_Lambda,
    KnownMapsMerger_ZoneCompactSet_MapRef_RequestedMapsAdmitSmis_Lambda,
    KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_680,
};
use crate::src::maglev::maglev_loop_peeler::{
    MaglevLoopPeeler_ExitEdge, MaglevLoopPeeler_RemovePeeledBodyValuesFromBackedgeKNAs_Lambda,
    MaglevLoopPeeler_ResolveLoopHeader_Lambda, MaglevLoopPeeler_RewireLoopConnections_Lambda,
};
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::maglev::maglev_post_hoc_optimizations_processors::{
    CommonSubexpressionEliminationProcessor_f600_TryCSE_1832_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_1d5b_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_67e9_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_6ab9_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_7d07_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_7d63_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_8785_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_AssertEscapeAnalysisElided_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_AssertInt32_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_AssertPeeled_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_AssertRangeFloat64_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_AssertRangeInt32_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_BigIntBinaryOperation_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_BigIntCompare_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_BigIntNegate_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_BuiltinStringFromCharCode_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ChangeFloat64ToHoleyFloat64_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ChangeInt32ToFloat64_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ChangeInt32ToHoleyFloat64_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ChangeIntPtrToFloat64_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ChangeUint32ToFloat64_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ChangeUint32ToHoleyFloat64_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckConstructResult_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckDerivedConstructResult_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckDetectableCallable_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckDynamicValue_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckFloat64IsSmi_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckFloat64SameValue_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckHeapObject_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckHoleyFloat64IsSmi_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckInstanceType_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckInt32Condition_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckInt32IsSmi_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckIntPtrIsSmi_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckJSDataViewBounds_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckJSReceiverOrNullOrUndefined_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckNotHole_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckNotUndefined_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckNumber_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckSmi_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckStringOrOddball_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckStringOrStringWrapper_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckString_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckSymbol_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckTypedArrayBounds_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckUint32IsSmi_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckValueEqualsInt32_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckValueEqualsString_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckValue_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedFloat64ToInt32_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedFloat64ToSmiSizedInt32_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedFloat64ToUint32_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedHoleyFloat64ToFloat64_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedHoleyFloat64ToInt32_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedHoleyFloat64ToUint32_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedInt32ToUint32_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedIntPtrToInt32_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedIntPtrToUint32_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedInternalizedString_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedNumberOrOddballToFloat64_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedNumberToFloat64_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedNumberToInt32_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedObjectToIndex_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiDecrement_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiIncrement_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiSizedInt32_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiTagFloat64_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiTagHoleyFloat64_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiTagInt32_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiTagIntPtr_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiTagUint32_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiUntag_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedUint32ToInt32_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ConsStringMap_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ConstantGapMove_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ConvertHoleToUndefined_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Dead_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Abs_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Add_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Compare_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64CountLeadingZeros_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Divide_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Exponentiate_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Ieee754Binary_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Ieee754Unary_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Max_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Min_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Modulus_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Multiply_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Negate_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64RoundToFloat32_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Round_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64SameValue_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64SpeculateSafeAdd_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Sqrt_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Subtract_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToBoolean_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToSilencedFloat64_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToString_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToTagged_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToUint8Clamped_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_GapMove_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_HoleyFloat64IsUndefinedOrHole_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_HoleyFloat64ToTagged_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32AbsWithOverflow_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32AddWithOverflow_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Add_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32BitwiseAnd_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32BitwiseNot_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32BitwiseOr_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32BitwiseXor_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Compare_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32CountLeadingZeros_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32DecrementWithOverflow_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Decrement_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32DivideWithOverflow_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Divide_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32IncrementWithOverflow_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Increment_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ModulusWithOverflow_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32MultiplyOverflownBits_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32MultiplyWithOverflow_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Multiply_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32NegateWithOverflow_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ShiftLeft_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ShiftRightLogical_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ShiftRight_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32SubtractWithOverflow_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Subtract_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ToBoolean_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ToNumber_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ToString_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ToUint8Clamped_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_IntPtrToBoolean_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_IntPtrToNumber_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_LogicalNot_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_NewConsString_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_NumberToString_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_SmiToString_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_StringConcat_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_StringEqual_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_TaggedCountLeadingZeros_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_TaggedEqual_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_TaggedNotEqual_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_TestTypeOf_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_TestUndetectable_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ThrowIfNotCallable_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ThrowIfNotSuperConstructor_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ThrowReferenceErrorIfTdzHole_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ThrowSuperNotCalledIfTdzHole_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ToBooleanLogicalNot_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ToBoolean_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Trap_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_TruncateFloat64AsSafeIntToInt32_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_TruncateFloat64ToInt32_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_TruncateHoleyFloat64ToInt32_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_TurbofanStaticAssert_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Uint32ToNumber_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Uint32ToUint8Clamped_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeFloat64ToInt32_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeHoleyFloat64ToInt32_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeInt32ToUint32_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeNumberOrOddballToFloat64_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeNumberToFloat64_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeSmiTagFloat64_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeSmiTagHoleyFloat64_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeSmiTagInt32_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeSmiTagIntPtr_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeSmiTagUint32_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeSmiUntag_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_UnwrapStringWrapper_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_a320_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_c590_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_de97_Lambda,
    CommonSubexpressionEliminationProcessor_f600_TryCSE_e766_Lambda,
};
use crate::src::maglev::maglev_reducer::{
    BranchResult, IsSmallFunction_Lambda, MaglevReducer_MaglevGraphBuilder_BranchBuilder,
    MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_4546,
    MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_4547,
    MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_call_Lambda_4553,
    MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_call_Lambda_4556,
    MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_4527,
    MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_4528,
    MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_call_Lambda_4534,
    MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_call_Lambda_4535,
    MaglevReducer_MaglevGraphBuilder_EagerDeoptFrameScope, MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda,
    MaglevReducer_MaglevGraphBuilder_LazyDeoptFrameScope,
    MaglevReducer_MaglevGraphBuilder_TryFoldTestUndetectable_Lambda,
    MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1329,
    MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1383,
    MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1335,
    MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1379,
    MaglevReducer_MaglevGraphBuilder_TryReduceMapIteratorCreation_Lambda,
    MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharAt_Lambda_6767,
    MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharAt_Lambda_6768,
    MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharCodeAt_Lambda_6824,
    MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharCodeAt_Lambda_6825,
    MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCodePointAt_Lambda_6873,
    MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCodePointAt_Lambda_6874,
    MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeSlice_Lambda_6907,
    MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeSlice_Lambda_6908,
    MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_4546,
    MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_4547,
    MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_call_Lambda_4553,
    MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_call_Lambda_4556,
    MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_4527,
    MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_4528,
    MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_call_Lambda_4534,
    MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_call_Lambda_4535,
    MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda,
    MaglevReducer_MaglevGraphOptimizer_TryFoldTestUndetectable_Lambda,
    MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1329,
    MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1383,
    MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1335,
    MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1379,
    MaglevReducer_MaglevGraphOptimizer_TryReduceMapIteratorCreation_Lambda,
    MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharAt_Lambda_6767,
    MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharAt_Lambda_6768,
    MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharCodeAt_Lambda_6824,
    MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharCodeAt_Lambda_6825,
    MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCodePointAt_Lambda_6873,
    MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCodePointAt_Lambda_6874,
    MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeSlice_Lambda_6907,
    MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeSlice_Lambda_6908,
    MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda,
    MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda,
    MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda, MaglevReducer_a3e4_FlushNodesToBlock_Lambda,
    ReduceResult, maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Max_Lambda_4503_a86eb,
    maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Max_Lambda_4503_c7d23,
    maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Min_Lambda_4517_6f18c,
    maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Min_Lambda_4517_fdbb7,
    maglev_MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_d82c9,
    maglev_MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_f9bc4,
    maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_09181,
    maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_43b22,
    maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_77e96,
    maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_fe757,
    maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Max_Lambda_4503_8c606,
    maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Max_Lambda_4503_c1b86,
    maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Min_Lambda_4517_0fb8c,
    maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Min_Lambda_4517_d3eaa,
    maglev_MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_6bf0d,
    maglev_MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_f2321,
    maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_36fe0,
    maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_813d3,
    maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_914a4,
    maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_c3ac6,
};
use crate::src::maglev::maglev_regalloc::{
    StraightForwardRegisterAllocator_AllocateSpillSlot_Lambda, StraightForwardRegisterAllocator_SpillSlotInfo,
};
use crate::src::maglev::x64::maglev_ir_x64::ReduceInterruptBudgetType;
use crate::src::objects::backing_store::{
    BackingStore_Allocate_Lambda, BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_366,
    BackingStore_TryAllocateAndPartiallyCommitMemory_Lambda_386,
};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::deoptimization_data::DeoptimizationLiteral_Read_Lambda_142;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::intl_objects::{
    AvailableCollations_Lambda, AvailableNumberingSystems_Lambda_2345, AvailableNumberingSystems_Lambda_2349,
};
use crate::src::objects::js_locale::{
    GetKeywordValuesFromLocale_Calendar_Lambda, GetKeywordValuesFromLocale_Collator_Lambda,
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
use crate::src::objects::map::Map_ComputeMinObjectSlack_Lambda;
use crate::src::objects::map_updater::{
    MapUpdater_CompleteInobjectSlackTracking_Lambda_475, MapUpdater_CompleteInobjectSlackTracking_Lambda_493,
};
use crate::src::objects::objects::Object_Conversion;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Map, Tagged_Object, Tagged_Smi};
use crate::src::objects::templates::DictionaryTemplateInfo_NewInstance_Lambda;
use crate::src::objects::transitions::TransitionArray_BinarySearchName_Lambda;
use crate::src::objects::type_hints::{BinaryOperationHint, CompareOperationHint};
use crate::src::parsing::scanner::{
    internal_Utf16CharacterStream_AdvanceUntilRange_Lambda_Lambda_Lambda_110_430e9,
    internal_Utf16CharacterStream_AdvanceUntilRange_Lambda_Lambda_Lambda_110_c399d,
    internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_24c39,
    internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_51155,
    internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_5134a,
    internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_ac2ff,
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
    BytecodeOperandsBase_15_5_ForEachOperand_Lambda_Lambda, BytecodeOperandsBase_35_5_ForEachOperand_Lambda_Lambda,
    BytecodeOperandsBase_36_0_ForEachOperand_Lambda_Lambda, BytecodeOperandsBase_37_5_ForEachOperand_Lambda_Lambda,
    BytecodeOperandsBase_3_7_5_ForEachOperand_Lambda_Lambda, BytecodeOperandsBase_40_5_ForEachOperand_Lambda_Lambda,
    BytecodeOperandsBase_42_5_ForEachOperand_Lambda_Lambda, BytecodeOperandsBase_4_7_ForEachOperand_Lambda_Lambda,
    BytecodeOperandsBase_5_7_ForEachOperand_Lambda_Lambda, BytecodeOperandsBase_6_7_ForEachOperand_Lambda_Lambda,
    BytecodeOperandsBase_7_7_1_ForEachOperand_Lambda_Lambda, BytecodeOperandsBase_8_7_7_ForEachOperand_Lambda_Lambda,
    BytecodeOperandsBase_9_7_5_ForEachOperand_Lambda_Lambda,
    detail_BytecodeOperandsBase_16_4_ForEachOperand_Lambda_Lambda_216_75eb1,
    detail_BytecodeOperandsBase_16_4_ForEachOperand_Lambda_Lambda_216_a03fd,
    detail_BytecodeOperandsBase_17_5_6_4_ForEachOperand_Lambda_Lambda_216_6d504,
    detail_BytecodeOperandsBase_17_5_6_4_ForEachOperand_Lambda_Lambda_216_ec200,
    detail_BytecodeOperandsBase_18_5_4_ForEachOperand_Lambda_Lambda_216_27a16,
    detail_BytecodeOperandsBase_18_5_4_ForEachOperand_Lambda_Lambda_216_bf769,
    detail_BytecodeOperandsBase_19_9_4_ForEachOperand_Lambda_Lambda_216_16cb4,
    detail_BytecodeOperandsBase_19_9_4_ForEachOperand_Lambda_Lambda_216_5e21c,
    detail_BytecodeOperandsBase_20_3_4_ForEachOperand_Lambda_Lambda_216_08fe5,
    detail_BytecodeOperandsBase_20_3_4_ForEachOperand_Lambda_Lambda_216_cf77f,
    detail_BytecodeOperandsBase_21_3_4_ForEachOperand_Lambda_Lambda_216_858d2,
    detail_BytecodeOperandsBase_21_3_4_ForEachOperand_Lambda_Lambda_216_bc159,
    detail_BytecodeOperandsBase_22_3_2_4_ForEachOperand_Lambda_Lambda_216_20992,
    detail_BytecodeOperandsBase_22_3_2_4_ForEachOperand_Lambda_Lambda_216_fd134,
    detail_BytecodeOperandsBase_23_3_2_4_ForEachOperand_Lambda_Lambda_216_98058,
    detail_BytecodeOperandsBase_23_3_2_4_ForEachOperand_Lambda_Lambda_216_f7692,
    detail_BytecodeOperandsBase_24_3_3_3_4_ForEachOperand_Lambda_Lambda_216_0ec18,
    detail_BytecodeOperandsBase_24_3_3_3_4_ForEachOperand_Lambda_Lambda_216_16c84,
    detail_BytecodeOperandsBase_25_3_3_4_ForEachOperand_Lambda_Lambda_216_56914,
    detail_BytecodeOperandsBase_25_3_3_4_ForEachOperand_Lambda_Lambda_216_c39d2,
    detail_BytecodeOperandsBase_26_3_3_4_ForEachOperand_Lambda_Lambda_216_6b009,
    detail_BytecodeOperandsBase_26_3_3_4_ForEachOperand_Lambda_Lambda_216_f809c,
    detail_BytecodeOperandsBase_27_3_4_ForEachOperand_Lambda_Lambda_216_386c1,
    detail_BytecodeOperandsBase_27_3_4_ForEachOperand_Lambda_Lambda_216_afe65,
    detail_BytecodeOperandsBase_28_3_4_ForEachOperand_Lambda_Lambda_216_2b98f,
    detail_BytecodeOperandsBase_28_3_4_ForEachOperand_Lambda_Lambda_216_e4d96,
    detail_BytecodeOperandsBase_29_7_1_4_ForEachOperand_Lambda_Lambda_216_8cb99,
    detail_BytecodeOperandsBase_29_7_1_4_ForEachOperand_Lambda_Lambda_216_ecb30,
    detail_BytecodeOperandsBase_2_4_ForEachOperand_Lambda_Lambda_216_5e204,
    detail_BytecodeOperandsBase_2_4_ForEachOperand_Lambda_Lambda_216_e6a9e,
    detail_BytecodeOperandsBase_30_7_1_4_ForEachOperand_Lambda_Lambda_216_12f2b,
    detail_BytecodeOperandsBase_30_7_1_4_ForEachOperand_Lambda_Lambda_216_c6a24,
    detail_BytecodeOperandsBase_31_7_4_ForEachOperand_Lambda_Lambda_216_5035f,
    detail_BytecodeOperandsBase_31_7_4_ForEachOperand_Lambda_Lambda_216_7ccca,
    detail_BytecodeOperandsBase_32_5_4_ForEachOperand_Lambda_Lambda_216_06d27,
    detail_BytecodeOperandsBase_32_5_4_ForEachOperand_Lambda_Lambda_216_c09bc,
    detail_BytecodeOperandsBase_33_5_4_ForEachOperand_Lambda_Lambda_216_10b39,
    detail_BytecodeOperandsBase_33_5_4_ForEachOperand_Lambda_Lambda_216_b982a,
    detail_BytecodeOperandsBase_34_4_ForEachOperand_Lambda_Lambda_216_0196c,
    detail_BytecodeOperandsBase_34_4_ForEachOperand_Lambda_Lambda_216_cf0cb,
    detail_BytecodeOperandsBase_38_4_10_ForEachOperand_Lambda_Lambda_216_45295,
    detail_BytecodeOperandsBase_38_4_10_ForEachOperand_Lambda_Lambda_216_a204d,
    detail_BytecodeOperandsBase_39_5_6_4_ForEachOperand_Lambda_Lambda_216_a37dc,
    detail_BytecodeOperandsBase_39_5_6_4_ForEachOperand_Lambda_Lambda_216_fb118,
    detail_BytecodeOperandsBase_41_5_6_4_ForEachOperand_Lambda_Lambda_216_3fdd6,
    detail_BytecodeOperandsBase_41_5_6_4_ForEachOperand_Lambda_Lambda_216_6fcdf,
    detail_BytecodeOperandsBase_43_2_4_ForEachOperand_Lambda_Lambda_216_610a0,
    detail_BytecodeOperandsBase_43_2_4_ForEachOperand_Lambda_Lambda_216_61e28,
    detail_BytecodeOperandsBase_44_2_4_ForEachOperand_Lambda_Lambda_216_633a0,
    detail_BytecodeOperandsBase_44_2_4_ForEachOperand_Lambda_Lambda_216_ce3b0,
    detail_BytecodeOperandsBase_45_2_2_4_ForEachOperand_Lambda_Lambda_216_7935a,
    detail_BytecodeOperandsBase_45_2_2_4_ForEachOperand_Lambda_Lambda_216_8b7bc,
    detail_BytecodeOperandsBase_46_2_2_4_ForEachOperand_Lambda_Lambda_216_04163,
    detail_BytecodeOperandsBase_46_2_2_4_ForEachOperand_Lambda_Lambda_216_49620,
    detail_BytecodeOperandsBase_47_5_4_ForEachOperand_Lambda_Lambda_216_1c73a,
    detail_BytecodeOperandsBase_47_5_4_ForEachOperand_Lambda_Lambda_216_a0529,
    detail_BytecodeOperandsBase_48_7_4_ForEachOperand_Lambda_Lambda_216_660d0,
    detail_BytecodeOperandsBase_48_7_4_ForEachOperand_Lambda_Lambda_216_6db11,
    detail_BytecodeOperandsBase_49_7_4_ForEachOperand_Lambda_Lambda_216_34419,
    detail_BytecodeOperandsBase_49_7_4_ForEachOperand_Lambda_Lambda_216_d2c4c,
    detail_BytecodeOperandsBase_50_7_4_ForEachOperand_Lambda_Lambda_216_6af83,
    detail_BytecodeOperandsBase_50_7_4_ForEachOperand_Lambda_Lambda_216_e3eb6,
    detail_BytecodeOperandsBase_51_7_4_ForEachOperand_Lambda_Lambda_216_069bb,
    detail_BytecodeOperandsBase_51_7_4_ForEachOperand_Lambda_Lambda_216_77ccb,
    detail_BytecodeOperandsBase_52_7_4_ForEachOperand_Lambda_Lambda_216_a7d04,
    detail_BytecodeOperandsBase_52_7_4_ForEachOperand_Lambda_Lambda_216_c2b5a,
    detail_BytecodeOperandsBase_53_7_4_ForEachOperand_Lambda_Lambda_216_053c2,
    detail_BytecodeOperandsBase_53_7_4_ForEachOperand_Lambda_Lambda_216_40272,
    detail_BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperand_Lambda_Lambda_216_05d5c,
    detail_BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperand_Lambda_Lambda_216_e15f2,
    detail_BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperand_Lambda_Lambda_216_88e69,
    detail_BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperand_Lambda_Lambda_216_89bad,
    detail_BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperand_Lambda_Lambda_216_5c59f,
    detail_BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperand_Lambda_Lambda_216_babbb,
    detail_BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperand_Lambda_Lambda_216_5df26,
    detail_BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperand_Lambda_Lambda_216_83b9f,
    detail_BytecodeOperandsBase_58_5_5_3_10_6_4_4_ForEachOperand_Lambda_Lambda_216_6b79e,
    detail_BytecodeOperandsBase_58_5_5_3_10_6_4_4_ForEachOperand_Lambda_Lambda_216_aa955,
    detail_BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperand_Lambda_Lambda_216_1f9f8,
    detail_BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperand_Lambda_Lambda_216_5cacd,
    detail_BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperand_Lambda_Lambda_216_ab28d,
    detail_BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperand_Lambda_Lambda_216_b333c,
};
use crate::src::regexp::regexp_code_generator::{
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_11_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_12_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_15_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_16_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_17_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_18_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_19_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_20_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_21_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_22_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_23_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_24_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_25_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_26_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_27_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_28_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_29_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_2_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_30_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_31_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_32_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_33_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_34_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_35_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_36_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_37_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_38_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_39_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_3_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_40_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_41_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_42_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_43_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_44_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_45_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_46_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_47_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_48_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_49_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_4_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_50_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_51_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_52_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_53_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_54_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_55_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_56_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_57_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_58_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_59_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_5_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_60_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_6_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_7_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_8_Lambda,
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_9_Lambda,
};
use crate::src::regexp::regexp_interpreter::{
    RawMatch_u16_Lambda_1000, RawMatch_u16_Lambda_1010, RawMatch_u16_Lambda_1023, RawMatch_u16_Lambda_1036,
    RawMatch_u16_Lambda_1049, RawMatch_u16_Lambda_1066, RawMatch_u16_Lambda_1086, RawMatch_u16_Lambda_1111,
    RawMatch_u16_Lambda_585, RawMatch_u16_Lambda_592, RawMatch_u16_Lambda_600, RawMatch_u16_Lambda_605,
    RawMatch_u16_Lambda_613, RawMatch_u16_Lambda_618, RawMatch_u16_Lambda_623, RawMatch_u16_Lambda_628,
    RawMatch_u16_Lambda_633, RawMatch_u16_Lambda_643, RawMatch_u16_Lambda_657, RawMatch_u16_Lambda_673,
    RawMatch_u16_Lambda_678, RawMatch_u16_Lambda_682, RawMatch_u16_Lambda_687, RawMatch_u16_Lambda_696,
    RawMatch_u16_Lambda_705, RawMatch_u16_Lambda_711, RawMatch_u16_Lambda_720, RawMatch_u16_Lambda_726,
    RawMatch_u16_Lambda_736, RawMatch_u16_Lambda_743, RawMatch_u16_Lambda_751, RawMatch_u16_Lambda_759,
    RawMatch_u16_Lambda_767, RawMatch_u16_Lambda_775, RawMatch_u16_Lambda_783, RawMatch_u16_Lambda_791,
    RawMatch_u16_Lambda_799, RawMatch_u16_Lambda_807, RawMatch_u16_Lambda_816, RawMatch_u16_Lambda_824,
    RawMatch_u16_Lambda_832, RawMatch_u16_Lambda_840, RawMatch_u16_Lambda_848, RawMatch_u16_Lambda_856,
    RawMatch_u16_Lambda_864, RawMatch_u16_Lambda_872, RawMatch_u16_Lambda_880, RawMatch_u16_Lambda_894,
    RawMatch_u16_Lambda_908, RawMatch_u16_Lambda_922, RawMatch_u16_Lambda_937, RawMatch_u16_Lambda_952,
    RawMatch_u16_Lambda_967, RawMatch_u16_Lambda_975, RawMatch_u16_Lambda_983, RawMatch_u16_Lambda_991,
    RawMatch_u8_Lambda_1000, RawMatch_u8_Lambda_1010, RawMatch_u8_Lambda_1023, RawMatch_u8_Lambda_1036,
    RawMatch_u8_Lambda_1049, RawMatch_u8_Lambda_1066, RawMatch_u8_Lambda_1086, RawMatch_u8_Lambda_1111,
    RawMatch_u8_Lambda_585, RawMatch_u8_Lambda_592, RawMatch_u8_Lambda_600, RawMatch_u8_Lambda_605,
    RawMatch_u8_Lambda_613, RawMatch_u8_Lambda_618, RawMatch_u8_Lambda_623, RawMatch_u8_Lambda_628,
    RawMatch_u8_Lambda_633, RawMatch_u8_Lambda_643, RawMatch_u8_Lambda_657, RawMatch_u8_Lambda_673,
    RawMatch_u8_Lambda_678, RawMatch_u8_Lambda_682, RawMatch_u8_Lambda_687, RawMatch_u8_Lambda_696,
    RawMatch_u8_Lambda_705, RawMatch_u8_Lambda_711, RawMatch_u8_Lambda_720, RawMatch_u8_Lambda_726,
    RawMatch_u8_Lambda_736, RawMatch_u8_Lambda_743, RawMatch_u8_Lambda_751, RawMatch_u8_Lambda_759,
    RawMatch_u8_Lambda_767, RawMatch_u8_Lambda_775, RawMatch_u8_Lambda_783, RawMatch_u8_Lambda_791,
    RawMatch_u8_Lambda_799, RawMatch_u8_Lambda_807, RawMatch_u8_Lambda_816, RawMatch_u8_Lambda_824,
    RawMatch_u8_Lambda_832, RawMatch_u8_Lambda_840, RawMatch_u8_Lambda_848, RawMatch_u8_Lambda_856,
    RawMatch_u8_Lambda_864, RawMatch_u8_Lambda_872, RawMatch_u8_Lambda_880, RawMatch_u8_Lambda_894,
    RawMatch_u8_Lambda_908, RawMatch_u8_Lambda_922, RawMatch_u8_Lambda_937, RawMatch_u8_Lambda_952,
    RawMatch_u8_Lambda_967, RawMatch_u8_Lambda_975, RawMatch_u8_Lambda_983, RawMatch_u8_Lambda_991,
};
use crate::src::regexp::x64::regexp_macro_assembler_x64::{
    RegExpMacroAssemblerX64_SkipUntilBitInTable_Lambda_756, RegExpMacroAssemblerX64_SkipUntilOneOfMasked3_Lambda,
};
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::snapshot::embedded::embedded_data::{EmbeddedData_BuiltinLookupEntry, EmbeddedData_TryLookupCode_Lambda};
use crate::src::snapshot::sort_builtins::{BuiltinsSorter_SortClusters_Lambda_150, Cluster};
use crate::src::trap_handler::trap_handler::TrappingInstructionData;
use crate::src::utils::boxed_float::Float64;
use crate::src::utils::sparse_bit_vector::SparseBitVector_Segment_empty_Lambda;
use crate::src::utils::utils::FeedbackSlot;
use crate::src::wasm::baseline::liftoff_compiler::{
    LiftoffCompiler_ReturnImpl_Lambda, LiftoffCompiler_S128Const_Lambda_6114, LiftoffCompiler_S128Const_Lambda_6116,
};
use crate::src::wasm::canonical_types::{TypeCanonicalizer_CanonicalEquality, TypeCanonicalizer_CanonicalType};
use crate::src::wasm::compilation_environment::CompilationEventCallback_ReleaseAfterFinalEvent;
use crate::src::wasm::function_body_decoder_impl::{
    CatchCase, WasmDecoder_FullValidationTag_1_ctor_Lambda, WasmDecoder_FullValidationTag_ctor_Lambda,
    WasmDecoder_NoValidationTag_ctor_Lambda, WasmFullDecoder_FullValidationTag_EmptyInterface_HasCatchAll_Lambda,
    WasmFullDecoder_NoValidationTag_6328_HasCatchAll_Lambda,
    WasmFullDecoder_NoValidationTag_LiftoffCompiler_HasCatchAll_Lambda,
    WasmFullDecoder_NoValidationTag_cbac_HasCatchAll_Lambda,
};
use crate::src::wasm::fuzzing::random_module_generation::{
    BodyGen_GenerateRef_Lambda, BodyGen_new_object_Lambda, GenerateStructNewInitExpr_Lambda,
};
use crate::src::wasm::module_compiler::CompilationStateImpl_TriggerCallbacks_Lambda;
use crate::src::wasm::module_decoder_impl::ModuleDecoderImpl_DecodeExportSection_Lambda;
use crate::src::wasm::stacks::{
    GetBufferSizeAndAlignmentFor_CanonicalValueType_Lambda, GetBufferSizeAndAlignmentFor_ValueType_Lambda,
    StackMemory_IterateWasmFXRoots_Lambda,
};
use crate::src::wasm::turboshaft_graph_interface::{
    TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5818, TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5837,
    TurboshaftGraphBuildingInterface_ArrayFillImpl_Lambda, TurboshaftGraphBuildingInterface_ContBind_Lambda,
    TurboshaftGraphBuildingInterface_ResumeHandler_Lambda, TurboshaftGraphBuildingInterface_Resume_Lambda,
    TurboshaftGraphBuildingInterface_Suspend_Lambda_4531, TurboshaftGraphBuildingInterface_Suspend_Lambda_4544,
    TurboshaftGraphBuildingInterface_Switch_Lambda, TurboshaftGraphBuildingInterface_UnpackResumeReturns_Lambda,
};
use crate::src::wasm::value_type::{CanonicalValueType, ValueType};
use crate::src::wasm::wasm_code_manager::WasmCodeManager_NewNativeModule_Lambda;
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
use crate::src::wasm::wasm_module::{WasmExport, WasmMemory};
use crate::src::wasm::wasm_module_builder::{WasmModuleBuilder_WasmDataSegment, WasmModuleBuilder_WriteTo_Lambda_989};
use crate::src::wasm::wasm_objects::WasmTrustedInstanceData_New_Lambda;
use crate::src::wasm::wasm_serialization::ExternalReferenceList_tag_from_address_Lambda;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_list::{ZoneList_Tree_ptr_StableSort_Lambda_Lambda, ZoneList_Tree_ptr_StableSort_fn_Lambda};
use crate::third_party::abseil_cpp::absl::container::internal::hashtable_control_bytes::ctrl_t;
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    FirstLessThan_span_const_u8, FirstLessThan_unique_ptr_DomainDispatcher,
};
use crate::third_party::inspector_protocol::crdtp::find_by_first::{
    FindByFirst_DomainDispatcher_Lambda, FindByFirst_span_const_u8_Lambda, v8_crdtp_FindByFirst_member_Lambda_34_59b5d,
    v8_crdtp_FindByFirst_member_Lambda_34_73dee, v8_crdtp_FindByFirst_member_Lambda_34_9708d,
    v8_crdtp_FindByFirst_member_Lambda_34_dbfbf, v8_crdtp_FindByFirst_member_Lambda_34_dc7f0,
    v8_crdtp_FindByFirst_member_Lambda_34_de916,
};
use crate::third_party::inspector_protocol::crdtp::json::{
    JSONEncoder_string_HandleString8_Lambda, JSONEncoder_vector_u8_HandleString8_Lambda,
};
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
    __args_3: *mut *const OptionalObjectRef,
) {
    TupleIterator_const_MapRef_ptr_33e1_op_inc_Lambda::call_const_MapRef_ptr_b8a1(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_001f(
    __args: *mut TupleIterator_1605_op_inc_Lambda,
    __args_2: *mut __tree_const_iterator_const_Block_ptr_9e07,
    __args_3: *mut *mut *mut Block,
) {
    TupleIterator_1605_op_inc_Lambda::call_4f08(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_b0cc(
    __args: *mut TupleIterator_1605_op_deref_Lambda,
    __args_2: *const __tree_const_iterator_const_Block_ptr_9e07,
    __args_3: *mut *mut Block,
) -> tuple_Block_ptr_ref_Block_ptr_ref {
    TupleIterator_1605_op_deref_Lambda::call_5e10(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_4fd9(
    __args: *mut TupleIterator_const_MapRef_ptr_33e1_op_deref_Lambda,
    __args_2: *const MapRef,
    __args_3: *const OptionalObjectRef,
) -> tuple_MapRef_ref_OptionalObjectRef_ref {
    TupleIterator_const_MapRef_ptr_33e1_op_deref_Lambda::call_const_MapRef_ptr_57b5(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_23a81(__args: *mut CallOnce_StartupData_ptr_Lambda) {
    CallOnce_StartupData_ptr_Lambda::call(__args);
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
pub unsafe fn __Cr___invoke_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_88_1e482(
    __args: *mut BaselineCompiler_TryEmitInlineSmiCompare_16_642_636_Lambda,
    __args_2: *mut Label,
    __args_3: Label_Distance,
) {
    BaselineCompiler_TryEmitInlineSmiCompare_16_642_636_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_88_7eb9f(
    __args: *mut BaselineCompiler_TryEmitInlineSmiCompare_19_668_657_Lambda,
    __args_2: *mut Label,
    __args_3: Label_Distance,
) {
    BaselineCompiler_TryEmitInlineSmiCompare_19_668_657_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_88_65baa(
    __args: *mut BaselineCompiler_TryEmitInlineSmiCompare_18_660_655_Lambda,
    __args_2: *mut Label,
    __args_3: Label_Distance,
) {
    BaselineCompiler_TryEmitInlineSmiCompare_18_660_655_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_88_696fd(
    __args: *mut BaselineCompiler_TryEmitInlineSmiCompare_21_672_658_Lambda,
    __args_2: *mut Label,
    __args_3: Label_Distance,
) {
    BaselineCompiler_TryEmitInlineSmiCompare_21_672_658_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_88_5a080(
    __args: *mut BaselineCompiler_TryEmitInlineSmiCompare_17_652_645_Lambda,
    __args_2: *mut Label,
    __args_3: Label_Distance,
) {
    BaselineCompiler_TryEmitInlineSmiCompare_17_652_645_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_88_116ae(
    __args: *mut BaselineCompiler_TryEmitInlineSmiCompare_20_664_656_Lambda,
    __args_2: *mut Label,
    __args_3: Label_Distance,
) {
    BaselineCompiler_TryEmitInlineSmiCompare_20_664_656_Lambda::call(__args, __args_2, __args_3);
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
) -> Handle_Object {
    AccessInfoFactory_ComputeAccessorDescriptorAccessInfo_Lambda::call(__args)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_1f66(
    __args: *mut InstructionScheduler_SchedulingQueue_0_PopBestCandidate_0_Lambda_108,
    __args_2: *mut InstructionScheduler_ScheduleGraphNode,
) -> bool {
    InstructionScheduler_SchedulingQueue_0_PopBestCandidate_0_Lambda_108::call_ScheduleGraphNode_ptr(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_34b2(
    __args: *mut InstructionScheduler_SchedulingQueue_0_PopBestCandidate_1_Lambda_108,
    __args_2: *mut InstructionScheduler_ScheduleGraphNode,
) -> bool {
    InstructionScheduler_SchedulingQueue_0_PopBestCandidate_1_Lambda_108::call_ScheduleGraphNode_ptr(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_543d(
    __args: *mut InstructionScheduler_SchedulingQueue_1_PopBestCandidate_1_Lambda_108,
    __args_2: *mut InstructionScheduler_ScheduleGraphNode,
) -> bool {
    InstructionScheduler_SchedulingQueue_1_PopBestCandidate_1_Lambda_108::call_ScheduleGraphNode_ptr(__args, __args_2)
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
pub unsafe fn __invoke_Lambda_ref_e517(
    __args: *mut SwitchInfo_CasesSortedByValue_Lambda,
    __args_2: CaseInfo,
    __args_3: CaseInfo,
) -> bool {
    SwitchInfo_CasesSortedByValue_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_5862(
    __args: *mut SwitchInfo_CasesSortedByValue_Lambda,
    __args_2: CaseInfo,
    __args_3: CaseInfo,
) -> bool {
    SwitchInfo_CasesSortedByValue_Lambda::call(__args, __args_2, __args_3)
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
) -> TNode_Object {
    JSGraphAssembler_JSCallRuntime1_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e680a(
    __args: *mut JSGraphAssembler_JSCallRuntime2_Lambda,
) -> TNode_Object {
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
) -> TNode_UintPtrT {
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_629::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b49aa(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_678,
) -> TNode_UintPtrT {
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_678::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e5a78(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_693,
) -> TNode_UintPtrT {
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_693::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_287ac(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_694,
) -> TNode_UintPtrT {
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_694::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_7e0eb(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_700,
) -> TNode_UintPtrT {
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_700::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_19824(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_713,
) -> TNode_UintPtrT {
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_713::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_393ba(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_718,
) -> TNode_UintPtrT {
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_718::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ea66f(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_724,
) -> TNode_UintPtrT {
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_724::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b7264(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_741,
) -> TNode_UintPtrT {
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_741::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e25b7(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_746,
) -> TNode_UintPtrT {
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_746::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_94997(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_752,
) -> TNode_UintPtrT {
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_752::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_f172a(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_758,
) -> TNode_UintPtrT {
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_758::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ab2ce(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_773,
) -> TNode_UintPtrT {
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_773::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_11559(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_800,
) -> TNode_UintPtrT {
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_800::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_02849(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_814,
) -> TNode_UintPtrT {
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_814::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_0a9fe(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_815,
) -> TNode_UintPtrT {
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_815::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_68039(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_837,
) -> TNode_UintPtrT {
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_837::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b6fdd(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_850,
) -> TNode_UintPtrT {
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_850::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_274e2(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_854,
) -> TNode_UintPtrT {
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_854::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_87939(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_860,
) -> TNode_UintPtrT {
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_860::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ba8db(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_877,
) -> TNode_UintPtrT {
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_877::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_c4211(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_881,
) -> TNode_UintPtrT {
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_881::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_c64a0(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_887,
) -> TNode_UintPtrT {
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_887::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_232f7(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_893,
) -> TNode_UintPtrT {
    ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_893::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e3770(
    __args: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_927,
) -> TNode_Word32T {
    ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_927::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_98938(
    __args: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_939,
) -> TNode_Word32T {
    ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_939::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_0a22c(
    __args: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_958,
) -> TNode_Word32T {
    ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_958::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ad69c(
    __args: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_964,
) -> TNode_Word32T {
    ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_964::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_88_afcf4(
    __args: *mut InstanceSizeWithMinSlack_Lambda,
    __args_2: Tagged_Map,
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
) -> TNode_Smi {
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
) -> TNode_String_ {
    JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1252::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_8f8c0(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1253,
) -> TNode_String_ {
    JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1253::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ebc4a(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1255,
) -> TNode_String_ {
    JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1255::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_6d877(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1261,
) -> TNode_String_ {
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
) -> TNode_String_ {
    JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1326::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ffca1(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1327,
) -> TNode_String_ {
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
) -> TNode_Smi {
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
) -> TNode_String_ {
    JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1368::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_db856(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1369,
) -> TNode_String_ {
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
) -> TNode_Object {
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
) -> TNode_Object {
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
) -> TNode_Boolean {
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
) -> TNode_Boolean {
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
    __args_3: *mut TNode_Object,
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
    __args_3: *mut TNode_Object,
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
) -> TNode_Smi {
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
    __args_2: TNode_Object,
) {
    PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2934::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_a15a5(
    __args: *mut JSCallReducerAssembler_ForZeroUntil_Lambda_305,
    __args_2: TNode_Number,
) -> TNode_Boolean {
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
) -> TNode_Boolean {
    JSCallReducerAssembler_Forever_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_33397(
    __args: *mut JSCallReducerAssembler_For1ZeroUntil_Lambda_389,
    __args_2: TNode_Number,
) -> TNode_Boolean {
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
) -> TNode_Object {
    JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5892::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_1ed53(
    __args: *mut JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5901,
) -> TNode_Object {
    JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5901::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_2bd3b(
    __args: *mut PromiseBuiltinReducerAssembler_CallPromiseExecutor_Lambda,
) -> TNode_Object {
    PromiseBuiltinReducerAssembler_CallPromiseExecutor_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_94eb4(
    __args: *mut PromiseBuiltinReducerAssembler_CallPromiseReject_Lambda,
) -> TNode_Object {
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
) -> TNode_Object {
    JSCallReducerAssembler_JSCall2_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_dbbfb(
    __args: *mut JSCallReducerAssembler_JSCall3_Lambda,
) -> TNode_Object {
    JSCallReducerAssembler_JSCall3_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_623f9(
    __args: *mut JSCallReducerAssembler_JSCall4_Lambda,
) -> TNode_Object {
    JSCallReducerAssembler_JSCall4_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_3ca06(
    __args: *mut JSCallReducerAssembler_CopyNode_Lambda,
) -> TNode_Object {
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
) -> TNode_Boolean {
    JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4339::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_69745(
    __args: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4340,
) -> TNode_Boolean {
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
pub unsafe fn __Cr___invoke_Lambda_BinaryOperationHint_ref_Lambda_ref_BinaryOperationHint_ref_88_58081(
    __args: *mut hash_value_Lambda,
    __args_2: BinaryOperationHint,
) -> usize {
    hash_value_Lambda::call_BinaryOperationHint(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CompareOperationHint_ref_Lambda_ref_CompareOperationHint_ref_88_29a33(
    __args: *mut hash_value_Lambda,
    __args_2: CompareOperationHint,
) -> usize {
    hash_value_Lambda::call_CompareOperationHint(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_88_a67e8(
    __args: *mut op_shl_Lambda,
    __args_2: monostate,
) {
    op_shl_Lambda::call_monostate(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_BinaryOperationHint_ref_Lambda_ref_BinaryOperationHint_ref_88_c91cc(
    __args: *mut op_shl_Lambda,
    __args_2: BinaryOperationHint,
) {
    op_shl_Lambda::call_BinaryOperationHint(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CompareOperationHint_ref_Lambda_ref_CompareOperationHint_ref_88_075c7(
    __args: *mut op_shl_Lambda,
    __args_2: CompareOperationHint,
) {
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
pub unsafe fn __Cr___invoke_Lambda_BinaryOperationHint_ref_Lambda_ref_BinaryOperationHint_ref_88_91cb2(
    __args: *mut JSTypeHintLowering_BuildDeoptIfFeedbackIsInsufficient_Lambda,
    __args_2: BinaryOperationHint,
) -> bool {
    JSTypeHintLowering_BuildDeoptIfFeedbackIsInsufficient_Lambda::call_BinaryOperationHint(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CompareOperationHint_ref_Lambda_ref_CompareOperationHint_ref_88_0c3a0(
    __args: *mut JSTypeHintLowering_BuildDeoptIfFeedbackIsInsufficient_Lambda,
    __args_2: CompareOperationHint,
) -> bool {
    JSTypeHintLowering_BuildDeoptIfFeedbackIsInsufficient_Lambda::call_CompareOperationHint(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_515fe(
    __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_1665,
) -> TNode_Object {
    JSTypedLowering_ReduceJSLoadContext_Lambda_1665::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ebab9(
    __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_1666,
) -> TNode_Object {
    JSTypedLowering_ReduceJSLoadContext_Lambda_1666::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e858d(
    __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1670,
) -> TNode_Object {
    JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1670::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_52d76(
    __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1680,
) -> TNode_Object {
    JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1680::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_4ec1e(
    __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1685,
) -> TNode_Object {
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
) -> TNode_Object {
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
    __args: *mut ResolveAll_97a4_Lambda,
    __args_2: *const ConstOrV_Smi_Tagged_Smi,
) -> tuple_V_Smi {
    ResolveAll_97a4_Lambda::call_const_ConstOrV_Smi_Tagged_Smi(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_df37(
    __args: *mut ResolveAll_9922_Lambda,
    __args_2: *const ConstOrV_Smi_Tagged_Smi,
) -> tuple_V_Smi {
    ResolveAll_9922_Lambda::call_const_ConstOrV_Smi_Tagged_Smi(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ConstOrV_Float64_f64_ref_Lambda_ref_ConstOrV_Float64_f64_ref_88_7dab2(
    __args: *mut ResolveAll_baf8_Lambda,
    __args_2: *const ConstOrV_Float64_f64,
) -> tuple_V_Float64 {
    ResolveAll_baf8_Lambda::call_const_ConstOrV_Float64_f64(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ConstOrV_Float64_f64_ref_Lambda_ref_ConstOrV_Float64_f64_ref_88_8379c(
    __args: *mut ResolveAll_4247_Lambda,
    __args_2: *const ConstOrV_Float64_f64,
) -> tuple_V_Float64 {
    ResolveAll_4247_Lambda::call_const_ConstOrV_Float64_f64(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ConstOrV_Float64_f64_ref_Lambda_ref_ConstOrV_Float64_f64_ref_88_4d02e(
    __args: *mut ResolveAll_508f_Lambda,
    __args_2: *const ConstOrV_Float64_f64,
) -> tuple_V_Float64 {
    ResolveAll_508f_Lambda::call_const_ConstOrV_Float64_f64(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_1227(
    __args: *mut ResolveAll_9097_Lambda,
    __args_2: *const ConstOrV_Word32_u32,
    __args_3: *const ConstOrV_Word32_u32,
) -> tuple_V_Word32_V_Word32 {
    ResolveAll_9097_Lambda::call_628b(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ConstOrV_Word32_u32_ref_Lambda_ref_ConstOrV_Word32_u32_ref_88_d918f(
    __args: *mut ResolveAll_6626_Lambda,
    __args_2: *const ConstOrV_Word32_u32,
) -> tuple_V_Word32 {
    ResolveAll_6626_Lambda::call_const_ConstOrV_Word32_u32(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ConstOrV_Word32_u32_ref_Lambda_ref_ConstOrV_Word32_u32_ref_88_40098(
    __args: *mut ResolveAll_f399_Lambda,
    __args_2: *const ConstOrV_Word32_u32,
) -> tuple_V_Word32 {
    ResolveAll_f399_Lambda::call_const_ConstOrV_Word32_u32(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ConstOrV_Word32_u32_ref_Lambda_ref_ConstOrV_Word32_u32_ref_88_eb5a9(
    __args: *mut ResolveAll_929e_Lambda,
    __args_2: *const ConstOrV_Word32_u32,
) -> tuple_V_Word32 {
    ResolveAll_929e_Lambda::call_const_ConstOrV_Word32_u32(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ConstOrV_Word32_u32_ref_Lambda_ref_ConstOrV_Word32_u32_ref_88_47dbc(
    __args: *mut ResolveAll_4e1a_Lambda,
    __args_2: *const ConstOrV_Word32_u32,
) -> tuple_V_Word32 {
    ResolveAll_4e1a_Lambda::call_const_ConstOrV_Word32_u32(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ConstOrV_Word64_usize_ref_Lambda_ref_ConstOrV_Word64_usize_ref_88_fa3e4(
    __args: *mut ResolveAll_ba01_Lambda,
    __args_2: *const ConstOrV_Word64_usize,
) -> tuple_V_Word64 {
    ResolveAll_ba01_Lambda::call_const_ConstOrV_Word64_usize(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ConstOrV_Word64_usize_ref_Lambda_ref_ConstOrV_Word64_usize_ref_88_8516b(
    __args: *mut ResolveAll_8ce9_Lambda,
    __args_2: *const ConstOrV_Word64_usize,
) -> tuple_V_Word64 {
    ResolveAll_8ce9_Lambda::call_const_ConstOrV_Word64_usize(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ConstOrV_Word64_usize_ref_Lambda_ref_ConstOrV_Word64_usize_ref_88_01187(
    __args: *mut ResolveAll_dc3b_Lambda,
    __args_2: *const ConstOrV_Word64_usize,
) -> tuple_V_Word64 {
    ResolveAll_dc3b_Lambda::call_const_ConstOrV_Word64_usize(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_V_BigInt_ref(__args: *mut ResolveAll_b20e_Lambda, __args_2: V_BigInt) -> tuple_V_BigInt {
    ResolveAll_b20e_Lambda::call_const_V_BigInt(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_V_Boolean_ref_Lambda_ref_V_Boolean_ref_88_25dc8(
    __args: *mut ResolveAll_9b77_Lambda,
    __args_2: V_Boolean,
) -> tuple_V_Boolean {
    ResolveAll_9b77_Lambda::call_const_V_Boolean(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_V_Boolean_ref_Lambda_ref_V_Boolean_ref_88_4e3d6(
    __args: *mut ResolveAll_344c_Lambda,
    __args_2: V_Boolean,
) -> tuple_V_Boolean {
    ResolveAll_344c_Lambda::call_const_V_Boolean(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_V_HeapObject_ref_Lambda_ref_V_HeapObject_ref_88_0ce8b(
    __args: *mut ResolveAll_6f02_Lambda,
    __args_2: V_HeapObject,
) -> tuple_V_HeapObject {
    ResolveAll_6f02_Lambda::call_const_V_HeapObject(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_V_HeapObject_ref_Lambda_ref_V_HeapObject_ref_88_52bbc(
    __args: *mut ResolveAll_d24a_Lambda,
    __args_2: V_HeapObject,
) -> tuple_V_HeapObject {
    ResolveAll_d24a_Lambda::call_const_V_HeapObject(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_V_HeapObject_ref_Lambda_ref_V_HeapObject_ref_88_6cbf5(
    __args: *mut ResolveAll_7ea5_Lambda,
    __args_2: V_HeapObject,
) -> tuple_V_HeapObject {
    ResolveAll_7ea5_Lambda::call_const_V_HeapObject(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_V_InternalizedString_ref(
    __args: *mut ResolveAll_50e4_Lambda,
    __args_2: V_InternalizedString,
) -> tuple_V_InternalizedString {
    ResolveAll_50e4_Lambda::call_const_V_InternalizedString(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_V_Map_ref_Lambda_ref_V_Map_ref_88_86dc9(
    __args: *mut ResolveAll_ab29_Lambda,
    __args_2: V_Map,
) -> tuple_V_Map {
    ResolveAll_ab29_Lambda::call_const_V_Map(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_V_Map_ref_Lambda_ref_V_Map_ref_88_28935(
    __args: *mut ResolveAll_bd2b_Lambda,
    __args_2: V_Map,
) -> tuple_V_Map {
    ResolveAll_bd2b_Lambda::call_const_V_Map(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_1b8e(
    __args: *mut ResolveAll_1088_Lambda,
    __args_2: V_Object,
    __args_3: *const ConstOrV_Word32_u32,
    __args_4: *const ConstOrV_Word32_u32,
) -> tuple_V_Object_V_Word32_V_Word32 {
    ResolveAll_1088_Lambda::call_const_V_Object_426e(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_35c8(
    __args: *mut ResolveAll_1982_Lambda,
    __args_2: V_Object,
    __args_3: *const ConstOrV_Word32_u32,
    __args_4: *const ConstOrV_Word32_u32,
) -> tuple_V_Object_V_Word32_V_Word32 {
    ResolveAll_1982_Lambda::call_const_V_Object_71cb(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_6167(
    __args: *mut ResolveAll_a7be_Lambda,
    __args_2: V_Object,
    __args_3: *const ConstOrV_Word64_usize,
    __args_4: *const ConstOrV_Word32_u32,
) -> tuple_V_Object_V_Word64_V_Word32 {
    ResolveAll_a7be_Lambda::call_const_V_Object_fdef(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_cfb0(
    __args: *mut ResolveAll_33aa_Lambda,
    __args_2: V_Object,
    __args_3: *const ConstOrV_Word64_usize,
    __args_4: *const ConstOrV_Word32_u32,
) -> tuple_V_Object_V_Word64_V_Word32 {
    ResolveAll_33aa_Lambda::call_const_V_Object_b03a(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_V_Object_ref_Lambda_ref_V_Object_ref_88_34966(
    __args: *mut ResolveAll_50d4_Lambda,
    __args_2: V_Object,
) -> tuple_V_Object {
    ResolveAll_50d4_Lambda::call_const_V_Object(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_V_Object_ref_Lambda_ref_V_Object_ref_88_ac3a4(
    __args: *mut ResolveAll_03ef_Lambda,
    __args_2: V_Object,
) -> tuple_V_Object {
    ResolveAll_03ef_Lambda::call_const_V_Object(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_V_Object_ref_Lambda_ref_V_Object_ref_88_edc65(
    __args: *mut ResolveAll_a5ac_Lambda,
    __args_2: V_Object,
) -> tuple_V_Object {
    ResolveAll_a5ac_Lambda::call_const_V_Object(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_V_Object_ref_Lambda_ref_V_Object_ref_88_e1948(
    __args: *mut ResolveAll_88d3_Lambda,
    __args_2: V_Object,
) -> tuple_V_Object {
    ResolveAll_88d3_Lambda::call_const_V_Object(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_V_Object_ref_Lambda_ref_V_Object_ref_88_4afc1(
    __args: *mut ResolveAll_93ef_Lambda,
    __args_2: V_Object,
) -> tuple_V_Object {
    ResolveAll_93ef_Lambda::call_const_V_Object(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_V_Object_ref_Lambda_ref_V_Object_ref_88_4e47b(
    __args: *mut ResolveAll_f82e_Lambda,
    __args_2: V_Object,
) -> tuple_V_Object {
    ResolveAll_f82e_Lambda::call_const_V_Object(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_V_String__ref_Lambda_ref_V_String__ref_88_3cab1(
    __args: *mut ResolveAll_eebd_Lambda,
    __args_2: V_String_,
) -> tuple_V_String_ {
    ResolveAll_eebd_Lambda::call_const_V_String_(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_V_String__ref_Lambda_ref_V_String__ref_88_79307(
    __args: *mut ResolveAll_d70a_Lambda,
    __args_2: V_String_,
) -> tuple_V_String_ {
    ResolveAll_d70a_Lambda::call_const_V_String_(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_V_String__ref_Lambda_ref_V_String__ref_88_739a3(
    __args: *mut ResolveAll_850a_Lambda,
    __args_2: V_String_,
) -> tuple_V_String_ {
    ResolveAll_850a_Lambda::call_const_V_String_(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_V_String__ref_Lambda_ref_V_String__ref_88_2e968(
    __args: *mut ResolveAll_ddf0_Lambda,
    __args_2: V_String_,
) -> tuple_V_String_ {
    ResolveAll_ddf0_Lambda::call_const_V_String_(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_fd33(__args: *mut ResolveAll_1a2d_Lambda, __args_2: V_4d42) -> tuple_8ce3 {
    ResolveAll_1a2d_Lambda::call_b881(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_06e9(
    __args: *mut ResolveAll_f49e_Lambda,
    __args_2: V_Union_HeapNumber_Undefined,
) -> tuple_V_Union_HeapNumber_Undefined {
    ResolveAll_f49e_Lambda::call_5e50(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_5a7f(
    __args: *mut ResolveAll_af50_Lambda,
    __args_2: V_Union_Smi_HeapNumber_Undefined,
) -> tuple_V_Union_Smi_HeapNumber_Undefined {
    ResolveAll_af50_Lambda::call_ab7e(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_V_Number_ref(__args: *mut ResolveAll_077c_Lambda, __args_2: V_Number) -> tuple_V_Number {
    ResolveAll_077c_Lambda::call_const_V_Number(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_V_WasmFuncRef_ref_Lambda_ref_V_WasmFuncRef_ref_88_d8295(
    __args: *mut ResolveAll_ff8a_Lambda,
    __args_2: V_WasmFuncRef,
) -> tuple_V_WasmFuncRef {
    ResolveAll_ff8a_Lambda::call_const_V_WasmFuncRef(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_V_WasmFuncRef_ref_Lambda_ref_V_WasmFuncRef_ref_88_06c8e(
    __args: *mut ResolveAll_1563_Lambda,
    __args_2: V_WasmFuncRef,
) -> tuple_V_WasmFuncRef {
    ResolveAll_1563_Lambda::call_const_V_WasmFuncRef(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_c4728(__args: *mut ResolveAll_ed5e_Lambda) -> tuple {
    ResolveAll_ed5e_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_c3913(__args: *mut ResolveAll_7ce5_Lambda) -> tuple {
    ResolveAll_7ce5_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_00547(__args: *mut ResolveAll_18cd_Lambda) -> tuple {
    ResolveAll_18cd_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_74bb9(__args: *mut ResolveAll_b8f7_Lambda) -> tuple {
    ResolveAll_b8f7_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_d63ab(__args: *mut ResolveAll_d61b_Lambda) -> tuple {
    ResolveAll_d61b_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_feb08(__args: *mut ResolveAll_75ee_Lambda) -> tuple {
    ResolveAll_75ee_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_V_String__ref_Lambda_ref_V_String__ref_88_74158(
    ret: *mut SmallVector_OpIndex_1,
    __args: *mut AssemblerOpInterface_8e3a_WasmCallBuiltinThroughJumptable_WasmStringAsWtf16_Lambda,
    __args_2: V_String_,
) {
    AssemblerOpInterface_8e3a_WasmCallBuiltinThroughJumptable_WasmStringAsWtf16_Lambda::call_V_String__ref(
        ret, __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_V_String__ref_Lambda_ref_V_String__ref_88_58cdb(
    ret: *mut SmallVector_OpIndex_1,
    __args: *mut AssemblerOpInterface_3260_WasmCallBuiltinThroughJumptable_WasmStringAsWtf16_Lambda,
    __args_2: V_String_,
) {
    AssemblerOpInterface_3260_WasmCallBuiltinThroughJumptable_WasmStringAsWtf16_Lambda::call_V_String__ref(
        ret, __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_51f7b(
    __args: *mut Assembler_GraphVisitor_18f2_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_GraphVisitor_18f2_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_025e4(
    __args: *mut Assembler_ee4f_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_ee4f_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_7f59b(
    __args: *mut Assembler_3cdf_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_3cdf_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_0e7dd(
    __args: *mut Assembler_GraphVisitor_a18e_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_GraphVisitor_a18e_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_36f80(
    __args: *mut Assembler_GraphVisitor_83cf_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_GraphVisitor_83cf_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_b84c9(
    __args: *mut Assembler_GraphVisitor_5b86_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_GraphVisitor_5b86_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_441fc(
    __args: *mut Assembler_GraphVisitor_8128_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_GraphVisitor_8128_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_13c88(
    __args: *mut Assembler_GraphVisitor_c1bf_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_GraphVisitor_c1bf_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_82d68(
    __args: *mut Assembler_GraphVisitor_9720_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_GraphVisitor_9720_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_a3cfa(
    __args: *mut Assembler_GraphVisitor_bef9_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_GraphVisitor_bef9_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_5b6c7(
    __args: *mut Assembler_GraphVisitor_81c9_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_GraphVisitor_81c9_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_ac5b9(
    __args: *mut Assembler_GraphVisitor_23d7_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_GraphVisitor_23d7_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_41a28(
    __args: *mut Assembler_9a5c_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_9a5c_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_e3351(
    __args: *mut Assembler_GraphVisitor_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_GraphVisitor_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_b915d(
    __args: *mut Assembler_GraphVisitor_WasmShuffleReducer_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_GraphVisitor_WasmShuffleReducer_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_7982c(
    __args: *mut Assembler_GraphVisitor_e513_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_GraphVisitor_e513_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_62901(
    __args: *mut Assembler_GraphVisitor_1865_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_GraphVisitor_1865_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_c8935(
    __args: *mut Assembler_GraphVisitor_0103_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_GraphVisitor_0103_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_e6ed0(
    __args: *mut Assembler_728f_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_728f_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_99f07(
    __args: *mut Assembler_GraphVisitor_0a00_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_GraphVisitor_0a00_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_944af(
    __args: *mut Assembler_GraphVisitor_9ab6_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_GraphVisitor_9ab6_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_13aac(
    __args: *mut Assembler_GraphVisitor_ba3d_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_GraphVisitor_ba3d_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_9af31(
    __args: *mut Assembler_GraphVisitor_c47c_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_GraphVisitor_c47c_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_b13a8(
    __args: *mut Assembler_GraphVisitor_7bc5_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_GraphVisitor_7bc5_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_183be(
    __args: *mut Assembler_GraphVisitor_242c_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_GraphVisitor_242c_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_512f7(
    __args: *mut Assembler_GraphVisitor_WasmRevecReducer_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_GraphVisitor_WasmRevecReducer_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_d3751(
    __args: *mut Assembler_ReschedulingReducer_GraphVisitor_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_ReschedulingReducer_GraphVisitor_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_bda19(
    __args: *mut Assembler_GraphVisitor_46d9_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_GraphVisitor_46d9_SplitEdge_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_EffectHandler_ref_Lambda_ref_EffectHandler_ref_88_4ecba(
    __args: *mut Assembler_GraphVisitor_a13d_SplitEdge_Lambda,
    __args_2: *mut EffectHandler,
) -> bool {
    Assembler_GraphVisitor_a13d_SplitEdge_Lambda::call(__args, __args_2)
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
pub unsafe fn __Cr___invoke_Lambda_ref_Case_ref_Case_ref_Lambda_ref_Case_ref_Case_ref_88_446fe(
    __args: *mut IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253,
    __args_2: SwitchOp_Case,
    __args_3: SwitchOp_Case,
) -> bool {
    IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Case_ref_Case_ref_Lambda_ref_Case_ref_Case_ref_88_42cd6(
    __args: *mut IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253,
    __args_2: SwitchOp_Case,
    __args_3: SwitchOp_Case,
) -> bool {
    IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_253::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Case_ref_Case_ref_Lambda_ref_Case_ref_Case_ref_88_27327(
    __args: *mut IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_256,
    __args_2: SwitchOp_Case,
    __args_3: SwitchOp_Case,
) -> bool {
    IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_256::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b7d6c(
    __args: *mut MachineLoweringReducer_d739_ReduceNewArray_Lambda,
) -> V_Word32 {
    MachineLoweringReducer_d739_ReduceNewArray_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_992ef(
    __args: *mut MachineLoweringReducer_d739_ReduceDoubleArrayMinMax_Lambda,
) -> V_Word32 {
    MachineLoweringReducer_d739_ReduceDoubleArrayMinMax_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_d3596(
    __args: *mut MachineLoweringReducer_d739_CreateSubstring_Lambda_2904,
) -> V_Word32 {
    MachineLoweringReducer_d739_CreateSubstring_Lambda_2904::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_eccac(
    __args: *mut MachineLoweringReducer_d739_CreateSubstring_Lambda_2915,
) -> V_Word32 {
    MachineLoweringReducer_d739_CreateSubstring_Lambda_2915::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_77d46(
    __args: *mut MachineLoweringReducer_d739_ReduceStringLocaleCompareIntl_Lambda_3259,
) -> V_Word32 {
    MachineLoweringReducer_d739_ReduceStringLocaleCompareIntl_Lambda_3259::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_b742c(
    __args: *mut MachineOptimizationReducer_9061_TryMatchHeapObject_Lambda,
    __args_2: OpIndex,
) -> bool {
    MachineOptimizationReducer_9061_TryMatchHeapObject_Lambda::call(__args, V_Any::new_OpIndex(__args_2))
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_cad6b(
    __args: *mut MachineOptimizationReducer_fce5_TryMatchHeapObject_Lambda,
    __args_2: OpIndex,
) -> bool {
    MachineOptimizationReducer_fce5_TryMatchHeapObject_Lambda::call(__args, V_Any::new_OpIndex(__args_2))
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_992d1(
    __args: *mut MachineOptimizationReducer_7662_TryMatchHeapObject_Lambda,
    __args_2: OpIndex,
) -> bool {
    MachineOptimizationReducer_7662_TryMatchHeapObject_Lambda::call(__args, V_Any::new_OpIndex(__args_2))
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_2b8cb(
    __args: *mut MachineOptimizationReducer_4207_TryMatchHeapObject_Lambda,
    __args_2: OpIndex,
) -> bool {
    MachineOptimizationReducer_4207_TryMatchHeapObject_Lambda::call(__args, V_Any::new_OpIndex(__args_2))
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_810de(
    __args: *mut MachineOptimizationReducer_7bc5_TryMatchHeapObject_Lambda,
    __args_2: OpIndex,
) -> bool {
    MachineOptimizationReducer_7bc5_TryMatchHeapObject_Lambda::call(__args, V_Any::new_OpIndex(__args_2))
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_1aa0f(
    __args: *mut MachineOptimizationReducer_421c_TryMatchHeapObject_Lambda,
    __args_2: OpIndex,
) -> bool {
    MachineOptimizationReducer_421c_TryMatchHeapObject_Lambda::call(__args, V_Any::new_OpIndex(__args_2))
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_13e2b(
    __args: *mut MachineOptimizationReducer_3d27_TryMatchHeapObject_Lambda,
    __args_2: OpIndex,
) -> bool {
    MachineOptimizationReducer_3d27_TryMatchHeapObject_Lambda::call(__args, V_Any::new_OpIndex(__args_2))
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_653be(
    __args: *mut MachineOptimizationReducer_01f6_TryMatchHeapObject_Lambda,
    __args_2: OpIndex,
) -> bool {
    MachineOptimizationReducer_01f6_TryMatchHeapObject_Lambda::call(__args, V_Any::new_OpIndex(__args_2))
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_4db3c(
    __args: *mut MachineOptimizationReducer_a85d_TryMatchHeapObject_Lambda,
    __args_2: OpIndex,
) -> bool {
    MachineOptimizationReducer_a85d_TryMatchHeapObject_Lambda::call(__args, V_Any::new_OpIndex(__args_2))
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_220cb(
    __args: *mut MachineOptimizationReducer_50fd_TryMatchHeapObject_Lambda,
    __args_2: OpIndex,
) -> bool {
    MachineOptimizationReducer_50fd_TryMatchHeapObject_Lambda::call(__args, V_Any::new_OpIndex(__args_2))
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_9d72d(
    __args: *mut MachineOptimizationReducer_d5a1_TryMatchHeapObject_Lambda,
    __args_2: OpIndex,
) -> bool {
    MachineOptimizationReducer_d5a1_TryMatchHeapObject_Lambda::call(__args, V_Any::new_OpIndex(__args_2))
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_2c190(
    __args: *mut MachineOptimizationReducer_de0b_TryMatchHeapObject_Lambda,
    __args_2: OpIndex,
) -> bool {
    MachineOptimizationReducer_de0b_TryMatchHeapObject_Lambda::call(__args, V_Any::new_OpIndex(__args_2))
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_d56c7(
    __args: *mut MachineOptimizationReducer_816a_TryMatchHeapObject_Lambda,
    __args_2: OpIndex,
) -> bool {
    MachineOptimizationReducer_816a_TryMatchHeapObject_Lambda::call(__args, V_Any::new_OpIndex(__args_2))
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
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_Type_ref_Lambda_ref_OpIndex_ref_Type_ref_88_6e890(
    __args: *mut TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_415,
    __args_2: OpIndex,
    __args_3: *const Type,
) {
    TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_415::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_082f(
    __args: *mut TypeInferenceReducer_5838_Analyze_Lambda,
    __args_2: *mut ostream,
    __args_3: *const Graph,
    __args_4: OpIndex,
) -> bool {
    TypeInferenceReducer_5838_Analyze_Lambda::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_5715(
    __args: *mut TypeInferenceReducer_7c92_Analyze_Lambda,
    __args_2: *mut ostream,
    __args_3: *const Graph,
    __args_4: OpIndex,
) -> bool {
    TypeInferenceReducer_7c92_Analyze_Lambda::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_88_14547(
    __args: *mut TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_245,
    __args_2: OpIndex,
) -> Type {
    TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_245::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_88_2df91(
    __args: *mut TypeInferenceReducer_5838_RefineTypesAfterBranch_Lambda_245,
    __args_2: OpIndex,
) -> Type {
    TypeInferenceReducer_5838_RefineTypesAfterBranch_Lambda_245::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_Type_ref_Lambda_ref_OpIndex_ref_Type_ref_88_9d30d(
    __args: *mut TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_246,
    __args_2: OpIndex,
    __args_3: *const Type,
) {
    TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_246::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_Type_ref_Lambda_ref_OpIndex_ref_Type_ref_88_ba058(
    __args: *mut TypeInferenceReducer_5838_RefineTypesAfterBranch_Lambda_246,
    __args_2: OpIndex,
    __args_3: *const Type,
) {
    TypeInferenceReducer_5838_RefineTypesAfterBranch_Lambda_246::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f64_ref_Lambda_ref_f64_ref_88_6503a(
    __args: *mut FloatOperationTyper_64_Set_Lambda_427,
    __args_2: f64,
) -> bool {
    FloatOperationTyper_64_Set_Lambda_427::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f32_ref_Lambda_ref_f32_ref_88_1bc37(
    __args: *mut FloatOperationTyper_32_Set_Lambda_427,
    __args_2: f32,
) -> bool {
    FloatOperationTyper_32_Set_Lambda_427::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f64_ref_Lambda_ref_f64_ref_88_76e94(
    __args: *mut FloatOperationTyper_64_Set_Lambda_430,
    __args_2: f64,
) -> bool {
    FloatOperationTyper_64_Set_Lambda_430::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f32_ref_Lambda_ref_f32_ref_88_02b50(
    __args: *mut FloatOperationTyper_32_Set_Lambda_430,
    __args_2: f32,
) -> bool {
    FloatOperationTyper_32_Set_Lambda_430::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f64_ref_Lambda_ref_f64_ref_88_5ca21(
    __args: *mut FloatOperationTyper_64_ProductSet_Lambda_496,
    __args_2: f64,
) -> bool {
    FloatOperationTyper_64_ProductSet_Lambda_496::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f32_ref_Lambda_ref_f32_ref_88_fdfd6(
    __args: *mut FloatOperationTyper_32_ProductSet_Lambda_496,
    __args_2: f32,
) -> bool {
    FloatOperationTyper_32_ProductSet_Lambda_496::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f64_ref_Lambda_ref_f64_ref_88_a64c8(
    __args: *mut FloatOperationTyper_64_ProductSet_Lambda_499,
    __args_2: f64,
) -> bool {
    FloatOperationTyper_64_ProductSet_Lambda_499::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f32_ref_Lambda_ref_f32_ref_88_f30ab(
    __args: *mut FloatOperationTyper_32_ProductSet_Lambda_499,
    __args_2: f32,
) -> bool {
    FloatOperationTyper_32_ProductSet_Lambda_499::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_88_617e3(
    __args: *mut FloatOperationTyper_64_Add_Lambda,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    FloatOperationTyper_64_Add_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_88_d7a09(
    __args: *mut FloatOperationTyper_32_Add_Lambda,
    __args_2: f32,
    __args_3: f32,
) -> f32 {
    FloatOperationTyper_32_Add_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_88_1cf95(
    __args: *mut FloatOperationTyper_64_Subtract_Lambda,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    FloatOperationTyper_64_Subtract_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_88_932de(
    __args: *mut FloatOperationTyper_32_Subtract_Lambda,
    __args_2: f32,
    __args_3: f32,
) -> f32 {
    FloatOperationTyper_32_Subtract_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_88_482a0(
    __args: *mut FloatOperationTyper_64_Multiply_Lambda,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    FloatOperationTyper_64_Multiply_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_88_005c3(
    __args: *mut FloatOperationTyper_32_Multiply_Lambda,
    __args_2: f32,
    __args_3: f32,
) -> f32 {
    FloatOperationTyper_32_Multiply_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_88_72048(
    __args: *mut FloatOperationTyper_64_Divide_Lambda,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    FloatOperationTyper_64_Divide_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_88_40e5c(
    __args: *mut FloatOperationTyper_32_Divide_Lambda,
    __args_2: f32,
    __args_3: f32,
) -> f32 {
    FloatOperationTyper_32_Divide_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_88_cfa71(
    __args: *mut FloatOperationTyper_64_Min_Lambda,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    FloatOperationTyper_64_Min_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_88_eef05(
    __args: *mut FloatOperationTyper_32_Min_Lambda,
    __args_2: f32,
    __args_3: f32,
) -> f32 {
    FloatOperationTyper_32_Min_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_88_cfbae(
    __args: *mut FloatOperationTyper_64_Max_Lambda,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    FloatOperationTyper_64_Max_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_88_f9f19(
    __args: *mut FloatOperationTyper_32_Max_Lambda,
    __args_2: f32,
    __args_3: f32,
) -> f32 {
    FloatOperationTyper_32_Max_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_88_dcbff(
    __args: *mut FloatOperationTyper_64_Power_Lambda,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    FloatOperationTyper_64_Power_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_88_e3057(
    __args: *mut FloatOperationTyper_32_Power_Lambda,
    __args_2: f32,
    __args_3: f32,
) -> f32 {
    FloatOperationTyper_32_Power_Lambda::call(__args, __args_2, __args_3)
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
    __args_3: Handle_String_,
    __args_4: Handle_Object,
) {
    GetPrivateMembers_Lambda_314::call(
        __args,
        __args_2,
        DirectHandle_String_::new_String_(__args_3),
        DirectHandle_Object::new_Object(__args_4),
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_28fe(
    __args: *mut GetPrivateMembers_Lambda_359,
    __args_2: VariableMode,
    __args_3: Handle_String_,
    __args_4: Handle_Object,
) {
    GetPrivateMembers_Lambda_359::call(
        __args,
        __args_2,
        DirectHandle_String_::new_String_(__args_3),
        DirectHandle_Object::new_Object(__args_4),
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_ebb1(
    __args: *mut ScopeIterator_DeclaresLocals_Lambda,
    __args_2: DirectHandle_String_,
    __args_3: DirectHandle_Object,
    __args_4: ScopeIterator_ScopeType,
) -> bool {
    ScopeIterator_DeclaresLocals_Lambda::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_e2a6(
    __args: *mut ScopeIterator_GetVariableInfo_Lambda,
    __args_2: DirectHandle_String_,
    __args_3: DirectHandle_Object,
    __args_4: ScopeIterator_ScopeType,
) -> bool {
    ScopeIterator_GetVariableInfo_Lambda::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_28b7(
    __args: *mut ScopeIterator_ScopeObject_Lambda,
    __args_2: DirectHandle_String_,
    __args_3: DirectHandle_Object,
    __args_4: ScopeIterator_ScopeType,
) -> bool {
    ScopeIterator_ScopeObject_Lambda::call(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_88_b8337(
    __args: *mut Debug_ClearAllBreakPoints_Lambda,
    __args_2: Handle_DebugInfo,
) {
    Debug_ClearAllBreakPoints_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_88_f3a21(
    __args: *mut Debug_RemoveAllCoverageInfos_Lambda,
    __args_2: Handle_DebugInfo,
) {
    Debug_RemoveAllCoverageInfos_Lambda::call(__args, DirectHandle_DebugInfo::new_DebugInfo(__args_2));
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_88_1ad4f(
    __args: *mut Debug_ClearAllDebuggerHints_Lambda,
    __args_2: Handle_DebugInfo,
) {
    Debug_ClearAllDebuggerHints_Lambda::call(__args, DirectHandle_DebugInfo::new_DebugInfo(__args_2));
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
    __args_2: *mut BasicPersistent_MicrotaskQueue_1c92,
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
    __args_3: pair_const_void_ptr_const_void_ptr,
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
pub unsafe fn __Cr___invoke_Lambda_ref_BasePage_ptr_ref_Lambda_ref_BasePage_ptr_ref_88_1bb7d(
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
    __args_2: *mut Worklist_Tagged_HeapObject_64_Local,
) {
    MarkingWorklists_Local_ShareWork_Lambda::call_Local(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_cda5(
    __args: *mut MarkingWorklists_Local_PopContext_Lambda_228,
    __args_2: pair_const_usize_u32,
) -> bool {
    MarkingWorklists_Local_PopContext_Lambda_228::call_const_pair_const_usize_u32(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_ff33(
    __args: *mut MarkingWorklists_Local_PopContext_Lambda_246,
    __args_2: pair_const_usize_u32,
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
    __args: *mut MemoryPool_PoolImpl_PooledVirtualMemory_ReleaseUpTo_Lambda,
    __args_2: *mut MemoryPool_PooledVirtualMemory,
) -> bool {
    MemoryPool_PoolImpl_PooledVirtualMemory_ReleaseUpTo_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_PooledPage_ref_Lambda_ref_PooledPage_ref_88_8c60c(
    __args: *mut MemoryPool_PoolImpl_PooledPage_ReleaseUpTo_Lambda,
    __args_2: *mut PooledPage,
) -> bool {
    MemoryPool_PoolImpl_PooledPage_ReleaseUpTo_Lambda::call(__args, __args_2)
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
    __args_2: Handle_Map,
) -> MaybeHandle_Map {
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
    __args_2: *const pair_i32_V8StackTraceId,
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
    __args: *mut JsonParser_u8_GetNextNonWhitespaceToken_Lambda,
    __args_2: u8,
) -> bool {
    JsonParser_u8_GetNextNonWhitespaceToken_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_791b2(
    __args: *mut JsonParser_u16_GetNextNonWhitespaceToken_Lambda,
    __args_2: u16,
) -> bool {
    JsonParser_u16_GetNextNonWhitespaceToken_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_64bfa(
    __args: *mut JsonParser_u8_ScanJsonPropertyKey_Lambda,
    __args_2: u8,
) -> bool {
    JsonParser_u8_ScanJsonPropertyKey_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_b1320(
    __args: *mut JsonParser_u16_ScanJsonPropertyKey_Lambda,
    __args_2: u16,
) -> bool {
    JsonParser_u16_ScanJsonPropertyKey_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_a59e(
    __args: *mut PushArgumentsForBuiltin_41fe_Lambda,
    __args_2: ranges_transform_view_iota_view_i32_i32_Lambda_9a615,
) {
    PushArgumentsForBuiltin_41fe_Lambda::call_ec21(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_89d8(
    __args: *mut PushArgumentsForBuiltin_8678_Lambda,
    __args_2: ranges_transform_view_iota_view_i32_i32_Lambda_5fc42,
) {
    PushArgumentsForBuiltin_8678_Lambda::call_b67d(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_5383(
    __args: *mut PushArgumentsForBuiltin_c05e_Lambda,
    __args_2: ranges_transform_view_iota_view_i32_i32_Lambda_7d220,
) {
    PushArgumentsForBuiltin_c05e_Lambda::call_9a46(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Handle_FeedbackVector_ref_Lambda_ref_Handle_FeedbackVector_ref_88_929e8(
    __args: *mut PushArgumentsForBuiltin_ae4c_Lambda,
    __args_2: Handle_FeedbackVector,
) {
    PushArgumentsForBuiltin_ae4c_Lambda::call_Handle_FeedbackVector_ref(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Handle_FeedbackVector_ref_Lambda_ref_Handle_FeedbackVector_ref_88_f31a3(
    __args: *mut PushArgumentsForBuiltin_f8fd_Lambda,
    __args_2: Handle_FeedbackVector,
) {
    PushArgumentsForBuiltin_f8fd_Lambda::call_Handle_FeedbackVector_ref(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Handle_FeedbackVector_ref_Lambda_ref_Handle_FeedbackVector_ref_88_ef32f(
    __args: *mut PushArgumentsForBuiltin_ede6_Lambda,
    __args_2: Handle_FeedbackVector,
) {
    PushArgumentsForBuiltin_ede6_Lambda::call_Handle_FeedbackVector_ref(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Handle_FeedbackVector_ref_Lambda_ref_Handle_FeedbackVector_ref_88_6d36f(
    __args: *mut PushArgumentsForBuiltin_a8a4_Lambda,
    __args_2: Handle_FeedbackVector,
) {
    PushArgumentsForBuiltin_a8a4_Lambda::call_Handle_FeedbackVector_ref(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Operation_Lambda_ref_Operation_ref_88_168db(
    __args: *mut HashNode_BigIntBinaryOperation_Lambda,
    __args_2: *mut Operation,
) -> usize {
    HashNode_BigIntBinaryOperation_Lambda::call_Operation(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Operation_Lambda_ref_Operation_ref_88_78e54(
    __args: *mut HashNode_Float64Compare_Lambda,
    __args_2: *mut Operation,
) -> usize {
    HashNode_Float64Compare_Lambda::call_Operation(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Operation_Lambda_ref_Operation_ref_88_9234a(
    __args: *mut HashNode_Int32Compare_Lambda,
    __args_2: *mut Operation,
) -> usize {
    HashNode_Int32Compare_Lambda::call_Operation(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Operation_Lambda_ref_Operation_ref_88_88be5(
    __args: *mut HashNode_BigIntCompare_Lambda,
    __args_2: *mut Operation,
) -> usize {
    HashNode_BigIntCompare_Lambda::call_Operation(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_bool_Lambda_ref_bool_ref_88_11037(
    __args: *mut HashNode_AssertPeeled_Lambda,
    __args_2: *mut bool,
) -> usize {
    HashNode_AssertPeeled_Lambda::call_bool(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_bool_Lambda_ref_bool_ref_88_aaa1e(
    __args: *mut HashNode_IntPtrToBoolean_Lambda,
    __args_2: *mut bool,
) -> usize {
    HashNode_IntPtrToBoolean_Lambda::call_bool(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_bool_Lambda_ref_bool_ref_88_4fd55(
    __args: *mut HashNode_Float64ToBoolean_Lambda,
    __args_2: *mut bool,
) -> usize {
    HashNode_Float64ToBoolean_Lambda::call_bool(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_bool_Lambda_ref_bool_ref_88_68bc7(
    __args: *mut HashNode_Int32ToBoolean_Lambda,
    __args_2: *mut bool,
) -> usize {
    HashNode_Int32ToBoolean_Lambda::call_bool(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_i32_DeoptimizeReason_Lambda_ref_i32_ref_DeoptimizeReason_ref_88_4f389(
    __args: *mut HashNode_CheckValueEqualsInt32_Lambda,
    __args_2: *mut i32,
    __args_3: *mut DeoptimizeReason,
) -> usize {
    HashNode_CheckValueEqualsInt32_Lambda::call_i32_DeoptimizeReason(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_DeoptimizeReason_Lambda_ref_DeoptimizeReason_ref_88_13567(
    __args: *mut HashNode_CheckDynamicValue_Lambda,
    __args_2: *mut DeoptimizeReason,
) -> usize {
    HashNode_CheckDynamicValue_Lambda::call_DeoptimizeReason(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ExternalArrayType_Lambda_ref_ExternalArrayType_ref_88_516e1(
    __args: *mut HashNode_CheckJSDataViewBounds_Lambda,
    __args_2: *mut ExternalArrayType,
) -> usize {
    HashNode_CheckJSDataViewBounds_Lambda::call_ExternalArrayType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Float64_DeoptimizeReason_Lambda_ref_Float64_ref_DeoptimizeReason_ref_88_8b90b(
    __args: *mut HashNode_CheckFloat64SameValue_Lambda,
    __args_2: *mut Float64,
    __args_3: *mut DeoptimizeReason,
) -> usize {
    HashNode_CheckFloat64SameValue_Lambda::call_Float64_DeoptimizeReason(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Conversion_Lambda_ref_Conversion_ref_88_f4463(
    __args: *mut HashNode_CheckNumber_Lambda,
    __args_2: *mut Object_Conversion,
) -> usize {
    HashNode_CheckNumber_Lambda::call_Conversion(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_fe24(
    __args: *mut HashNode_CheckValue_Lambda,
    __args_2: *mut HeapObjectRef,
    __args_3: *mut DeoptimizeReason,
) -> usize {
    HashNode_CheckValue_Lambda::call_HeapObjectRef_DeoptimizeReason(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_bc66(
    __args: *mut HashNode_CheckValueEqualsString_Lambda,
    __args_2: *mut InternalizedStringRef,
    __args_3: *mut DeoptimizeReason,
) -> usize {
    HashNode_CheckValueEqualsString_Lambda::call_aa91(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NameRef_Lambda_ref_NameRef_ref_88_a1e88(
    __args: *mut HashNode_ThrowReferenceErrorIfTdzHole_Lambda,
    __args_2: *mut NameRef,
) -> usize {
    HashNode_ThrowReferenceErrorIfTdzHole_Lambda::call_NameRef(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_LiteralFlag_Lambda_ref_LiteralFlag_ref_88_51f82(
    __args: *mut HashNode_TestTypeOf_Lambda,
    __args_2: *mut TestTypeOfFlags_LiteralFlag,
) -> usize {
    HashNode_TestTypeOf_Lambda::call_LiteralFlag(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_72ef(
    __args: *mut HashNode_AssertInt32_Lambda,
    __args_2: *mut AssertCondition,
    __args_3: *mut AbortReason,
) -> usize {
    HashNode_AssertInt32_Lambda::call_AssertCondition_AbortReason(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_a374(
    __args: *mut HashNode_CheckInt32Condition_Lambda,
    __args_2: *mut AssertCondition,
    __args_3: *mut DeoptimizeReason,
) -> usize {
    HashNode_CheckInt32Condition_Lambda::call_AssertCondition_DeoptimizeReason(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_CheckType_ac9a(
    __args: *mut HashNode_CheckInstanceType_Lambda,
    __args_2: *mut CheckType,
    __args_3: *mut InstanceType,
    __args_4: *mut InstanceType,
) -> usize {
    HashNode_CheckInstanceType_Lambda::call_CheckType_82d2(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_ec6c3(
    __args: *mut HashNode_CheckJSReceiverOrNullOrUndefined_Lambda,
    __args_2: *mut CheckType,
) -> usize {
    HashNode_CheckJSReceiverOrNullOrUndefined_Lambda::call_CheckType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_7e935(
    __args: *mut HashNode_CheckStringOrOddball_Lambda,
    __args_2: *mut CheckType,
) -> usize {
    HashNode_CheckStringOrOddball_Lambda::call_CheckType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_27480(
    __args: *mut HashNode_CheckStringOrStringWrapper_Lambda,
    __args_2: *mut CheckType,
) -> usize {
    HashNode_CheckStringOrStringWrapper_Lambda::call_CheckType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_6d125(
    __args: *mut HashNode_CheckString_Lambda,
    __args_2: *mut CheckType,
) -> usize {
    HashNode_CheckString_Lambda::call_CheckType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_3dbce(
    __args: *mut HashNode_CheckDetectableCallable_Lambda,
    __args_2: *mut CheckType,
) -> usize {
    HashNode_CheckDetectableCallable_Lambda::call_CheckType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_82a4e(
    __args: *mut HashNode_CheckedObjectToIndex_Lambda,
    __args_2: *mut CheckType,
) -> usize {
    HashNode_CheckedObjectToIndex_Lambda::call_CheckType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_85475(
    __args: *mut HashNode_ToBoolean_Lambda,
    __args_2: *mut CheckType,
) -> usize {
    HashNode_ToBoolean_Lambda::call_CheckType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_29aab(
    __args: *mut HashNode_TestUndetectable_Lambda,
    __args_2: *mut CheckType,
) -> usize {
    HashNode_TestUndetectable_Lambda::call_CheckType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_3d0f6(
    __args: *mut HashNode_ToBooleanLogicalNot_Lambda,
    __args_2: *mut CheckType,
) -> usize {
    HashNode_ToBooleanLogicalNot_Lambda::call_CheckType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_af909(
    __args: *mut HashNode_CheckSymbol_Lambda,
    __args_2: *mut CheckType,
) -> usize {
    HashNode_CheckSymbol_Lambda::call_CheckType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_642e9(
    __args: *mut HashNode_CheckedInternalizedString_Lambda,
    __args_2: *mut CheckType,
) -> usize {
    HashNode_CheckedInternalizedString_Lambda::call_CheckType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Ieee754Function_Lambda_ref_Ieee754Function_ref_88_ba7ea(
    __args: *mut HashNode_Float64Ieee754Binary_Lambda,
    __args_2: *mut Float64Ieee754Binary_Ieee754Function,
) -> usize {
    HashNode_Float64Ieee754Binary_Lambda::call_Ieee754Function(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Ieee754Function_Lambda_ref_Ieee754Function_ref_88_476dd(
    __args: *mut HashNode_Float64Ieee754Unary_Lambda,
    __args_2: *mut Float64Ieee754Unary_Ieee754Function,
) -> usize {
    HashNode_Float64Ieee754Unary_Lambda::call_Ieee754Function(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Kind_Lambda_ref_Kind_ref_88_9614a(
    __args: *mut HashNode_Float64Round_Lambda,
    __args_2: *mut Float64Round_Kind,
) -> usize {
    HashNode_Float64Round_Lambda::call_Kind(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NodeType_Lambda_ref_NodeType_ref_88_1aa15(
    __args: *mut HashNode_21b5_Lambda,
    __args_2: *mut NodeType,
) -> usize {
    HashNode_21b5_Lambda::call_NodeType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NodeType_Lambda_ref_NodeType_ref_88_4a292(
    __args: *mut HashNode_cfbf_Lambda,
    __args_2: *mut NodeType,
) -> usize {
    HashNode_cfbf_Lambda::call_NodeType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NodeType_Lambda_ref_NodeType_ref_88_bcb76(
    __args: *mut HashNode_CheckedNumberOrOddballToFloat64_Lambda,
    __args_2: *mut NodeType,
) -> usize {
    HashNode_CheckedNumberOrOddballToFloat64_Lambda::call_NodeType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NodeType_Lambda_ref_NodeType_ref_88_88d36(
    __args: *mut HashNode_a6e5_Lambda,
    __args_2: *mut NodeType,
) -> usize {
    HashNode_a6e5_Lambda::call_NodeType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NodeType_Lambda_ref_NodeType_ref_88_26139(
    __args: *mut HashNode_c78b_Lambda,
    __args_2: *mut NodeType,
) -> usize {
    HashNode_c78b_Lambda::call_NodeType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NodeType_Lambda_ref_NodeType_ref_88_180a5(
    __args: *mut HashNode_UnsafeNumberOrOddballToFloat64_Lambda,
    __args_2: *mut NodeType,
) -> usize {
    HashNode_UnsafeNumberOrOddballToFloat64_Lambda::call_NodeType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NumberConversionMode_Lambda_ref_NumberConversionMode_ref_88_0d627(
    __args: *mut HashNode_HoleyFloat64ToTagged_Lambda,
    __args_2: *mut NumberConversionMode,
) -> usize {
    HashNode_HoleyFloat64ToTagged_Lambda::call_NumberConversionMode(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NumberConversionMode_Lambda_ref_NumberConversionMode_ref_88_8513a(
    __args: *mut HashNode_Int32ToNumber_Lambda,
    __args_2: *mut NumberConversionMode,
) -> usize {
    HashNode_Int32ToNumber_Lambda::call_NumberConversionMode(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NumberConversionMode_Lambda_ref_NumberConversionMode_ref_88_d16f5(
    __args: *mut HashNode_Float64ToTagged_Lambda,
    __args_2: *mut NumberConversionMode,
) -> usize {
    HashNode_Float64ToTagged_Lambda::call_NumberConversionMode(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_StringEqualInputMode_Lambda_ref_StringEqualInputMode_ref_88_e5557(
    __args: *mut HashNode_StringEqual_Lambda,
    __args_2: *mut StringEqualInputMode,
) -> usize {
    HashNode_StringEqual_Lambda::call_StringEqualInputMode(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_289ca(__args: *mut HashNode_BigIntNegate_Lambda) -> usize {
    HashNode_BigIntNegate_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_8329b(__args: *mut HashNode_Int32CountLeadingZeros_Lambda) -> usize {
    HashNode_Int32CountLeadingZeros_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_d7366(__args: *mut HashNode_Float64SpeculateSafeAdd_Lambda) -> usize {
    HashNode_Float64SpeculateSafeAdd_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_8cf3d(__args: *mut HashNode_Int32BitwiseOr_Lambda) -> usize {
    HashNode_Int32BitwiseOr_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_e561d(__args: *mut HashNode_CheckNotHole_Lambda) -> usize {
    HashNode_CheckNotHole_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_c53ef(__args: *mut HashNode_Uint32ToNumber_Lambda) -> usize {
    HashNode_Uint32ToNumber_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_95f5e(
    __args: *mut HashNode_CheckedHoleyFloat64ToInt32_Lambda,
) -> usize {
    HashNode_CheckedHoleyFloat64ToInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_4768d(__args: *mut HashNode_Int32ShiftRightLogical_Lambda) -> usize {
    HashNode_Int32ShiftRightLogical_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_a37cd(__args: *mut HashNode_AssertRangeFloat64_Lambda) -> usize {
    HashNode_AssertRangeFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_23844(__args: *mut HashNode_Int32ShiftRight_Lambda) -> usize {
    HashNode_Int32ShiftRight_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_86b45(__args: *mut HashNode_Trap_Lambda) -> usize {
    HashNode_Trap_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_b05c9(__args: *mut HashNode_Float64Sqrt_Lambda) -> usize {
    HashNode_Float64Sqrt_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_fcb63(__args: *mut HashNode_ChangeInt32ToFloat64_Lambda) -> usize {
    HashNode_ChangeInt32ToFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_c40c3(__args: *mut HashNode_Float64Divide_Lambda) -> usize {
    HashNode_Float64Divide_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_fafeb(__args: *mut HashNode_Float64ToSilencedFloat64_Lambda) -> usize {
    HashNode_Float64ToSilencedFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_5896e(
    __args: *mut HashNode_HoleyFloat64IsUndefinedOrHole_Lambda,
) -> usize {
    HashNode_HoleyFloat64IsUndefinedOrHole_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_97988(__args: *mut HashNode_CheckFloat64IsSmi_Lambda) -> usize {
    HashNode_CheckFloat64IsSmi_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_066e0(__args: *mut HashNode_CheckHeapObject_Lambda) -> usize {
    HashNode_CheckHeapObject_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_202e0(__args: *mut HashNode_CheckSmi_Lambda) -> usize {
    HashNode_CheckSmi_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_dbe9d(__args: *mut HashNode_Int32AddWithOverflow_Lambda) -> usize {
    HashNode_Int32AddWithOverflow_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_e0885(__args: *mut HashNode_ChangeUint32ToFloat64_Lambda) -> usize {
    HashNode_ChangeUint32ToFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_8836b(__args: *mut HashNode_LogicalNot_Lambda) -> usize {
    HashNode_LogicalNot_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_eb03c(__args: *mut HashNode_Float64ToString_Lambda) -> usize {
    HashNode_Float64ToString_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_11e8f(__args: *mut HashNode_Int32ModulusWithOverflow_Lambda) -> usize {
    HashNode_Int32ModulusWithOverflow_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_3ffab(__args: *mut HashNode_Dead_Lambda) -> usize {
    HashNode_Dead_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_b0d0c(__args: *mut HashNode_4151_Lambda) -> usize {
    HashNode_4151_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_8507a(__args: *mut HashNode_TaggedEqual_Lambda) -> usize {
    HashNode_TaggedEqual_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_d5e19(__args: *mut HashNode_CheckedSmiUntag_Lambda) -> usize {
    HashNode_CheckedSmiUntag_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_5fa8e(__args: *mut HashNode_SmiToString_Lambda) -> usize {
    HashNode_SmiToString_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_4a147(__args: *mut HashNode_Float64Abs_Lambda) -> usize {
    HashNode_Float64Abs_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_31ce9(
    __args: *mut HashNode_Int32MultiplyWithOverflow_Lambda,
) -> usize {
    HashNode_Int32MultiplyWithOverflow_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_65e66(__args: *mut HashNode_CheckedSmiTagFloat64_Lambda) -> usize {
    HashNode_CheckedSmiTagFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_a38f3(__args: *mut HashNode_CheckedSmiDecrement_Lambda) -> usize {
    HashNode_CheckedSmiDecrement_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_9783a(__args: *mut HashNode_CheckedIntPtrToInt32_Lambda) -> usize {
    HashNode_CheckedIntPtrToInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_8fd05(__args: *mut HashNode_AssertRangeInt32_Lambda) -> usize {
    HashNode_AssertRangeInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_f1090(__args: *mut HashNode_Int32Multiply_Lambda) -> usize {
    HashNode_Int32Multiply_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_84b07(__args: *mut HashNode_TurbofanStaticAssert_Lambda) -> usize {
    HashNode_TurbofanStaticAssert_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_b130a(__args: *mut HashNode_Int32Subtract_Lambda) -> usize {
    HashNode_Int32Subtract_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_3cb34(__args: *mut HashNode_Int32BitwiseXor_Lambda) -> usize {
    HashNode_Int32BitwiseXor_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_01282(__args: *mut HashNode_CheckedNumberToFloat64_Lambda) -> usize {
    HashNode_CheckedNumberToFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_8e348(__args: *mut HashNode_42db_Lambda) -> usize {
    HashNode_42db_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_a4fd5(__args: *mut HashNode_UnsafeSmiTagIntPtr_Lambda) -> usize {
    HashNode_UnsafeSmiTagIntPtr_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_58185(__args: *mut HashNode_Int32AbsWithOverflow_Lambda) -> usize {
    HashNode_Int32AbsWithOverflow_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_81604(__args: *mut HashNode_CheckedIntPtrToUint32_Lambda) -> usize {
    HashNode_CheckedIntPtrToUint32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_6731c(__args: *mut HashNode_UnsafeSmiTagFloat64_Lambda) -> usize {
    HashNode_UnsafeSmiTagFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_12049(__args: *mut HashNode_Int32ShiftLeft_Lambda) -> usize {
    HashNode_Int32ShiftLeft_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_9af07(__args: *mut HashNode_UnsafeSmiTagUint32_Lambda) -> usize {
    HashNode_UnsafeSmiTagUint32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_8d4b7(
    __args: *mut HashNode_TruncateHoleyFloat64ToInt32_Lambda,
) -> usize {
    HashNode_TruncateHoleyFloat64ToInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_14e55(__args: *mut HashNode_Int32Increment_Lambda) -> usize {
    HashNode_Int32Increment_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_b34c8(__args: *mut HashNode_CheckNotUndefined_Lambda) -> usize {
    HashNode_CheckNotUndefined_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_fca54(__args: *mut HashNode_UnsafeNumberToFloat64_Lambda) -> usize {
    HashNode_UnsafeNumberToFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_6d05a(__args: *mut HashNode_Float64Add_Lambda) -> usize {
    HashNode_Float64Add_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_73aed(__args: *mut HashNode_Float64Exponentiate_Lambda) -> usize {
    HashNode_Float64Exponentiate_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_024f8(__args: *mut HashNode_Float64Subtract_Lambda) -> usize {
    HashNode_Float64Subtract_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_388e8(__args: *mut HashNode_3e7f_Lambda) -> usize {
    HashNode_3e7f_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_dfc05(__args: *mut HashNode_CheckInt32IsSmi_Lambda) -> usize {
    HashNode_CheckInt32IsSmi_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_fb8ee(__args: *mut HashNode_CheckedSmiTagIntPtr_Lambda) -> usize {
    HashNode_CheckedSmiTagIntPtr_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_46f43(
    __args: *mut HashNode_UnsafeHoleyFloat64ToInt32_Lambda,
) -> usize {
    HashNode_UnsafeHoleyFloat64ToInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_99a49(__args: *mut HashNode_577b_Lambda) -> usize {
    HashNode_577b_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_c3969(
    __args: *mut HashNode_CheckedFloat64ToSmiSizedInt32_Lambda,
) -> usize {
    HashNode_CheckedFloat64ToSmiSizedInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_600a7(__args: *mut HashNode_ConstantGapMove_Lambda) -> usize {
    HashNode_ConstantGapMove_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_09e99(__args: *mut HashNode_ChangeIntPtrToFloat64_Lambda) -> usize {
    HashNode_ChangeIntPtrToFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_7dde7(__args: *mut HashNode_Float64CountLeadingZeros_Lambda) -> usize {
    HashNode_Float64CountLeadingZeros_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_bed74(__args: *mut HashNode_GapMove_Lambda) -> usize {
    HashNode_GapMove_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_c988b(__args: *mut HashNode_Float64Modulus_Lambda) -> usize {
    HashNode_Float64Modulus_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_1bfe5(
    __args: *mut HashNode_Int32MultiplyOverflownBits_Lambda,
) -> usize {
    HashNode_Int32MultiplyOverflownBits_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_614c5(__args: *mut HashNode_CheckedSmiTagInt32_Lambda) -> usize {
    HashNode_CheckedSmiTagInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_29a5a(__args: *mut HashNode_NumberToString_Lambda) -> usize {
    HashNode_NumberToString_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_61fe8(
    __args: *mut HashNode_CheckedHoleyFloat64ToFloat64_Lambda,
) -> usize {
    HashNode_CheckedHoleyFloat64ToFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_56416(
    __args: *mut HashNode_Int32SubtractWithOverflow_Lambda,
) -> usize {
    HashNode_Int32SubtractWithOverflow_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_447e1(
    __args: *mut HashNode_TruncateFloat64AsSafeIntToInt32_Lambda,
) -> usize {
    HashNode_TruncateFloat64AsSafeIntToInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_78a60(__args: *mut HashNode_UnsafeSmiTagHoleyFloat64_Lambda) -> usize {
    HashNode_UnsafeSmiTagHoleyFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_d7371(__args: *mut HashNode_ec75_Lambda) -> usize {
    HashNode_ec75_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_d6587(__args: *mut HashNode_ConvertHoleToUndefined_Lambda) -> usize {
    HashNode_ConvertHoleToUndefined_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_4571f(__args: *mut HashNode_TruncateFloat64ToInt32_Lambda) -> usize {
    HashNode_TruncateFloat64ToInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_0c2ae(__args: *mut HashNode_Float64Negate_Lambda) -> usize {
    HashNode_Float64Negate_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_9fa5d(__args: *mut HashNode_Int32Decrement_Lambda) -> usize {
    HashNode_Int32Decrement_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_84e77(__args: *mut HashNode_Float64Multiply_Lambda) -> usize {
    HashNode_Float64Multiply_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_88e51(
    __args: *mut HashNode_Int32IncrementWithOverflow_Lambda,
) -> usize {
    HashNode_Int32IncrementWithOverflow_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_eecda(__args: *mut HashNode_CheckedSmiSizedInt32_Lambda) -> usize {
    HashNode_CheckedSmiSizedInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_19383(
    __args: *mut HashNode_ChangeInt32ToHoleyFloat64_Lambda,
) -> usize {
    HashNode_ChangeInt32ToHoleyFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_2a78e(__args: *mut HashNode_CheckedFloat64ToUint32_Lambda) -> usize {
    HashNode_CheckedFloat64ToUint32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_75282(__args: *mut HashNode_Int32Divide_Lambda) -> usize {
    HashNode_Int32Divide_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_808e8(__args: *mut HashNode_Float64Min_Lambda) -> usize {
    HashNode_Float64Min_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_bc6c4(__args: *mut HashNode_CheckedFloat64ToInt32_Lambda) -> usize {
    HashNode_CheckedFloat64ToInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_7339d(__args: *mut HashNode_CheckTypedArrayBounds_Lambda) -> usize {
    HashNode_CheckTypedArrayBounds_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_10800(__args: *mut HashNode_UnsafeInt32ToUint32_Lambda) -> usize {
    HashNode_UnsafeInt32ToUint32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_5cae9(__args: *mut HashNode_CheckedUint32ToInt32_Lambda) -> usize {
    HashNode_CheckedUint32ToInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_d7398(
    __args: *mut HashNode_CheckDerivedConstructResult_Lambda,
) -> usize {
    HashNode_CheckDerivedConstructResult_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_c5b34(__args: *mut HashNode_UnwrapStringWrapper_Lambda) -> usize {
    HashNode_UnwrapStringWrapper_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_d0923(__args: *mut HashNode_CheckedSmiTagUint32_Lambda) -> usize {
    HashNode_CheckedSmiTagUint32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_8e358(__args: *mut HashNode_UnsafeSmiTagInt32_Lambda) -> usize {
    HashNode_UnsafeSmiTagInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_89073(__args: *mut HashNode_d947_Lambda) -> usize {
    HashNode_d947_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_08893(
    __args: *mut HashNode_ChangeUint32ToHoleyFloat64_Lambda,
) -> usize {
    HashNode_ChangeUint32ToHoleyFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_a4831(__args: *mut HashNode_Int32BitwiseAnd_Lambda) -> usize {
    HashNode_Int32BitwiseAnd_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_ff51c(__args: *mut HashNode_CheckConstructResult_Lambda) -> usize {
    HashNode_CheckConstructResult_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_a1632(__args: *mut HashNode_UnsafeSmiUntag_Lambda) -> usize {
    HashNode_UnsafeSmiUntag_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_1ee30(__args: *mut HashNode_CheckedNumberToInt32_Lambda) -> usize {
    HashNode_CheckedNumberToInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_aeea5(__args: *mut HashNode_NewConsString_Lambda) -> usize {
    HashNode_NewConsString_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_161b3(__args: *mut HashNode_TaggedNotEqual_Lambda) -> usize {
    HashNode_TaggedNotEqual_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_9d583(__args: *mut HashNode_Int32NegateWithOverflow_Lambda) -> usize {
    HashNode_Int32NegateWithOverflow_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_2fcdb(__args: *mut HashNode_Float64ToUint8Clamped_Lambda) -> usize {
    HashNode_Float64ToUint8Clamped_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_5fa8b(
    __args: *mut HashNode_ThrowSuperNotCalledIfTdzHole_Lambda,
) -> usize {
    HashNode_ThrowSuperNotCalledIfTdzHole_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_b3f80(
    __args: *mut HashNode_ThrowIfNotSuperConstructor_Lambda,
) -> usize {
    HashNode_ThrowIfNotSuperConstructor_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_00d29(__args: *mut HashNode_Int32ToString_Lambda) -> usize {
    HashNode_Int32ToString_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_a2af8(__args: *mut HashNode_TaggedCountLeadingZeros_Lambda) -> usize {
    HashNode_TaggedCountLeadingZeros_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_e2266(
    __args: *mut HashNode_Int32DecrementWithOverflow_Lambda,
) -> usize {
    HashNode_Int32DecrementWithOverflow_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_5854a(__args: *mut HashNode_StringConcat_Lambda) -> usize {
    HashNode_StringConcat_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_c024a(__args: *mut HashNode_CheckedSmiIncrement_Lambda) -> usize {
    HashNode_CheckedSmiIncrement_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_bdad3(__args: *mut HashNode_Float64RoundToFloat32_Lambda) -> usize {
    HashNode_Float64RoundToFloat32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_94e97(__args: *mut HashNode_UnsafeFloat64ToInt32_Lambda) -> usize {
    HashNode_UnsafeFloat64ToInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_f38ea(__args: *mut HashNode_CheckIntPtrIsSmi_Lambda) -> usize {
    HashNode_CheckIntPtrIsSmi_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_7d02d(__args: *mut HashNode_Int32BitwiseNot_Lambda) -> usize {
    HashNode_Int32BitwiseNot_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_7f9a4(__args: *mut HashNode_Uint32ToUint8Clamped_Lambda) -> usize {
    HashNode_Uint32ToUint8Clamped_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_66bdc(
    __args: *mut HashNode_AssertEscapeAnalysisElided_Lambda,
) -> usize {
    HashNode_AssertEscapeAnalysisElided_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_ff3bc(__args: *mut HashNode_CheckUint32IsSmi_Lambda) -> usize {
    HashNode_CheckUint32IsSmi_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_e6e4f(__args: *mut HashNode_038f_Lambda) -> usize {
    HashNode_038f_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_afc95(__args: *mut HashNode_IntPtrToNumber_Lambda) -> usize {
    HashNode_IntPtrToNumber_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_d7b85(
    __args: *mut HashNode_CheckedHoleyFloat64ToUint32_Lambda,
) -> usize {
    HashNode_CheckedHoleyFloat64ToUint32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_0773d(__args: *mut HashNode_ConsStringMap_Lambda) -> usize {
    HashNode_ConsStringMap_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_2b3b7(__args: *mut HashNode_Int32ToUint8Clamped_Lambda) -> usize {
    HashNode_Int32ToUint8Clamped_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_73f3e(__args: *mut HashNode_Int32Add_Lambda) -> usize {
    HashNode_Int32Add_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_88495(
    __args: *mut HashNode_ChangeFloat64ToHoleyFloat64_Lambda,
) -> usize {
    HashNode_ChangeFloat64ToHoleyFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_90279(__args: *mut HashNode_CheckHoleyFloat64IsSmi_Lambda) -> usize {
    HashNode_CheckHoleyFloat64IsSmi_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_28b92(__args: *mut HashNode_CheckedInt32ToUint32_Lambda) -> usize {
    HashNode_CheckedInt32ToUint32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_bd596(__args: *mut HashNode_Float64SameValue_Lambda) -> usize {
    HashNode_Float64SameValue_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_332d0(__args: *mut HashNode_ThrowIfNotCallable_Lambda) -> usize {
    HashNode_ThrowIfNotCallable_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_f2ee0(
    __args: *mut HashNode_CheckedSmiTagHoleyFloat64_Lambda,
) -> usize {
    HashNode_CheckedSmiTagHoleyFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_555f8(__args: *mut HashNode_Float64Max_Lambda) -> usize {
    HashNode_Float64Max_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_f5b04(__args: *mut HashNode_Int32DivideWithOverflow_Lambda) -> usize {
    HashNode_Int32DivideWithOverflow_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_318dd(
    __args: *mut HashNode_BuiltinStringFromCharCode_Lambda,
) -> usize {
    HashNode_BuiltinStringFromCharCode_Lambda::call(__args)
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
    __args_2: pair_InstanceType_MapRef,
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
pub unsafe fn __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_3bdb6(
    __args: *mut VarargsNodeTMixin_4_b56e_args_from_to_Lambda,
    __args_2: i32,
) -> Input {
    VarargsNodeTMixin_4_b56e_args_from_to_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_81a9d(
    __args: *mut VarargsNodeTMixin_3_35b0_args_from_to_Lambda,
    __args_2: i32,
) -> Input {
    VarargsNodeTMixin_3_35b0_args_from_to_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_febb8(
    __args: *mut VarargsNodeTMixin_4_3d54_args_from_to_Lambda,
    __args_2: i32,
) -> Input {
    VarargsNodeTMixin_4_3d54_args_from_to_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_ba86f(
    __args: *mut VarargsNodeTMixin_1_8cf1_args_from_to_Lambda,
    __args_2: i32,
) -> Input {
    VarargsNodeTMixin_1_8cf1_args_from_to_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_a9d83(
    __args: *mut VarargsNodeTMixin_1_260e_args_from_to_Lambda,
    __args_2: i32,
) -> Input {
    VarargsNodeTMixin_1_260e_args_from_to_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_33f5a(
    __args: *mut VarargsNodeTMixin_3_5bfd_args_from_to_Lambda,
    __args_2: i32,
) -> Input {
    VarargsNodeTMixin_3_5bfd_args_from_to_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_41706(
    __args: *mut VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call_args_from_to_Lambda,
    __args_2: i32,
) -> Input {
    VarargsNodeTMixin_2_NodeTMixin_ValueNode_Call_Call_args_from_to_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_c473e(
    __args: *mut VarargsNodeTMixin_4_a083_args_from_to_Lambda,
    __args_2: i32,
) -> Input {
    VarargsNodeTMixin_4_a083_args_from_to_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_2cebf(
    __args: *mut VarargsNodeTMixin_2_dc14_args_from_to_Lambda,
    __args_2: i32,
) -> Input {
    VarargsNodeTMixin_2_dc14_args_from_to_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_463ac(
    __args: *mut KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_680,
    __args_2: MapRef,
) -> bool {
    KnownNodeAspects_ClearUnstableNodeAspectsForElementsTransition_Lambda_680::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_ref_Lambda_ref_MapRef_ref_88_1fbb8(
    __args: *mut KnownMapsMerger_Vector_const_MapRef_RequestedMapsAdmitSmis_Lambda,
    __args_2: MapRef,
) -> bool {
    KnownMapsMerger_Vector_const_MapRef_RequestedMapsAdmitSmis_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_8b678(
    __args: *mut KnownMapsMerger_ZoneCompactSet_MapRef_RequestedMapsAdmitSmis_Lambda,
    __args_2: MapRef,
) -> bool {
    KnownMapsMerger_ZoneCompactSet_MapRef_RequestedMapsAdmitSmis_Lambda::call(__args, __args_2)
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
    CommonSubexpressionEliminationProcessor_f600_TryCSE_BigIntCompare_Lambda::call_Operation(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Operation_Lambda_ref_Operation_ref_88_bf6b3(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Compare_Lambda,
    __args_2: *mut Operation,
) -> *mut Float64Compare {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Compare_Lambda::call_Operation(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Operation_Lambda_ref_Operation_ref_88_45537(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Compare_Lambda,
    __args_2: *mut Operation,
) -> *mut Int32Compare {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Compare_Lambda::call_Operation(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Operation_Lambda_ref_Operation_ref_88_37f7f(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_BigIntBinaryOperation_Lambda,
    __args_2: *mut Operation,
) -> *mut BigIntBinaryOperation {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_BigIntBinaryOperation_Lambda::call_Operation(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_bool_Lambda_ref_bool_ref_88_8a199(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ToBoolean_Lambda,
    __args_2: *mut bool,
) -> *mut Int32ToBoolean {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ToBoolean_Lambda::call_bool(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_bool_Lambda_ref_bool_ref_88_373a4(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_IntPtrToBoolean_Lambda,
    __args_2: *mut bool,
) -> *mut IntPtrToBoolean {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_IntPtrToBoolean_Lambda::call_bool(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_bool_Lambda_ref_bool_ref_88_e4f2d(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToBoolean_Lambda,
    __args_2: *mut bool,
) -> *mut Float64ToBoolean {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToBoolean_Lambda::call_bool(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_bool_Lambda_ref_bool_ref_88_df405(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_AssertPeeled_Lambda,
    __args_2: *mut bool,
) -> *mut AssertPeeled {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_AssertPeeled_Lambda::call_bool(__args, __args_2)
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
pub unsafe fn __Cr___invoke_Lambda_DeoptimizeReason_Lambda_ref_DeoptimizeReason_ref_88_1e13a(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckDynamicValue_Lambda,
    __args_2: *mut DeoptimizeReason,
) -> *mut CheckDynamicValue {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckDynamicValue_Lambda::call_DeoptimizeReason(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ExternalArrayType_Lambda_ref_ExternalArrayType_ref_88_06e3d(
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
pub unsafe fn __Cr___invoke_Lambda_Conversion_Lambda_ref_Conversion_ref_88_bb5d6(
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
pub unsafe fn __Cr___invoke_Lambda_LiteralFlag_Lambda_ref_LiteralFlag_ref_88_47122(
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
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckStringOrOddball_Lambda::call_CheckType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_4558f(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckDetectableCallable_Lambda,
    __args_2: *mut CheckType,
) -> *mut CheckDetectableCallable {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckDetectableCallable_Lambda::call_CheckType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_51b6a(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckStringOrStringWrapper_Lambda,
    __args_2: *mut CheckType,
) -> *mut CheckStringOrStringWrapper {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckStringOrStringWrapper_Lambda::call_CheckType(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_51cfd(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_ToBooleanLogicalNot_Lambda,
    __args_2: *mut CheckType,
) -> *mut ToBooleanLogicalNot {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ToBooleanLogicalNot_Lambda::call_CheckType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_9a3fc(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckString_Lambda,
    __args_2: *mut CheckType,
) -> *mut CheckString {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckString_Lambda::call_CheckType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_37e33(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedObjectToIndex_Lambda,
    __args_2: *mut CheckType,
) -> *mut CheckedObjectToIndex {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedObjectToIndex_Lambda::call_CheckType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_73ec7(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_TestUndetectable_Lambda,
    __args_2: *mut CheckType,
) -> *mut TestUndetectable {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_TestUndetectable_Lambda::call_CheckType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_3cead(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_ToBoolean_Lambda,
    __args_2: *mut CheckType,
) -> *mut ToBoolean {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ToBoolean_Lambda::call_CheckType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_34612(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckSymbol_Lambda,
    __args_2: *mut CheckType,
) -> *mut CheckSymbol {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckSymbol_Lambda::call_CheckType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_070f2(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedInternalizedString_Lambda,
    __args_2: *mut CheckType,
) -> *mut CheckedInternalizedString {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedInternalizedString_Lambda::call_CheckType(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_CheckType_Lambda_ref_CheckType_ref_88_d7554(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckJSReceiverOrNullOrUndefined_Lambda,
    __args_2: *mut CheckType,
) -> *mut CheckJSReceiverOrNullOrUndefined {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckJSReceiverOrNullOrUndefined_Lambda::call_CheckType(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Ieee754Function_Lambda_ref_Ieee754Function_ref_88_f5f01(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Ieee754Binary_Lambda,
    __args_2: *mut Float64Ieee754Binary_Ieee754Function,
) -> *mut Float64Ieee754Binary {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Ieee754Binary_Lambda::call_Ieee754Function(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Ieee754Function_Lambda_ref_Ieee754Function_ref_88_0852b(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Ieee754Unary_Lambda,
    __args_2: *mut Float64Ieee754Unary_Ieee754Function,
) -> *mut Float64Ieee754Unary {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Ieee754Unary_Lambda::call_Ieee754Function(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Kind_Lambda_ref_Kind_ref_88_a3d68(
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
    CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeNumberOrOddballToFloat64_Lambda::call_NodeType(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NodeType_Lambda_ref_NodeType_ref_88_f9275(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_7d63_Lambda,
    __args_2: *mut NodeType,
) -> *mut TruncateCheckedNumberOrOddballToInt32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_7d63_Lambda::call_NodeType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NodeType_Lambda_ref_NodeType_ref_88_7bbdc(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedNumberOrOddballToFloat64_Lambda,
    __args_2: *mut NodeType,
) -> *mut CheckedNumberOrOddballToFloat64 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedNumberOrOddballToFloat64_Lambda::call_NodeType(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NodeType_Lambda_ref_NodeType_ref_88_06c87(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_e766_Lambda,
    __args_2: *mut NodeType,
) -> *mut UnsafeNumberOrOddballToHoleyFloat64 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_e766_Lambda::call_NodeType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NodeType_Lambda_ref_NodeType_ref_88_b11c5(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_8785_Lambda,
    __args_2: *mut NodeType,
) -> *mut TruncateUnsafeNumberOrOddballToInt32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_8785_Lambda::call_NodeType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NodeType_Lambda_ref_NodeType_ref_88_5939e(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_67e9_Lambda,
    __args_2: *mut NodeType,
) -> *mut CheckedNumberOrOddballToHoleyFloat64 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_67e9_Lambda::call_NodeType(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NumberConversionMode_Lambda_ref_NumberConversionMode_ref_88_2afab(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_HoleyFloat64ToTagged_Lambda,
    __args_2: *mut NumberConversionMode,
) -> *mut HoleyFloat64ToTagged {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_HoleyFloat64ToTagged_Lambda::call_NumberConversionMode(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NumberConversionMode_Lambda_ref_NumberConversionMode_ref_88_3520a(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToTagged_Lambda,
    __args_2: *mut NumberConversionMode,
) -> *mut Float64ToTagged {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToTagged_Lambda::call_NumberConversionMode(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_NumberConversionMode_Lambda_ref_NumberConversionMode_ref_88_c4035(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ToNumber_Lambda,
    __args_2: *mut NumberConversionMode,
) -> *mut Int32ToNumber {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ToNumber_Lambda::call_NumberConversionMode(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_StringEqualInputMode_Lambda_ref_StringEqualInputMode_ref_88_2f880(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_StringEqual_Lambda,
    __args_2: *mut StringEqualInputMode,
) -> *mut StringEqual {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_StringEqual_Lambda::call_StringEqualInputMode(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_2b91f(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeInt32ToUint32_Lambda,
) -> *mut UnsafeInt32ToUint32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeInt32ToUint32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_310ea(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedFloat64ToUint32_Lambda,
) -> *mut CheckedFloat64ToUint32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedFloat64ToUint32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_612f8(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiDecrement_Lambda,
) -> *mut CheckedSmiDecrement {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiDecrement_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_79517(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_1d5b_Lambda,
) -> *mut TruncateCheckedNumberAsSafeIntToInt32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_1d5b_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_1a7ce(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToString_Lambda,
) -> *mut Float64ToString {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToString_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_c8132(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckUint32IsSmi_Lambda,
) -> *mut CheckUint32IsSmi {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckUint32IsSmi_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_87d50(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_SmiToString_Lambda,
) -> *mut SmiToString {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_SmiToString_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_44a06(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiTagUint32_Lambda,
) -> *mut CheckedSmiTagUint32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiTagUint32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_93c83(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedHoleyFloat64ToFloat64_Lambda,
) -> *mut CheckedHoleyFloat64ToFloat64 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedHoleyFloat64ToFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_7ead4(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_TurbofanStaticAssert_Lambda,
) -> *mut TurbofanStaticAssert {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_TurbofanStaticAssert_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_dfc4d(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Divide_Lambda,
) -> *mut Int32Divide {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Divide_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_10e73(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToUint8Clamped_Lambda,
) -> *mut Float64ToUint8Clamped {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToUint8Clamped_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_af284(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Divide_Lambda,
) -> *mut Float64Divide {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Divide_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_14524(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_TruncateFloat64AsSafeIntToInt32_Lambda,
) -> *mut TruncateFloat64AsSafeIntToInt32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_TruncateFloat64AsSafeIntToInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_5cfe4(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ToUint8Clamped_Lambda,
) -> *mut Int32ToUint8Clamped {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ToUint8Clamped_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_83f77(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_NewConsString_Lambda,
) -> *mut NewConsString {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_NewConsString_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_1c787(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_TaggedNotEqual_Lambda,
) -> *mut TaggedNotEqual {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_TaggedNotEqual_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_ad6e8(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_ChangeUint32ToFloat64_Lambda,
) -> *mut ChangeUint32ToFloat64 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ChangeUint32ToFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_e278f(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_6ab9_Lambda,
) -> *mut TruncateUnsafeNumberAsSafeIntToInt32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_6ab9_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_2e2e1(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Dead_Lambda,
) -> *mut Dead {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Dead_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_fe5dc(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32BitwiseAnd_Lambda,
) -> *mut Int32BitwiseAnd {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32BitwiseAnd_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_1bc9a(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32SubtractWithOverflow_Lambda,
) -> *mut Int32SubtractWithOverflow {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32SubtractWithOverflow_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_cfbb7(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiTagInt32_Lambda,
) -> *mut CheckedSmiTagInt32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiTagInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_efdf4(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_ChangeInt32ToFloat64_Lambda,
) -> *mut ChangeInt32ToFloat64 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ChangeInt32ToFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_66427(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Increment_Lambda,
) -> *mut Int32Increment {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Increment_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_c1a52(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32BitwiseNot_Lambda,
) -> *mut Int32BitwiseNot {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32BitwiseNot_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_c78ab(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_ChangeInt32ToHoleyFloat64_Lambda,
) -> *mut ChangeInt32ToHoleyFloat64 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ChangeInt32ToHoleyFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_762dd(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiUntag_Lambda,
) -> *mut CheckedSmiUntag {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiUntag_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_358a9(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_UnwrapStringWrapper_Lambda,
) -> *mut UnwrapStringWrapper {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_UnwrapStringWrapper_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_aaaee(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Subtract_Lambda,
) -> *mut Int32Subtract {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Subtract_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_2114d(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckIntPtrIsSmi_Lambda,
) -> *mut CheckIntPtrIsSmi {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckIntPtrIsSmi_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_2c375(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedNumberToFloat64_Lambda,
) -> *mut CheckedNumberToFloat64 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedNumberToFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_425f8(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckInt32IsSmi_Lambda,
) -> *mut CheckInt32IsSmi {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckInt32IsSmi_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_a009b(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32IncrementWithOverflow_Lambda,
) -> *mut Int32IncrementWithOverflow {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32IncrementWithOverflow_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_50eb9(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeSmiTagInt32_Lambda,
) -> *mut UnsafeSmiTagInt32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeSmiTagInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_ad4b9(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Exponentiate_Lambda,
) -> *mut Float64Exponentiate {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Exponentiate_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_ed78a(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiSizedInt32_Lambda,
) -> *mut CheckedSmiSizedInt32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiSizedInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_ba7fc(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeFloat64ToInt32_Lambda,
) -> *mut UnsafeFloat64ToInt32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeFloat64ToInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_f0edc(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckDerivedConstructResult_Lambda,
) -> *mut CheckDerivedConstructResult {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckDerivedConstructResult_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_2c9de(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeSmiTagUint32_Lambda,
) -> *mut UnsafeSmiTagUint32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeSmiTagUint32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_f3414(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_TruncateFloat64ToInt32_Lambda,
) -> *mut TruncateFloat64ToInt32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_TruncateFloat64ToInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_9345f(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32DivideWithOverflow_Lambda,
) -> *mut Int32DivideWithOverflow {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32DivideWithOverflow_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_b18ba(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_TaggedEqual_Lambda,
) -> *mut TaggedEqual {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_TaggedEqual_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_49dd4(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedFloat64ToSmiSizedInt32_Lambda,
) -> *mut CheckedFloat64ToSmiSizedInt32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedFloat64ToSmiSizedInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_0c35e(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_1832_Lambda,
) -> *mut CheckedNumberOrOddballToUint8Clamped {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_1832_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_c086e(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckNotHole_Lambda,
) -> *mut CheckNotHole {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckNotHole_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_47be9(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Sqrt_Lambda,
) -> *mut Float64Sqrt {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Sqrt_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_eeba7(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64CountLeadingZeros_Lambda,
) -> *mut Float64CountLeadingZeros {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64CountLeadingZeros_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_e296c(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckSmi_Lambda,
) -> *mut CheckSmi {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckSmi_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_7da63(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32CountLeadingZeros_Lambda,
) -> *mut Int32CountLeadingZeros {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32CountLeadingZeros_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_4c91a(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Max_Lambda,
) -> *mut Float64Max {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Max_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_adf4d(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedInt32ToUint32_Lambda,
) -> *mut CheckedInt32ToUint32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedInt32ToUint32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_7e0b3(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Abs_Lambda,
) -> *mut Float64Abs {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Abs_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_7f8a9(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32MultiplyOverflownBits_Lambda,
) -> *mut Int32MultiplyOverflownBits {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32MultiplyOverflownBits_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_2cf08(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeSmiTagFloat64_Lambda,
) -> *mut UnsafeSmiTagFloat64 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeSmiTagFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_63399(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_ConsStringMap_Lambda,
) -> *mut ConsStringMap {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ConsStringMap_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_7d58d(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Multiply_Lambda,
) -> *mut Int32Multiply {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Multiply_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_6ec26(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeSmiUntag_Lambda,
) -> *mut UnsafeSmiUntag {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeSmiUntag_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_1abf7(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiTagFloat64_Lambda,
) -> *mut CheckedSmiTagFloat64 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiTagFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_abf23(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_ConstantGapMove_Lambda,
) -> *mut ConstantGapMove {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ConstantGapMove_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_7701d(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_ChangeIntPtrToFloat64_Lambda,
) -> *mut ChangeIntPtrToFloat64 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ChangeIntPtrToFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_eb8f7(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ShiftLeft_Lambda,
) -> *mut Int32ShiftLeft {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ShiftLeft_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_019dc(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckTypedArrayBounds_Lambda,
) -> *mut CheckTypedArrayBounds {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckTypedArrayBounds_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_2d2cc(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedHoleyFloat64ToUint32_Lambda,
) -> *mut CheckedHoleyFloat64ToUint32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedHoleyFloat64ToUint32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_9b8bf(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiIncrement_Lambda,
) -> *mut CheckedSmiIncrement {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiIncrement_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_3a0ad(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ToString_Lambda,
) -> *mut Int32ToString {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ToString_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_106f6(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Negate_Lambda,
) -> *mut Float64Negate {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Negate_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_01646(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_GapMove_Lambda,
) -> *mut GapMove {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_GapMove_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_7f19f(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_ThrowIfNotSuperConstructor_Lambda,
) -> *mut ThrowIfNotSuperConstructor {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ThrowIfNotSuperConstructor_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_271b8(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_ChangeFloat64ToHoleyFloat64_Lambda,
) -> *mut ChangeFloat64ToHoleyFloat64 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ChangeFloat64ToHoleyFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_e0f5b(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_NumberToString_Lambda,
) -> *mut NumberToString {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_NumberToString_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_eb919(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ShiftRightLogical_Lambda,
) -> *mut Int32ShiftRightLogical {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ShiftRightLogical_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_260fe(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_BuiltinStringFromCharCode_Lambda,
) -> *mut BuiltinStringFromCharCode {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_BuiltinStringFromCharCode_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_938e7(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeSmiTagHoleyFloat64_Lambda,
) -> *mut UnsafeSmiTagHoleyFloat64 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeSmiTagHoleyFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_2b7d2(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32AddWithOverflow_Lambda,
) -> *mut Int32AddWithOverflow {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32AddWithOverflow_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_4fc1a(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeNumberToFloat64_Lambda,
) -> *mut UnsafeNumberToFloat64 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeNumberToFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_9710f(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_ChangeUint32ToHoleyFloat64_Lambda,
) -> *mut ChangeUint32ToHoleyFloat64 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ChangeUint32ToHoleyFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_0b00d(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_ThrowIfNotCallable_Lambda,
) -> *mut ThrowIfNotCallable {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ThrowIfNotCallable_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_7d38d(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeSmiTagIntPtr_Lambda,
) -> *mut UnsafeSmiTagIntPtr {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeSmiTagIntPtr_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_55859(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_TaggedCountLeadingZeros_Lambda,
) -> *mut TaggedCountLeadingZeros {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_TaggedCountLeadingZeros_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_b9cf9(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_TruncateHoleyFloat64ToInt32_Lambda,
) -> *mut TruncateHoleyFloat64ToInt32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_TruncateHoleyFloat64ToInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_8aa3b(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ShiftRight_Lambda,
) -> *mut Int32ShiftRight {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ShiftRight_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_1c039(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32NegateWithOverflow_Lambda,
) -> *mut Int32NegateWithOverflow {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32NegateWithOverflow_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_87ba2(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64RoundToFloat32_Lambda,
) -> *mut Float64RoundToFloat32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64RoundToFloat32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_607b1(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedUint32ToInt32_Lambda,
) -> *mut CheckedUint32ToInt32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedUint32ToInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_ee277(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_7d07_Lambda,
) -> *mut TruncateHoleyFloat64AsSafeIntToInt32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_7d07_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_70256(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_BigIntNegate_Lambda,
) -> *mut BigIntNegate {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_BigIntNegate_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_f55ec(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32DecrementWithOverflow_Lambda,
) -> *mut Int32DecrementWithOverflow {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32DecrementWithOverflow_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_2e617(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_AssertRangeInt32_Lambda,
) -> *mut AssertRangeInt32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_AssertRangeInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_8ccda(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckHeapObject_Lambda,
) -> *mut CheckHeapObject {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckHeapObject_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_8628d(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_de97_Lambda,
) -> *mut CheckHoleyFloat64NotHoleOrUndefined {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_de97_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_a22fe(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedIntPtrToUint32_Lambda,
) -> *mut CheckedIntPtrToUint32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedIntPtrToUint32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_41349(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToSilencedFloat64_Lambda,
) -> *mut Float64ToSilencedFloat64 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64ToSilencedFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_2d77c(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_IntPtrToNumber_Lambda,
) -> *mut IntPtrToNumber {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_IntPtrToNumber_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_2195e(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedIntPtrToInt32_Lambda,
) -> *mut CheckedIntPtrToInt32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedIntPtrToInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_20df6(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedFloat64ToInt32_Lambda,
) -> *mut CheckedFloat64ToInt32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedFloat64ToInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_e7268(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Min_Lambda,
) -> *mut Float64Min {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Min_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_1359f(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32AbsWithOverflow_Lambda,
) -> *mut Int32AbsWithOverflow {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32AbsWithOverflow_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_4e01e(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_a320_Lambda,
) -> *mut CheckedHoleyFloat64ToSmiSizedInt32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_a320_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_d385f(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckFloat64IsSmi_Lambda,
) -> *mut CheckFloat64IsSmi {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckFloat64IsSmi_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_3240f(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiTagHoleyFloat64_Lambda,
) -> *mut CheckedSmiTagHoleyFloat64 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiTagHoleyFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_ee9e5(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckHoleyFloat64IsSmi_Lambda,
) -> *mut CheckHoleyFloat64IsSmi {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckHoleyFloat64IsSmi_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_bf7d7(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_StringConcat_Lambda,
) -> *mut StringConcat {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_StringConcat_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_c5dd0(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_ConvertHoleToUndefined_Lambda,
) -> *mut ConvertHoleToUndefined {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ConvertHoleToUndefined_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_510e4(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedHoleyFloat64ToInt32_Lambda,
) -> *mut CheckedHoleyFloat64ToInt32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedHoleyFloat64ToInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_1ef5a(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32BitwiseXor_Lambda,
) -> *mut Int32BitwiseXor {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32BitwiseXor_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_ab2b5(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32BitwiseOr_Lambda,
) -> *mut Int32BitwiseOr {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32BitwiseOr_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_c3cfd(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Multiply_Lambda,
) -> *mut Float64Multiply {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Multiply_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_0b85e(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiTagIntPtr_Lambda,
) -> *mut CheckedSmiTagIntPtr {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedSmiTagIntPtr_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_6b6e8(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckNotUndefined_Lambda,
) -> *mut CheckNotUndefined {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckNotUndefined_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_c50e2(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Subtract_Lambda,
) -> *mut Float64Subtract {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Subtract_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_d3340(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_AssertEscapeAnalysisElided_Lambda,
) -> *mut AssertEscapeAnalysisElided {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_AssertEscapeAnalysisElided_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_d8963(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_HoleyFloat64IsUndefinedOrHole_Lambda,
) -> *mut HoleyFloat64IsUndefinedOrHole {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_HoleyFloat64IsUndefinedOrHole_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_97d07(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Trap_Lambda,
) -> *mut Trap {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Trap_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_a22bb(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64SpeculateSafeAdd_Lambda,
) -> *mut Float64SpeculateSafeAdd {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64SpeculateSafeAdd_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_39596(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32MultiplyWithOverflow_Lambda,
) -> *mut Int32MultiplyWithOverflow {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32MultiplyWithOverflow_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_ef6e3(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64SameValue_Lambda,
) -> *mut Float64SameValue {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64SameValue_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_5b437(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ModulusWithOverflow_Lambda,
) -> *mut Int32ModulusWithOverflow {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32ModulusWithOverflow_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_cd829(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedNumberToInt32_Lambda,
) -> *mut CheckedNumberToInt32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckedNumberToInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_d54e4(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckConstructResult_Lambda,
) -> *mut CheckConstructResult {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_CheckConstructResult_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_64a64(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Decrement_Lambda,
) -> *mut Int32Decrement {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Decrement_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_583e0(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Uint32ToNumber_Lambda,
) -> *mut Uint32ToNumber {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Uint32ToNumber_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_dfb12(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeHoleyFloat64ToInt32_Lambda,
) -> *mut UnsafeHoleyFloat64ToInt32 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_UnsafeHoleyFloat64ToInt32_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_098bd(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Add_Lambda,
) -> *mut Int32Add {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Int32Add_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_f4536(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_ThrowSuperNotCalledIfTdzHole_Lambda,
) -> *mut ThrowSuperNotCalledIfTdzHole {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_ThrowSuperNotCalledIfTdzHole_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_209b3(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Add_Lambda,
) -> *mut Float64Add {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Add_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_523bf(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_c590_Lambda,
) -> *mut ThrowSuperAlreadyCalledIfNotTdzHole {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_c590_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_8994a(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Modulus_Lambda,
) -> *mut Float64Modulus {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Float64Modulus_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_4ac04(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_LogicalNot_Lambda,
) -> *mut LogicalNot {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_LogicalNot_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_69e56(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_AssertRangeFloat64_Lambda,
) -> *mut AssertRangeFloat64 {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_AssertRangeFloat64_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_Lambda_ref_88_b4fb0(
    __args: *mut CommonSubexpressionEliminationProcessor_f600_TryCSE_Uint32ToUint8Clamped_Lambda,
) -> *mut Uint32ToUint8Clamped {
    CommonSubexpressionEliminationProcessor_f600_TryCSE_Uint32ToUint8Clamped_Lambda::call(__args)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_4aa3(
    __args: *mut MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda,
    __args_2: pair_i32_Node_ptr,
    __args_3: pair_i32_Node_ptr,
) -> bool {
    MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda::call_d5af(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_0873(
    __args: *mut MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda,
    __args_2: pair_i32_Node_ptr,
    __args_3: pair_i32_Node_ptr,
) -> bool {
    MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda::call_95a2(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_f1d8(
    __args: *mut MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda,
    __args_2: pair_i32_Node_ptr,
    __args_3: pair_i32_Node_ptr,
) -> bool {
    MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda::call_1723(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_55b1(
    __args: *mut MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda,
    __args_2: pair_i32_Node_ptr,
    __args_3: pair_i32_Node_ptr,
) -> bool {
    MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda::call_93e4(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_52e9(
    __args: *mut MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda,
    __args_2: pair_i32_Node_ptr,
    __args_3: pair_i32_Node_ptr,
) -> bool {
    MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda::call_035b(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_c646(
    __args: *mut MaglevReducer_a3e4_FlushNodesToBlock_Lambda,
    __args_2: pair_i32_Node_ptr,
    __args_3: pair_i32_Node_ptr,
) -> bool {
    MaglevReducer_a3e4_FlushNodesToBlock_Lambda::call_1218(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_f68d(
    __args: *mut MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda,
    __args_2: pair_i32_Node_ptr,
    __args_3: pair_i32_Node_ptr,
) -> bool {
    MaglevReducer_TruncationProcessor_FlushNodesToBlock_Lambda::call_d5af(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_9cc5(
    __args: *mut MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda,
    __args_2: pair_i32_Node_ptr,
    __args_3: pair_i32_Node_ptr,
) -> bool {
    MaglevReducer_MaglevPhiRepresentationSelector_FlushNodesToBlock_Lambda::call_95a2(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_3295(
    __args: *mut MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda,
    __args_2: pair_i32_Node_ptr,
    __args_3: pair_i32_Node_ptr,
) -> bool {
    MaglevReducer_MaglevGraphOptimizer_FlushNodesToBlock_Lambda::call_1723(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_fa75(
    __args: *mut MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda,
    __args_2: pair_i32_Node_ptr,
    __args_3: pair_i32_Node_ptr,
) -> bool {
    MaglevReducer_MaglevRangeVerificationProcessor_FlushNodesToBlock_Lambda::call_93e4(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_079a(
    __args: *mut MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda,
    __args_2: pair_i32_Node_ptr,
    __args_3: pair_i32_Node_ptr,
) -> bool {
    MaglevReducer_MaglevGraphBuilder_FlushNodesToBlock_Lambda::call_035b(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_f388(
    __args: *mut MaglevReducer_a3e4_FlushNodesToBlock_Lambda,
    __args_2: pair_i32_Node_ptr,
    __args_3: pair_i32_Node_ptr,
) -> bool {
    MaglevReducer_a3e4_FlushNodesToBlock_Lambda::call_1218(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_0b0d1(
    __args: *mut MaglevReducer_MaglevGraphBuilder_TryFoldTestUndetectable_Lambda,
    __args_2: MapRef,
) -> bool {
    MaglevReducer_MaglevGraphBuilder_TryFoldTestUndetectable_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_4766a(
    __args: *mut MaglevReducer_MaglevGraphOptimizer_TryFoldTestUndetectable_Lambda,
    __args_2: MapRef,
) -> bool {
    MaglevReducer_MaglevGraphOptimizer_TryFoldTestUndetectable_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_bd752(
    __args: *mut MaglevReducer_MaglevGraphBuilder_TryReduceMapIteratorCreation_Lambda,
    __args_2: MapRef,
) -> bool {
    MaglevReducer_MaglevGraphBuilder_TryReduceMapIteratorCreation_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_6dec7(
    __args: *mut MaglevReducer_MaglevGraphOptimizer_TryReduceMapIteratorCreation_Lambda,
    __args_2: MapRef,
) -> bool {
    MaglevReducer_MaglevGraphOptimizer_TryReduceMapIteratorCreation_Lambda::call(__args, __args_2)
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
pub unsafe fn __Cr___invoke_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_88_8ed3b(
    ret: *mut string,
    __args: *mut GetKeywordValuesFromLocale_Collator_Lambda,
    __args_2: *const i8,
) {
    GetKeywordValuesFromLocale_Collator_Lambda::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_88_31af7(
    ret: *mut string,
    __args: *mut GetKeywordValuesFromLocale_Calendar_Lambda,
    __args_2: *const i8,
) {
    GetKeywordValuesFromLocale_Calendar_Lambda::call(ret, __args, __args_2);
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
    __args_2: string_view,
) {
    ToTemporalDurationRust_Lambda_2305::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_1cb50(
    ret: *mut result_c981,
    __args: *mut ToTemporalDurationRust_Lambda_2309,
    __args_2: u16string_view,
) {
    ToTemporalDurationRust_Lambda_2309::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_a8293(
    ret: *mut result_unique_ptr_Instant_TemporalError,
    __args: *mut ToTemporalInstant_Lambda_2402,
    __args_2: string_view,
) {
    ToTemporalInstant_Lambda_2402::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_644c9(
    ret: *mut result_unique_ptr_Instant_TemporalError,
    __args: *mut ToTemporalInstant_Lambda_2406,
    __args_2: u16string_view,
) {
    ToTemporalInstant_Lambda_2406::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_a5803(
    ret: *mut result_a136,
    __args: *mut ToTemporalTime_Lambda_2508,
    __args_2: string_view,
) {
    ToTemporalTime_Lambda_2508::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_7f9f5(
    ret: *mut result_a136,
    __args: *mut ToTemporalTime_Lambda_2512,
    __args_2: u16string_view,
) {
    ToTemporalTime_Lambda_2512::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_fca50(
    ret: *mut result_d01c,
    __args: *mut ToTemporalDate_Lambda_2640,
    __args_2: string_view,
) {
    ToTemporalDate_Lambda_2640::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_d934c(
    ret: *mut result_d01c,
    __args: *mut ToTemporalDate_Lambda_2644,
    __args_2: u16string_view,
) {
    ToTemporalDate_Lambda_2644::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_2064f(
    ret: *mut result_a482,
    __args: *mut ToTemporalDateTime_Lambda_2760,
    __args_2: string_view,
) {
    ToTemporalDateTime_Lambda_2760::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_e3f23(
    ret: *mut result_a482,
    __args: *mut ToTemporalDateTime_Lambda_2764,
    __args_2: u16string_view,
) {
    ToTemporalDateTime_Lambda_2764::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_5a984(
    ret: *mut result_d01c,
    __args: *mut ToTemporalYearMonth_Lambda_2861,
    __args_2: string_view,
) {
    ToTemporalYearMonth_Lambda_2861::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_e9c58(
    ret: *mut result_d01c,
    __args: *mut ToTemporalYearMonth_Lambda_2865,
    __args_2: u16string_view,
) {
    ToTemporalYearMonth_Lambda_2865::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_47e64(
    ret: *mut result_03af,
    __args: *mut ToTemporalZonedDateTime_Lambda_3024,
    __args_2: string_view,
) {
    ToTemporalZonedDateTime_Lambda_3024::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_bac2b(
    ret: *mut result_03af,
    __args: *mut ToTemporalZonedDateTime_Lambda_3029,
    __args_2: u16string_view,
) {
    ToTemporalZonedDateTime_Lambda_3029::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_78f1f(
    ret: *mut result_d01c,
    __args: *mut ToTemporalMonthDay_Lambda_3138,
    __args_2: string_view,
) {
    ToTemporalMonthDay_Lambda_3138::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_d6e45(
    ret: *mut result_d01c,
    __args: *mut ToTemporalMonthDay_Lambda_3142,
    __args_2: u16string_view,
) {
    ToTemporalMonthDay_Lambda_3142::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_c0154(
    ret: *mut result_OwnedRelativeTo_TemporalError,
    __args: *mut GetTemporalRelativeToOptionHandleUndefined_Lambda_3399,
    __args_2: string_view,
) {
    GetTemporalRelativeToOptionHandleUndefined_Lambda_3399::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_a85fc(
    ret: *mut result_OwnedRelativeTo_TemporalError,
    __args: *mut GetTemporalRelativeToOptionHandleUndefined_Lambda_3404,
    __args_2: u16string_view,
) {
    GetTemporalRelativeToOptionHandleUndefined_Lambda_3404::call(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_88_0ce69(
    __args: *mut MapUpdater_CompleteInobjectSlackTracking_Lambda_475,
    __args_2: Tagged_Map,
) {
    MapUpdater_CompleteInobjectSlackTracking_Lambda_475::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_88_6f78a(
    __args: *mut MapUpdater_CompleteInobjectSlackTracking_Lambda_493,
    __args_2: Tagged_Map,
) {
    MapUpdater_CompleteInobjectSlackTracking_Lambda_493::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_88_8bfee(
    __args: *mut Map_ComputeMinObjectSlack_Lambda,
    __args_2: Tagged_Map,
) {
    Map_ComputeMinObjectSlack_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_MaybeLocal_Value_ref(
    __args: *mut DictionaryTemplateInfo_NewInstance_Lambda,
    __args_2: MaybeLocal_Value,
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
    __args: *mut internal_Utf16CharacterStream_AdvanceUntilRange_Lambda_Lambda_Lambda_110_c399d,
    __args_2: u16,
) -> bool {
    internal_Utf16CharacterStream_AdvanceUntilRange_Lambda_Lambda_Lambda_110_c399d::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_a71a7(
    __args: *mut internal_Utf16CharacterStream_AdvanceUntilRange_Lambda_Lambda_Lambda_110_430e9,
    __args_2: u16,
) -> bool {
    internal_Utf16CharacterStream_AdvanceUntilRange_Lambda_Lambda_Lambda_110_430e9::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_6ca0d(
    __args: *mut internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_5134a,
    __args_2: u16,
) -> bool {
    internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_5134a::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_ab839(
    __args: *mut internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_ac2ff,
    __args_2: u16,
) -> bool {
    internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_ac2ff::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_34aea(
    __args: *mut internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_51155,
    __args_2: u16,
) -> bool {
    internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_51155::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_66d04(
    __args: *mut internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_24c39,
    __args_2: u16,
) -> bool {
    internal_Utf16CharacterStream_AdvanceUntil_Lambda_Lambda_80_24c39::call(__args, __args_2)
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
    __args_2: Handle_NativeContext,
) {
    V8HeapExplorer_CollectTemporaryNativeContextTags_Lambda::call(
        __args,
        DirectHandle_NativeContext::new_NativeContext(__args_2),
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
pub unsafe fn __invoke_Lambda_fa0f(
    __args: *mut detail_BytecodeOperandsBase_47_5_4_ForEachOperand_Lambda_Lambda_216_1c73a,
    __args_2: __Cr_integral_constant_Operand_0_3e3bb,
    __args_3: __Cr_integral_constant_Operand_1_67e68,
) {
    detail_BytecodeOperandsBase_47_5_4_ForEachOperand_Lambda_Lambda_216_1c73a::call_83ac(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_8513(
    __args: *mut detail_BytecodeOperandsBase_47_5_4_ForEachOperand_Lambda_Lambda_216_a0529,
    __args_2: __Cr_integral_constant_Operand_0_3e3bb,
    __args_3: __Cr_integral_constant_Operand_1_67e68,
) {
    detail_BytecodeOperandsBase_47_5_4_ForEachOperand_Lambda_Lambda_216_a0529::call_5684(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_be9e(
    __args: *mut BytecodeOperandsBase_15_5_ForEachOperand_Lambda_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_23b62,
) {
    BytecodeOperandsBase_15_5_ForEachOperand_Lambda_Lambda::call_integral_constant_Operand_0(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_0f7b(
    __args: *mut BytecodeOperandsBase_9_7_5_ForEachOperand_Lambda_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_a71af,
    __args_3: __Cr_integral_constant_Operand_1_5ee1c,
) {
    BytecodeOperandsBase_9_7_5_ForEachOperand_Lambda_Lambda::call_e7d1(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_a6ac(
    __args: *mut detail_BytecodeOperandsBase_45_2_2_4_ForEachOperand_Lambda_Lambda_216_8b7bc,
    __args_2: __Cr_integral_constant_Operand_0_e618b,
    __args_3: __Cr_integral_constant_Operand_1_f44d1,
    __args_4: __Cr_integral_constant_Operand_2_3c1fb,
) {
    detail_BytecodeOperandsBase_45_2_2_4_ForEachOperand_Lambda_Lambda_216_8b7bc::call_abbf(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_cf40(
    __args: *mut detail_BytecodeOperandsBase_45_2_2_4_ForEachOperand_Lambda_Lambda_216_7935a,
    __args_2: __Cr_integral_constant_Operand_0_e618b,
    __args_3: __Cr_integral_constant_Operand_1_f44d1,
    __args_4: __Cr_integral_constant_Operand_2_3c1fb,
) {
    detail_BytecodeOperandsBase_45_2_2_4_ForEachOperand_Lambda_Lambda_216_7935a::call_47d4(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_27e6(
    __args: *mut detail_BytecodeOperandsBase_46_2_2_4_ForEachOperand_Lambda_Lambda_216_49620,
    __args_2: __Cr_integral_constant_Operand_0_e142f,
    __args_3: __Cr_integral_constant_Operand_1_6c66f,
    __args_4: __Cr_integral_constant_Operand_2_a857b,
) {
    detail_BytecodeOperandsBase_46_2_2_4_ForEachOperand_Lambda_Lambda_216_49620::call_5e51(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_7c17(
    __args: *mut detail_BytecodeOperandsBase_46_2_2_4_ForEachOperand_Lambda_Lambda_216_04163,
    __args_2: __Cr_integral_constant_Operand_0_e142f,
    __args_3: __Cr_integral_constant_Operand_1_6c66f,
    __args_4: __Cr_integral_constant_Operand_2_a857b,
) {
    detail_BytecodeOperandsBase_46_2_2_4_ForEachOperand_Lambda_Lambda_216_04163::call_ca57(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_e01e(
    __args: *mut BytecodeOperandsBase_36_0_ForEachOperand_Lambda_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_4b42c,
) {
    BytecodeOperandsBase_36_0_ForEachOperand_Lambda_Lambda::call_integral_constant_Operand_0(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_7821(
    __args: *mut detail_BytecodeOperandsBase_43_2_4_ForEachOperand_Lambda_Lambda_216_61e28,
    __args_2: __Cr_integral_constant_Operand_0_87995,
    __args_3: __Cr_integral_constant_Operand_1_3d933,
) {
    detail_BytecodeOperandsBase_43_2_4_ForEachOperand_Lambda_Lambda_216_61e28::call_500f(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_0540(
    __args: *mut detail_BytecodeOperandsBase_43_2_4_ForEachOperand_Lambda_Lambda_216_610a0,
    __args_2: __Cr_integral_constant_Operand_0_87995,
    __args_3: __Cr_integral_constant_Operand_1_3d933,
) {
    detail_BytecodeOperandsBase_43_2_4_ForEachOperand_Lambda_Lambda_216_610a0::call_aa7b(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_70df(
    __args: *mut detail_BytecodeOperandsBase_32_5_4_ForEachOperand_Lambda_Lambda_216_06d27,
    __args_2: __Cr_integral_constant_Operand_0_56ad1,
    __args_3: __Cr_integral_constant_Operand_1_77354,
) {
    detail_BytecodeOperandsBase_32_5_4_ForEachOperand_Lambda_Lambda_216_06d27::call_887d(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_32c1(
    __args: *mut detail_BytecodeOperandsBase_32_5_4_ForEachOperand_Lambda_Lambda_216_c09bc,
    __args_2: __Cr_integral_constant_Operand_0_56ad1,
    __args_3: __Cr_integral_constant_Operand_1_77354,
) {
    detail_BytecodeOperandsBase_32_5_4_ForEachOperand_Lambda_Lambda_216_c09bc::call_113e(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_4aee(
    __args: *mut detail_BytecodeOperandsBase_38_4_10_ForEachOperand_Lambda_Lambda_216_45295,
    __args_2: __Cr_integral_constant_Operand_0_6adcc,
    __args_3: __Cr_integral_constant_Operand_1_f4ee0,
) {
    detail_BytecodeOperandsBase_38_4_10_ForEachOperand_Lambda_Lambda_216_45295::call_9f1b(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_9a90(
    __args: *mut detail_BytecodeOperandsBase_38_4_10_ForEachOperand_Lambda_Lambda_216_a204d,
    __args_2: __Cr_integral_constant_Operand_0_6adcc,
    __args_3: __Cr_integral_constant_Operand_1_f4ee0,
) {
    detail_BytecodeOperandsBase_38_4_10_ForEachOperand_Lambda_Lambda_216_a204d::call_005f(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_1a50(
    __args: *mut detail_BytecodeOperandsBase_20_3_4_ForEachOperand_Lambda_Lambda_216_cf77f,
    __args_2: __Cr_integral_constant_Operand_0_25fe5,
    __args_3: __Cr_integral_constant_Operand_1_2cf43,
) {
    detail_BytecodeOperandsBase_20_3_4_ForEachOperand_Lambda_Lambda_216_cf77f::call_df66(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_62f5(
    __args: *mut detail_BytecodeOperandsBase_20_3_4_ForEachOperand_Lambda_Lambda_216_08fe5,
    __args_2: __Cr_integral_constant_Operand_0_25fe5,
    __args_3: __Cr_integral_constant_Operand_1_2cf43,
) {
    detail_BytecodeOperandsBase_20_3_4_ForEachOperand_Lambda_Lambda_216_08fe5::call_b357(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_5f38(
    __args: *mut detail_BytecodeOperandsBase_22_3_2_4_ForEachOperand_Lambda_Lambda_216_fd134,
    __args_2: __Cr_integral_constant_Operand_0_62aba,
    __args_3: __Cr_integral_constant_Operand_1_75611,
    __args_4: __Cr_integral_constant_Operand_2_0dd4e,
) {
    detail_BytecodeOperandsBase_22_3_2_4_ForEachOperand_Lambda_Lambda_216_fd134::call_49f9(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_42b4(
    __args: *mut detail_BytecodeOperandsBase_22_3_2_4_ForEachOperand_Lambda_Lambda_216_20992,
    __args_2: __Cr_integral_constant_Operand_0_62aba,
    __args_3: __Cr_integral_constant_Operand_1_75611,
    __args_4: __Cr_integral_constant_Operand_2_0dd4e,
) {
    detail_BytecodeOperandsBase_22_3_2_4_ForEachOperand_Lambda_Lambda_216_20992::call_0d72(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_614b(
    __args: *mut detail_BytecodeOperandsBase_28_3_4_ForEachOperand_Lambda_Lambda_216_2b98f,
    __args_2: __Cr_integral_constant_Operand_0_93b07,
    __args_3: __Cr_integral_constant_Operand_1_84dd7,
) {
    detail_BytecodeOperandsBase_28_3_4_ForEachOperand_Lambda_Lambda_216_2b98f::call_eef6(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_2d24(
    __args: *mut detail_BytecodeOperandsBase_28_3_4_ForEachOperand_Lambda_Lambda_216_e4d96,
    __args_2: __Cr_integral_constant_Operand_0_93b07,
    __args_3: __Cr_integral_constant_Operand_1_84dd7,
) {
    detail_BytecodeOperandsBase_28_3_4_ForEachOperand_Lambda_Lambda_216_e4d96::call_079c(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_54b0(
    __args: *mut detail_BytecodeOperandsBase_25_3_3_4_ForEachOperand_Lambda_Lambda_216_c39d2,
    __args_2: __Cr_integral_constant_Operand_0_073ae,
    __args_3: __Cr_integral_constant_Operand_1_1d35c,
    __args_4: __Cr_integral_constant_Operand_2_ba331,
) {
    detail_BytecodeOperandsBase_25_3_3_4_ForEachOperand_Lambda_Lambda_216_c39d2::call_2b47(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_1d06(
    __args: *mut detail_BytecodeOperandsBase_25_3_3_4_ForEachOperand_Lambda_Lambda_216_56914,
    __args_2: __Cr_integral_constant_Operand_0_073ae,
    __args_3: __Cr_integral_constant_Operand_1_1d35c,
    __args_4: __Cr_integral_constant_Operand_2_ba331,
) {
    detail_BytecodeOperandsBase_25_3_3_4_ForEachOperand_Lambda_Lambda_216_56914::call_5492(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_f9dd(
    __args: *mut detail_BytecodeOperandsBase_27_3_4_ForEachOperand_Lambda_Lambda_216_afe65,
    __args_2: __Cr_integral_constant_Operand_0_48856,
    __args_3: __Cr_integral_constant_Operand_1_479cc,
) {
    detail_BytecodeOperandsBase_27_3_4_ForEachOperand_Lambda_Lambda_216_afe65::call_9cfd(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_19a1(
    __args: *mut detail_BytecodeOperandsBase_27_3_4_ForEachOperand_Lambda_Lambda_216_386c1,
    __args_2: __Cr_integral_constant_Operand_0_48856,
    __args_3: __Cr_integral_constant_Operand_1_479cc,
) {
    detail_BytecodeOperandsBase_27_3_4_ForEachOperand_Lambda_Lambda_216_386c1::call_5da6(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_7e3c(
    __args: *mut detail_BytecodeOperandsBase_26_3_3_4_ForEachOperand_Lambda_Lambda_216_f809c,
    __args_2: __Cr_integral_constant_Operand_0_3f4e1,
    __args_3: __Cr_integral_constant_Operand_1_96421,
    __args_4: __Cr_integral_constant_Operand_2_4daa1,
) {
    detail_BytecodeOperandsBase_26_3_3_4_ForEachOperand_Lambda_Lambda_216_f809c::call_6f40(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_c0fd(
    __args: *mut detail_BytecodeOperandsBase_26_3_3_4_ForEachOperand_Lambda_Lambda_216_6b009,
    __args_2: __Cr_integral_constant_Operand_0_3f4e1,
    __args_3: __Cr_integral_constant_Operand_1_96421,
    __args_4: __Cr_integral_constant_Operand_2_4daa1,
) {
    detail_BytecodeOperandsBase_26_3_3_4_ForEachOperand_Lambda_Lambda_216_6b009::call_887d(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_fb4a(
    __args: *mut detail_BytecodeOperandsBase_34_4_ForEachOperand_Lambda_Lambda_216_0196c,
    __args_2: __Cr_integral_constant_Operand_0_5fb1a,
) {
    detail_BytecodeOperandsBase_34_4_ForEachOperand_Lambda_Lambda_216_0196c::call_integral_constant_Operand_0(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_0fd7(
    __args: *mut detail_BytecodeOperandsBase_34_4_ForEachOperand_Lambda_Lambda_216_cf0cb,
    __args_2: __Cr_integral_constant_Operand_0_5fb1a,
) {
    detail_BytecodeOperandsBase_34_4_ForEachOperand_Lambda_Lambda_216_cf0cb::call_integral_constant_Operand_0(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_9591(
    __args: *mut detail_BytecodeOperandsBase_44_2_4_ForEachOperand_Lambda_Lambda_216_633a0,
    __args_2: __Cr_integral_constant_Operand_0_f111e,
    __args_3: __Cr_integral_constant_Operand_1_ec36b,
) {
    detail_BytecodeOperandsBase_44_2_4_ForEachOperand_Lambda_Lambda_216_633a0::call_b7d0(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_51ad(
    __args: *mut detail_BytecodeOperandsBase_44_2_4_ForEachOperand_Lambda_Lambda_216_ce3b0,
    __args_2: __Cr_integral_constant_Operand_0_f111e,
    __args_3: __Cr_integral_constant_Operand_1_ec36b,
) {
    detail_BytecodeOperandsBase_44_2_4_ForEachOperand_Lambda_Lambda_216_ce3b0::call_7325(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_c7ad(
    __args: *mut detail_BytecodeOperandsBase_33_5_4_ForEachOperand_Lambda_Lambda_216_b982a,
    __args_2: __Cr_integral_constant_Operand_0_3236e,
    __args_3: __Cr_integral_constant_Operand_1_034f9,
) {
    detail_BytecodeOperandsBase_33_5_4_ForEachOperand_Lambda_Lambda_216_b982a::call_88cb(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_3c90(
    __args: *mut detail_BytecodeOperandsBase_33_5_4_ForEachOperand_Lambda_Lambda_216_10b39,
    __args_2: __Cr_integral_constant_Operand_0_3236e,
    __args_3: __Cr_integral_constant_Operand_1_034f9,
) {
    detail_BytecodeOperandsBase_33_5_4_ForEachOperand_Lambda_Lambda_216_10b39::call_6adf(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_e637(
    __args: *mut detail_BytecodeOperandsBase_48_7_4_ForEachOperand_Lambda_Lambda_216_660d0,
    __args_2: __Cr_integral_constant_Operand_0_e8e77,
    __args_3: __Cr_integral_constant_Operand_1_a8ae3,
) {
    detail_BytecodeOperandsBase_48_7_4_ForEachOperand_Lambda_Lambda_216_660d0::call_6a1d(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_06f4(
    __args: *mut detail_BytecodeOperandsBase_48_7_4_ForEachOperand_Lambda_Lambda_216_6db11,
    __args_2: __Cr_integral_constant_Operand_0_e8e77,
    __args_3: __Cr_integral_constant_Operand_1_a8ae3,
) {
    detail_BytecodeOperandsBase_48_7_4_ForEachOperand_Lambda_Lambda_216_6db11::call_964c(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_f2b9(
    __args: *mut detail_BytecodeOperandsBase_51_7_4_ForEachOperand_Lambda_Lambda_216_77ccb,
    __args_2: __Cr_integral_constant_Operand_0_d4803,
    __args_3: __Cr_integral_constant_Operand_1_2595e,
) {
    detail_BytecodeOperandsBase_51_7_4_ForEachOperand_Lambda_Lambda_216_77ccb::call_bc4a(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_3103(
    __args: *mut detail_BytecodeOperandsBase_51_7_4_ForEachOperand_Lambda_Lambda_216_069bb,
    __args_2: __Cr_integral_constant_Operand_0_d4803,
    __args_3: __Cr_integral_constant_Operand_1_2595e,
) {
    detail_BytecodeOperandsBase_51_7_4_ForEachOperand_Lambda_Lambda_216_069bb::call_b151(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_0cb2(
    __args: *mut detail_BytecodeOperandsBase_49_7_4_ForEachOperand_Lambda_Lambda_216_d2c4c,
    __args_2: __Cr_integral_constant_Operand_0_4a1bf,
    __args_3: __Cr_integral_constant_Operand_1_2831b,
) {
    detail_BytecodeOperandsBase_49_7_4_ForEachOperand_Lambda_Lambda_216_d2c4c::call_2c80(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_97cd(
    __args: *mut detail_BytecodeOperandsBase_49_7_4_ForEachOperand_Lambda_Lambda_216_34419,
    __args_2: __Cr_integral_constant_Operand_0_4a1bf,
    __args_3: __Cr_integral_constant_Operand_1_2831b,
) {
    detail_BytecodeOperandsBase_49_7_4_ForEachOperand_Lambda_Lambda_216_34419::call_2b97(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_e385(
    __args: *mut detail_BytecodeOperandsBase_52_7_4_ForEachOperand_Lambda_Lambda_216_c2b5a,
    __args_2: __Cr_integral_constant_Operand_0_f49ce,
    __args_3: __Cr_integral_constant_Operand_1_418fa,
) {
    detail_BytecodeOperandsBase_52_7_4_ForEachOperand_Lambda_Lambda_216_c2b5a::call_3ff7(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_4e9f(
    __args: *mut detail_BytecodeOperandsBase_52_7_4_ForEachOperand_Lambda_Lambda_216_a7d04,
    __args_2: __Cr_integral_constant_Operand_0_f49ce,
    __args_3: __Cr_integral_constant_Operand_1_418fa,
) {
    detail_BytecodeOperandsBase_52_7_4_ForEachOperand_Lambda_Lambda_216_a7d04::call_f699(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_0a96(
    __args: *mut detail_BytecodeOperandsBase_50_7_4_ForEachOperand_Lambda_Lambda_216_6af83,
    __args_2: __Cr_integral_constant_Operand_0_8dd96,
    __args_3: __Cr_integral_constant_Operand_1_69609,
) {
    detail_BytecodeOperandsBase_50_7_4_ForEachOperand_Lambda_Lambda_216_6af83::call_46bc(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_877e(
    __args: *mut detail_BytecodeOperandsBase_50_7_4_ForEachOperand_Lambda_Lambda_216_e3eb6,
    __args_2: __Cr_integral_constant_Operand_0_8dd96,
    __args_3: __Cr_integral_constant_Operand_1_69609,
) {
    detail_BytecodeOperandsBase_50_7_4_ForEachOperand_Lambda_Lambda_216_e3eb6::call_8acb(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_5fb1(
    __args: *mut detail_BytecodeOperandsBase_53_7_4_ForEachOperand_Lambda_Lambda_216_40272,
    __args_2: __Cr_integral_constant_Operand_0_bfeeb,
    __args_3: __Cr_integral_constant_Operand_1_94f19,
) {
    detail_BytecodeOperandsBase_53_7_4_ForEachOperand_Lambda_Lambda_216_40272::call_e55a(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_027b(
    __args: *mut detail_BytecodeOperandsBase_53_7_4_ForEachOperand_Lambda_Lambda_216_053c2,
    __args_2: __Cr_integral_constant_Operand_0_bfeeb,
    __args_3: __Cr_integral_constant_Operand_1_94f19,
) {
    detail_BytecodeOperandsBase_53_7_4_ForEachOperand_Lambda_Lambda_216_053c2::call_5837(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_9cab(
    __args: *mut detail_BytecodeOperandsBase_21_3_4_ForEachOperand_Lambda_Lambda_216_bc159,
    __args_2: __Cr_integral_constant_Operand_0_419ab,
    __args_3: __Cr_integral_constant_Operand_1_4050f,
) {
    detail_BytecodeOperandsBase_21_3_4_ForEachOperand_Lambda_Lambda_216_bc159::call_d93c(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_9332(
    __args: *mut detail_BytecodeOperandsBase_21_3_4_ForEachOperand_Lambda_Lambda_216_858d2,
    __args_2: __Cr_integral_constant_Operand_0_419ab,
    __args_3: __Cr_integral_constant_Operand_1_4050f,
) {
    detail_BytecodeOperandsBase_21_3_4_ForEachOperand_Lambda_Lambda_216_858d2::call_1d77(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_3e78(
    __args: *mut detail_BytecodeOperandsBase_23_3_2_4_ForEachOperand_Lambda_Lambda_216_98058,
    __args_2: __Cr_integral_constant_Operand_0_e04f6,
    __args_3: __Cr_integral_constant_Operand_1_e2104,
    __args_4: __Cr_integral_constant_Operand_2_626f3,
) {
    detail_BytecodeOperandsBase_23_3_2_4_ForEachOperand_Lambda_Lambda_216_98058::call_50e3(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_7acb(
    __args: *mut detail_BytecodeOperandsBase_23_3_2_4_ForEachOperand_Lambda_Lambda_216_f7692,
    __args_2: __Cr_integral_constant_Operand_0_e04f6,
    __args_3: __Cr_integral_constant_Operand_1_e2104,
    __args_4: __Cr_integral_constant_Operand_2_626f3,
) {
    detail_BytecodeOperandsBase_23_3_2_4_ForEachOperand_Lambda_Lambda_216_f7692::call_275e(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_0389(
    __args: *mut detail_BytecodeOperandsBase_24_3_3_3_4_ForEachOperand_Lambda_Lambda_216_16c84,
    __args_2: __Cr_integral_constant_Operand_0_5054b,
    __args_3: __Cr_integral_constant_Operand_1_78841,
    __args_4: __Cr_integral_constant_Operand_2_003ec,
    __args_5: __Cr_integral_constant_Operand_3_1877b,
) {
    detail_BytecodeOperandsBase_24_3_3_3_4_ForEachOperand_Lambda_Lambda_216_16c84::call_7069(
        __args, __args_2, __args_3, __args_4, __args_5,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_50c9(
    __args: *mut detail_BytecodeOperandsBase_24_3_3_3_4_ForEachOperand_Lambda_Lambda_216_0ec18,
    __args_2: __Cr_integral_constant_Operand_0_5054b,
    __args_3: __Cr_integral_constant_Operand_1_78841,
    __args_4: __Cr_integral_constant_Operand_2_003ec,
    __args_5: __Cr_integral_constant_Operand_3_1877b,
) {
    detail_BytecodeOperandsBase_24_3_3_3_4_ForEachOperand_Lambda_Lambda_216_0ec18::call_9d81(
        __args, __args_2, __args_3, __args_4, __args_5,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_53f0(
    __args: *mut detail_BytecodeOperandsBase_18_5_4_ForEachOperand_Lambda_Lambda_216_bf769,
    __args_2: __Cr_integral_constant_Operand_0_7ad3d,
    __args_3: __Cr_integral_constant_Operand_1_d7452,
) {
    detail_BytecodeOperandsBase_18_5_4_ForEachOperand_Lambda_Lambda_216_bf769::call_ca46(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_7103(
    __args: *mut detail_BytecodeOperandsBase_18_5_4_ForEachOperand_Lambda_Lambda_216_27a16,
    __args_2: __Cr_integral_constant_Operand_0_7ad3d,
    __args_3: __Cr_integral_constant_Operand_1_d7452,
) {
    detail_BytecodeOperandsBase_18_5_4_ForEachOperand_Lambda_Lambda_216_27a16::call_8291(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_3852(
    __args: *mut detail_BytecodeOperandsBase_19_9_4_ForEachOperand_Lambda_Lambda_216_16cb4,
    __args_2: __Cr_integral_constant_Operand_0_7dfd6,
    __args_3: __Cr_integral_constant_Operand_1_48df3,
) {
    detail_BytecodeOperandsBase_19_9_4_ForEachOperand_Lambda_Lambda_216_16cb4::call_e0a6(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_bb0b(
    __args: *mut detail_BytecodeOperandsBase_19_9_4_ForEachOperand_Lambda_Lambda_216_5e21c,
    __args_2: __Cr_integral_constant_Operand_0_7dfd6,
    __args_3: __Cr_integral_constant_Operand_1_48df3,
) {
    detail_BytecodeOperandsBase_19_9_4_ForEachOperand_Lambda_Lambda_216_5e21c::call_c691(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_5648(
    __args: *mut BytecodeOperandsBase_8_7_7_ForEachOperand_Lambda_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_57e32,
    __args_3: __Cr_integral_constant_Operand_1_ed09c,
) {
    BytecodeOperandsBase_8_7_7_ForEachOperand_Lambda_Lambda::call_a265(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_d087(
    __args: *mut detail_BytecodeOperandsBase_16_4_ForEachOperand_Lambda_Lambda_216_a03fd,
    __args_2: __Cr_integral_constant_Operand_0_9ed80,
) {
    detail_BytecodeOperandsBase_16_4_ForEachOperand_Lambda_Lambda_216_a03fd::call_integral_constant_Operand_0(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_0aa5(
    __args: *mut detail_BytecodeOperandsBase_16_4_ForEachOperand_Lambda_Lambda_216_75eb1,
    __args_2: __Cr_integral_constant_Operand_0_9ed80,
) {
    detail_BytecodeOperandsBase_16_4_ForEachOperand_Lambda_Lambda_216_75eb1::call_integral_constant_Operand_0(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_4e73(
    __args: *mut detail_BytecodeOperandsBase_31_7_4_ForEachOperand_Lambda_Lambda_216_7ccca,
    __args_2: __Cr_integral_constant_Operand_0_6da46,
    __args_3: __Cr_integral_constant_Operand_1_cbb11,
) {
    detail_BytecodeOperandsBase_31_7_4_ForEachOperand_Lambda_Lambda_216_7ccca::call_3256(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_f5aa(
    __args: *mut detail_BytecodeOperandsBase_31_7_4_ForEachOperand_Lambda_Lambda_216_5035f,
    __args_2: __Cr_integral_constant_Operand_0_6da46,
    __args_3: __Cr_integral_constant_Operand_1_cbb11,
) {
    detail_BytecodeOperandsBase_31_7_4_ForEachOperand_Lambda_Lambda_216_5035f::call_670b(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_76ec(
    __args: *mut detail_BytecodeOperandsBase_30_7_1_4_ForEachOperand_Lambda_Lambda_216_12f2b,
    __args_2: __Cr_integral_constant_Operand_0_82928,
    __args_3: __Cr_integral_constant_Operand_1_c6201,
    __args_4: __Cr_integral_constant_Operand_2_3408f,
) {
    detail_BytecodeOperandsBase_30_7_1_4_ForEachOperand_Lambda_Lambda_216_12f2b::call_c22e(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_95cf(
    __args: *mut detail_BytecodeOperandsBase_30_7_1_4_ForEachOperand_Lambda_Lambda_216_c6a24,
    __args_2: __Cr_integral_constant_Operand_0_82928,
    __args_3: __Cr_integral_constant_Operand_1_c6201,
    __args_4: __Cr_integral_constant_Operand_2_3408f,
) {
    detail_BytecodeOperandsBase_30_7_1_4_ForEachOperand_Lambda_Lambda_216_c6a24::call_2dfc(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_f0b6(
    __args: *mut detail_BytecodeOperandsBase_29_7_1_4_ForEachOperand_Lambda_Lambda_216_ecb30,
    __args_2: __Cr_integral_constant_Operand_0_e2c40,
    __args_3: __Cr_integral_constant_Operand_1_9a2f8,
    __args_4: __Cr_integral_constant_Operand_2_b90f2,
) {
    detail_BytecodeOperandsBase_29_7_1_4_ForEachOperand_Lambda_Lambda_216_ecb30::call_2c7f(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_b14d(
    __args: *mut detail_BytecodeOperandsBase_29_7_1_4_ForEachOperand_Lambda_Lambda_216_8cb99,
    __args_2: __Cr_integral_constant_Operand_0_e2c40,
    __args_3: __Cr_integral_constant_Operand_1_9a2f8,
    __args_4: __Cr_integral_constant_Operand_2_b90f2,
) {
    detail_BytecodeOperandsBase_29_7_1_4_ForEachOperand_Lambda_Lambda_216_8cb99::call_cd7f(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_2e38(
    __args: *mut detail_BytecodeOperandsBase_39_5_6_4_ForEachOperand_Lambda_Lambda_216_fb118,
    __args_2: __Cr_integral_constant_Operand_0_4c48d,
    __args_3: __Cr_integral_constant_Operand_1_758e2,
    __args_4: __Cr_integral_constant_Operand_2_7f1db,
) {
    detail_BytecodeOperandsBase_39_5_6_4_ForEachOperand_Lambda_Lambda_216_fb118::call_1dff(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_ce6b(
    __args: *mut detail_BytecodeOperandsBase_39_5_6_4_ForEachOperand_Lambda_Lambda_216_a37dc,
    __args_2: __Cr_integral_constant_Operand_0_4c48d,
    __args_3: __Cr_integral_constant_Operand_1_758e2,
    __args_4: __Cr_integral_constant_Operand_2_7f1db,
) {
    detail_BytecodeOperandsBase_39_5_6_4_ForEachOperand_Lambda_Lambda_216_a37dc::call_a64c(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_9d7b(
    __args: *mut BytecodeOperandsBase_40_5_ForEachOperand_Lambda_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_1a8fb,
) {
    BytecodeOperandsBase_40_5_ForEachOperand_Lambda_Lambda::call_integral_constant_Operand_0(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_bc95(
    __args: *mut detail_BytecodeOperandsBase_41_5_6_4_ForEachOperand_Lambda_Lambda_216_6fcdf,
    __args_2: __Cr_integral_constant_Operand_0_fa2a4,
    __args_3: __Cr_integral_constant_Operand_1_ad654,
    __args_4: __Cr_integral_constant_Operand_2_84f80,
) {
    detail_BytecodeOperandsBase_41_5_6_4_ForEachOperand_Lambda_Lambda_216_6fcdf::call_a738(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_8d71(
    __args: *mut detail_BytecodeOperandsBase_41_5_6_4_ForEachOperand_Lambda_Lambda_216_3fdd6,
    __args_2: __Cr_integral_constant_Operand_0_fa2a4,
    __args_3: __Cr_integral_constant_Operand_1_ad654,
    __args_4: __Cr_integral_constant_Operand_2_84f80,
) {
    detail_BytecodeOperandsBase_41_5_6_4_ForEachOperand_Lambda_Lambda_216_3fdd6::call_320a(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_1ccb(
    __args: *mut BytecodeOperandsBase_42_5_ForEachOperand_Lambda_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_3fc58,
) {
    BytecodeOperandsBase_42_5_ForEachOperand_Lambda_Lambda::call_integral_constant_Operand_0(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_98df(
    __args: *mut detail_BytecodeOperandsBase_17_5_6_4_ForEachOperand_Lambda_Lambda_216_ec200,
    __args_2: __Cr_integral_constant_Operand_0_ea09a,
    __args_3: __Cr_integral_constant_Operand_1_86524,
    __args_4: __Cr_integral_constant_Operand_2_34f1c,
) {
    detail_BytecodeOperandsBase_17_5_6_4_ForEachOperand_Lambda_Lambda_216_ec200::call_83a8(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_5fa4(
    __args: *mut detail_BytecodeOperandsBase_17_5_6_4_ForEachOperand_Lambda_Lambda_216_6d504,
    __args_2: __Cr_integral_constant_Operand_0_ea09a,
    __args_3: __Cr_integral_constant_Operand_1_86524,
    __args_4: __Cr_integral_constant_Operand_2_34f1c,
) {
    detail_BytecodeOperandsBase_17_5_6_4_ForEachOperand_Lambda_Lambda_216_6d504::call_db79(
        __args, __args_2, __args_3, __args_4,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_a24b(
    __args: *mut BytecodeOperandsBase_37_5_ForEachOperand_Lambda_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_cb9df,
) {
    BytecodeOperandsBase_37_5_ForEachOperand_Lambda_Lambda::call_integral_constant_Operand_0(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_b60f(
    __args: *mut BytecodeOperandsBase_12_7_ForEachOperand_Lambda_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_d2d18,
) {
    BytecodeOperandsBase_12_7_ForEachOperand_Lambda_Lambda::call_integral_constant_Operand_0(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_4ccf(
    __args: *mut detail_BytecodeOperandsBase_2_4_ForEachOperand_Lambda_Lambda_216_e6a9e,
    __args_2: __Cr_integral_constant_Operand_0_01704,
) {
    detail_BytecodeOperandsBase_2_4_ForEachOperand_Lambda_Lambda_216_e6a9e::call_integral_constant_Operand_0(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_bcfd(
    __args: *mut detail_BytecodeOperandsBase_2_4_ForEachOperand_Lambda_Lambda_216_5e204,
    __args_2: __Cr_integral_constant_Operand_0_01704,
) {
    detail_BytecodeOperandsBase_2_4_ForEachOperand_Lambda_Lambda_216_5e204::call_integral_constant_Operand_0(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_6245(
    __args: *mut BytecodeOperandsBase_11_7_8_ForEachOperand_Lambda_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_6ba44,
    __args_3: __Cr_integral_constant_Operand_1_b94e0,
) {
    BytecodeOperandsBase_11_7_8_ForEachOperand_Lambda_Lambda::call_0ea8(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_bd47(
    __args: *mut BytecodeOperandsBase_4_7_ForEachOperand_Lambda_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_0fd61,
) {
    BytecodeOperandsBase_4_7_ForEachOperand_Lambda_Lambda::call_integral_constant_Operand_0(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_7d8a(
    __args: *mut BytecodeOperandsBase_6_7_ForEachOperand_Lambda_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_c009e,
) {
    BytecodeOperandsBase_6_7_ForEachOperand_Lambda_Lambda::call_integral_constant_Operand_0(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ff3e(
    __args: *mut BytecodeOperandsBase_35_5_ForEachOperand_Lambda_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_6db59,
) {
    BytecodeOperandsBase_35_5_ForEachOperand_Lambda_Lambda::call_integral_constant_Operand_0(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_fae8(
    __args: *mut BytecodeOperandsBase_7_7_1_ForEachOperand_Lambda_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_3a810,
    __args_3: __Cr_integral_constant_Operand_1_c9cef,
) {
    BytecodeOperandsBase_7_7_1_ForEachOperand_Lambda_Lambda::call_3466(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_081a(
    __args: *mut detail_BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperand_Lambda_Lambda_216_e15f2,
    __args_2: __Cr_integral_constant_Operand_0_3edd5,
    __args_3: __Cr_integral_constant_Operand_1_4f3ee,
    __args_4: __Cr_integral_constant_Operand_2_a88ca,
    __args_5: __Cr_integral_constant_Operand_3_b9fde,
    __args_6: __Cr_integral_constant_Operand_4_87536,
    __args_7: __Cr_integral_constant_Operand_5_7f29e,
) {
    detail_BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperand_Lambda_Lambda_216_e15f2::call_2440(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_4fbe(
    __args: *mut detail_BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperand_Lambda_Lambda_216_05d5c,
    __args_2: __Cr_integral_constant_Operand_0_3edd5,
    __args_3: __Cr_integral_constant_Operand_1_4f3ee,
    __args_4: __Cr_integral_constant_Operand_2_a88ca,
    __args_5: __Cr_integral_constant_Operand_3_b9fde,
    __args_6: __Cr_integral_constant_Operand_4_87536,
    __args_7: __Cr_integral_constant_Operand_5_7f29e,
) {
    detail_BytecodeOperandsBase_54_5_5_10_6_4_4_ForEachOperand_Lambda_Lambda_216_05d5c::call_5e0d(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_1b11(
    __args: *mut detail_BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperand_Lambda_Lambda_216_babbb,
    __args_2: __Cr_integral_constant_Operand_0_2b53e,
    __args_3: __Cr_integral_constant_Operand_1_60e12,
    __args_4: __Cr_integral_constant_Operand_2_414b4,
    __args_5: __Cr_integral_constant_Operand_3_5046a,
    __args_6: __Cr_integral_constant_Operand_4_4e736,
    __args_7: __Cr_integral_constant_Operand_5_c4008,
) {
    detail_BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperand_Lambda_Lambda_216_babbb::call_cc6c(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_3c97(
    __args: *mut detail_BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperand_Lambda_Lambda_216_5c59f,
    __args_2: __Cr_integral_constant_Operand_0_2b53e,
    __args_3: __Cr_integral_constant_Operand_1_60e12,
    __args_4: __Cr_integral_constant_Operand_2_414b4,
    __args_5: __Cr_integral_constant_Operand_3_5046a,
    __args_6: __Cr_integral_constant_Operand_4_4e736,
    __args_7: __Cr_integral_constant_Operand_5_c4008,
) {
    detail_BytecodeOperandsBase_56_5_5_3_6_4_4_ForEachOperand_Lambda_Lambda_216_5c59f::call_cb5d(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_88de(
    __args: *mut detail_BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperand_Lambda_Lambda_216_89bad,
    __args_2: __Cr_integral_constant_Operand_0_82ada,
    __args_3: __Cr_integral_constant_Operand_1_35e36,
    __args_4: __Cr_integral_constant_Operand_2_faca5,
    __args_5: __Cr_integral_constant_Operand_3_f2816,
    __args_6: __Cr_integral_constant_Operand_4_f6283,
    __args_7: __Cr_integral_constant_Operand_5_35f80,
    __args_8: __Cr_integral_constant_Operand_6_90c0a,
) {
    detail_BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperand_Lambda_Lambda_216_89bad::call_c746(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_0608(
    __args: *mut detail_BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperand_Lambda_Lambda_216_88e69,
    __args_2: __Cr_integral_constant_Operand_0_82ada,
    __args_3: __Cr_integral_constant_Operand_1_35e36,
    __args_4: __Cr_integral_constant_Operand_2_faca5,
    __args_5: __Cr_integral_constant_Operand_3_f2816,
    __args_6: __Cr_integral_constant_Operand_4_f6283,
    __args_7: __Cr_integral_constant_Operand_5_35f80,
    __args_8: __Cr_integral_constant_Operand_6_90c0a,
) {
    detail_BytecodeOperandsBase_55_5_5_3_2_6_4_4_ForEachOperand_Lambda_Lambda_216_88e69::call_2dd4(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_5402(
    __args: *mut detail_BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperand_Lambda_Lambda_216_83b9f,
    __args_2: __Cr_integral_constant_Operand_0_3b4b2,
    __args_3: __Cr_integral_constant_Operand_1_b82ee,
    __args_4: __Cr_integral_constant_Operand_2_77ae8,
    __args_5: __Cr_integral_constant_Operand_3_975d4,
    __args_6: __Cr_integral_constant_Operand_4_27986,
    __args_7: __Cr_integral_constant_Operand_5_aad88,
    __args_8: __Cr_integral_constant_Operand_6_e2148,
) {
    detail_BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperand_Lambda_Lambda_216_83b9f::call_6b33(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_a386(
    __args: *mut detail_BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperand_Lambda_Lambda_216_5df26,
    __args_2: __Cr_integral_constant_Operand_0_3b4b2,
    __args_3: __Cr_integral_constant_Operand_1_b82ee,
    __args_4: __Cr_integral_constant_Operand_2_77ae8,
    __args_5: __Cr_integral_constant_Operand_3_975d4,
    __args_6: __Cr_integral_constant_Operand_4_27986,
    __args_7: __Cr_integral_constant_Operand_5_aad88,
    __args_8: __Cr_integral_constant_Operand_6_e2148,
) {
    detail_BytecodeOperandsBase_57_5_5_3_3_6_4_4_ForEachOperand_Lambda_Lambda_216_5df26::call_e268(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_496f(
    __args: *mut detail_BytecodeOperandsBase_58_5_5_3_10_6_4_4_ForEachOperand_Lambda_Lambda_216_aa955,
    __args_2: __Cr_integral_constant_Operand_0_2cdf1,
    __args_3: __Cr_integral_constant_Operand_1_bc771,
    __args_4: __Cr_integral_constant_Operand_2_f5827,
    __args_5: __Cr_integral_constant_Operand_3_91644,
    __args_6: __Cr_integral_constant_Operand_4_f0553,
    __args_7: __Cr_integral_constant_Operand_5_45252,
    __args_8: __Cr_integral_constant_Operand_6_3e766,
) {
    detail_BytecodeOperandsBase_58_5_5_3_10_6_4_4_ForEachOperand_Lambda_Lambda_216_aa955::call_78a8(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_80df(
    __args: *mut detail_BytecodeOperandsBase_58_5_5_3_10_6_4_4_ForEachOperand_Lambda_Lambda_216_6b79e,
    __args_2: __Cr_integral_constant_Operand_0_2cdf1,
    __args_3: __Cr_integral_constant_Operand_1_bc771,
    __args_4: __Cr_integral_constant_Operand_2_f5827,
    __args_5: __Cr_integral_constant_Operand_3_91644,
    __args_6: __Cr_integral_constant_Operand_4_f0553,
    __args_7: __Cr_integral_constant_Operand_5_45252,
    __args_8: __Cr_integral_constant_Operand_6_3e766,
) {
    detail_BytecodeOperandsBase_58_5_5_3_10_6_4_4_ForEachOperand_Lambda_Lambda_216_6b79e::call_35ab(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_dd59(
    __args: *mut detail_BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperand_Lambda_Lambda_216_b333c,
    __args_2: __Cr_integral_constant_Operand_0_30e22,
    __args_3: __Cr_integral_constant_Operand_1_4af44,
    __args_4: __Cr_integral_constant_Operand_2_4557d,
    __args_5: __Cr_integral_constant_Operand_3_77bb1,
    __args_6: __Cr_integral_constant_Operand_4_a7044,
    __args_7: __Cr_integral_constant_Operand_5_cb703,
    __args_8: __Cr_integral_constant_Operand_6_c6997,
    __args_9: __Cr_integral_constant_Operand_7_87eb5,
    __args_10: __Cr_integral_constant_Operand_8_77a1d,
    __args_11: __Cr_integral_constant_Operand_9_39746,
    __args_12: __Cr_integral_constant_Operand_10_bb25b,
    __args_13: __Cr_integral_constant_Operand_11_1a069,
    __args_14: integral_constant_Operand_12,
    __args_15: integral_constant_Operand_13,
    __args_16: integral_constant_Operand_14,
    __args_17: integral_constant_Operand_15,
    __args_18: integral_constant_Operand_16,
    __args_19: integral_constant_Operand_17,
    __args_20: integral_constant_Operand_18,
    __args_21: integral_constant_Operand_19,
) {
    detail_BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperand_Lambda_Lambda_216_b333c::call_a6df(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13, __args_14, __args_15, __args_16, __args_17, __args_18, __args_19, __args_20, __args_21,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_6850(
    __args: *mut detail_BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperand_Lambda_Lambda_216_ab28d,
    __args_2: __Cr_integral_constant_Operand_0_30e22,
    __args_3: __Cr_integral_constant_Operand_1_4af44,
    __args_4: __Cr_integral_constant_Operand_2_4557d,
    __args_5: __Cr_integral_constant_Operand_3_77bb1,
    __args_6: __Cr_integral_constant_Operand_4_a7044,
    __args_7: __Cr_integral_constant_Operand_5_cb703,
    __args_8: __Cr_integral_constant_Operand_6_c6997,
    __args_9: __Cr_integral_constant_Operand_7_87eb5,
    __args_10: __Cr_integral_constant_Operand_8_77a1d,
    __args_11: __Cr_integral_constant_Operand_9_39746,
    __args_12: __Cr_integral_constant_Operand_10_bb25b,
    __args_13: __Cr_integral_constant_Operand_11_1a069,
    __args_14: integral_constant_Operand_12,
    __args_15: integral_constant_Operand_13,
    __args_16: integral_constant_Operand_14,
    __args_17: integral_constant_Operand_15,
    __args_18: integral_constant_Operand_16,
    __args_19: integral_constant_Operand_17,
    __args_20: integral_constant_Operand_18,
    __args_21: integral_constant_Operand_19,
) {
    detail_BytecodeOperandsBase_60_5_5_10_6_4_5_8cb1_ForEachOperand_Lambda_Lambda_216_ab28d::call_a4a6(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13, __args_14, __args_15, __args_16, __args_17, __args_18, __args_19, __args_20, __args_21,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_4bd7(
    __args: *mut detail_BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperand_Lambda_Lambda_216_1f9f8,
    __args_2: __Cr_integral_constant_Operand_0_b7636,
    __args_3: __Cr_integral_constant_Operand_1_d52c1,
    __args_4: __Cr_integral_constant_Operand_2_05c73,
    __args_5: __Cr_integral_constant_Operand_3_c2ec6,
    __args_6: __Cr_integral_constant_Operand_4_d2893,
    __args_7: __Cr_integral_constant_Operand_5_95683,
    __args_8: __Cr_integral_constant_Operand_6_c5074,
    __args_9: __Cr_integral_constant_Operand_7_89e57,
    __args_10: __Cr_integral_constant_Operand_8_17634,
    __args_11: __Cr_integral_constant_Operand_9_0b1e2,
    __args_12: __Cr_integral_constant_Operand_10_1614e,
    __args_13: __Cr_integral_constant_Operand_11_4a447,
) {
    detail_BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperand_Lambda_Lambda_216_1f9f8::call_2e6b(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_24d0(
    __args: *mut detail_BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperand_Lambda_Lambda_216_5cacd,
    __args_2: __Cr_integral_constant_Operand_0_b7636,
    __args_3: __Cr_integral_constant_Operand_1_d52c1,
    __args_4: __Cr_integral_constant_Operand_2_05c73,
    __args_5: __Cr_integral_constant_Operand_3_c2ec6,
    __args_6: __Cr_integral_constant_Operand_4_d2893,
    __args_7: __Cr_integral_constant_Operand_5_95683,
    __args_8: __Cr_integral_constant_Operand_6_c5074,
    __args_9: __Cr_integral_constant_Operand_7_89e57,
    __args_10: __Cr_integral_constant_Operand_8_17634,
    __args_11: __Cr_integral_constant_Operand_9_0b1e2,
    __args_12: __Cr_integral_constant_Operand_10_1614e,
    __args_13: __Cr_integral_constant_Operand_11_4a447,
) {
    detail_BytecodeOperandsBase_59_5_5_2_2_6_2_2_2_2_4_4_4_ForEachOperand_Lambda_Lambda_216_5cacd::call_9cd9(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_a609(
    __args: *mut BytecodeOperandsBase_3_7_5_ForEachOperand_Lambda_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_6dd5a,
    __args_3: __Cr_integral_constant_Operand_1_a291a,
) {
    BytecodeOperandsBase_3_7_5_ForEachOperand_Lambda_Lambda::call_36c4(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_4ce5(
    __args: *mut BytecodeOperandsBase_5_7_ForEachOperand_Lambda_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_47f22,
) {
    BytecodeOperandsBase_5_7_ForEachOperand_Lambda_Lambda::call_integral_constant_Operand_0(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_6810(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_47_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_3e3bb,
    __args_3: __Cr_integral_constant_Operand_1_67e68,
) -> tuple_i16_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_47_Lambda::call_4f80(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_70b7(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_15_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_23b62,
) -> tuple_i16 {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_15_Lambda::call_integral_constant_Operand_0(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_816a(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_9_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_a71af,
    __args_3: __Cr_integral_constant_Operand_1_5ee1c,
) -> tuple_u16_i16 {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_9_Lambda::call_aa97(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ae8b(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_45_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_e618b,
    __args_3: __Cr_integral_constant_Operand_1_f44d1,
    __args_4: __Cr_integral_constant_Operand_2_3c1fb,
) -> tuple_u32_u32_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_45_Lambda::call_1748(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_7f73(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_46_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_e142f,
    __args_3: __Cr_integral_constant_Operand_1_6c66f,
    __args_4: __Cr_integral_constant_Operand_2_a857b,
) -> tuple_u32_u32_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_46_Lambda::call_182d(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_3ab2(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_36_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_4b42c,
) -> tuple_i16 {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_36_Lambda::call_integral_constant_Operand_0(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_4be1(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_43_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_87995,
    __args_3: __Cr_integral_constant_Operand_1_3d933,
) -> tuple_u32_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_43_Lambda::call_c528(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ae00(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_32_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_56ad1,
    __args_3: __Cr_integral_constant_Operand_1_77354,
) -> tuple_i16_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_32_Lambda::call_66c5(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_16a1(
    ret: *mut tuple_Label_ptr_ZoneVector_u8,
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_38_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_6adcc,
    __args_3: __Cr_integral_constant_Operand_1_f4ee0,
) {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_38_Lambda::call_e84b(ret, __args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_9df9(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_20_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_25fe5,
    __args_3: __Cr_integral_constant_Operand_1_2cf43,
) -> tuple_u16_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_20_Lambda::call_371e(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_53ec(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_22_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_62aba,
    __args_3: __Cr_integral_constant_Operand_1_75611,
    __args_4: __Cr_integral_constant_Operand_2_0dd4e,
) -> tuple_u16_u32_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_22_Lambda::call_3d7b(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_3b6a(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_28_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_93b07,
    __args_3: __Cr_integral_constant_Operand_1_84dd7,
) -> tuple_u16_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_28_Lambda::call_3887(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_e80a(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_25_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_073ae,
    __args_3: __Cr_integral_constant_Operand_1_1d35c,
    __args_4: __Cr_integral_constant_Operand_2_ba331,
) -> tuple_u16_u16_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_25_Lambda::call_89d8(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_fede(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_27_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_48856,
    __args_3: __Cr_integral_constant_Operand_1_479cc,
) -> tuple_u16_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_27_Lambda::call_4811(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_3b9b(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_26_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_3f4e1,
    __args_3: __Cr_integral_constant_Operand_1_96421,
    __args_4: __Cr_integral_constant_Operand_2_4daa1,
) -> tuple_u16_u16_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_26_Lambda::call_0c9b(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_32b0(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_34_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_5fb1a,
) -> tuple_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_34_Lambda::call_integral_constant_Operand_0(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_2d27(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_44_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_f111e,
    __args_3: __Cr_integral_constant_Operand_1_ec36b,
) -> tuple_u32_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_44_Lambda::call_af23(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_9c14(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_33_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_3236e,
    __args_3: __Cr_integral_constant_Operand_1_034f9,
) -> tuple_i16_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_33_Lambda::call_6528(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_f871(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_48_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_e8e77,
    __args_3: __Cr_integral_constant_Operand_1_a8ae3,
) -> tuple_u16_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_48_Lambda::call_b1fb(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_9f92(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_51_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_d4803,
    __args_3: __Cr_integral_constant_Operand_1_2595e,
) -> tuple_u16_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_51_Lambda::call_a030(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_1e68(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_49_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_4a1bf,
    __args_3: __Cr_integral_constant_Operand_1_2831b,
) -> tuple_u16_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_49_Lambda::call_7588(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_fa60(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_52_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_f49ce,
    __args_3: __Cr_integral_constant_Operand_1_418fa,
) -> tuple_u16_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_52_Lambda::call_4584(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_89a2(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_50_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_8dd96,
    __args_3: __Cr_integral_constant_Operand_1_69609,
) -> tuple_u16_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_50_Lambda::call_6d20(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_6c3d(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_53_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_bfeeb,
    __args_3: __Cr_integral_constant_Operand_1_94f19,
) -> tuple_u16_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_53_Lambda::call_38ab(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_8e27(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_21_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_419ab,
    __args_3: __Cr_integral_constant_Operand_1_4050f,
) -> tuple_u16_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_21_Lambda::call_e67a(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_81d9(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_23_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_e04f6,
    __args_3: __Cr_integral_constant_Operand_1_e2104,
    __args_4: __Cr_integral_constant_Operand_2_626f3,
) -> tuple_u16_u32_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_23_Lambda::call_1fa3(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_1c65(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_24_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_5054b,
    __args_3: __Cr_integral_constant_Operand_1_78841,
    __args_4: __Cr_integral_constant_Operand_2_003ec,
    __args_5: __Cr_integral_constant_Operand_3_1877b,
) -> tuple_u16_u16_u16_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_24_Lambda::call_cf3c(
        __args, __args_2, __args_3, __args_4, __args_5,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_cfb3(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_18_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_7ad3d,
    __args_3: __Cr_integral_constant_Operand_1_d7452,
) -> tuple_i16_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_18_Lambda::call_6c39(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_27ad(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_19_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_7dfd6,
    __args_3: __Cr_integral_constant_Operand_1_48df3,
) -> tuple_StandardCharacterSet_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_19_Lambda::call_b8cc(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_a805(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_8_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_57e32,
    __args_3: __Cr_integral_constant_Operand_1_ed09c,
) -> tuple_u16_u16 {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_8_Lambda::call_d551(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ea1c(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_16_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_9ed80,
) -> tuple_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_16_Lambda::call_integral_constant_Operand_0(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_046f(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_31_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_6da46,
    __args_3: __Cr_integral_constant_Operand_1_cbb11,
) -> tuple_u16_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_31_Lambda::call_88a1(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_866e(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_30_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_82928,
    __args_3: __Cr_integral_constant_Operand_1_c6201,
    __args_4: __Cr_integral_constant_Operand_2_3408f,
) -> tuple_u16_i32_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_30_Lambda::call_9a4f(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_5fd9(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_29_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_e2c40,
    __args_3: __Cr_integral_constant_Operand_1_9a2f8,
    __args_4: __Cr_integral_constant_Operand_2_b90f2,
) -> tuple_u16_i32_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_29_Lambda::call_4d42(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_f940(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_39_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_4c48d,
    __args_3: __Cr_integral_constant_Operand_1_758e2,
    __args_4: __Cr_integral_constant_Operand_2_7f1db,
) -> tuple_i16_i32_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_39_Lambda::call_f147(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_06fc(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_40_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_1a8fb,
) -> tuple_i16 {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_40_Lambda::call_integral_constant_Operand_0(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_2414(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_41_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_fa2a4,
    __args_3: __Cr_integral_constant_Operand_1_ad654,
    __args_4: __Cr_integral_constant_Operand_2_84f80,
) -> tuple_i16_i32_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_41_Lambda::call_da36(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_2056(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_42_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_3fc58,
) -> tuple_i16 {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_42_Lambda::call_integral_constant_Operand_0(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_a683(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_17_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_ea09a,
    __args_3: __Cr_integral_constant_Operand_1_86524,
    __args_4: __Cr_integral_constant_Operand_2_34f1c,
) -> tuple_i16_i32_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_17_Lambda::call_d338(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_6e81(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_37_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_cb9df,
) -> tuple_i16 {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_37_Lambda::call_integral_constant_Operand_0(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_678b(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_12_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_d2d18,
) -> tuple_u16 {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_12_Lambda::call_integral_constant_Operand_0(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_a817(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_2_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_01704,
) -> tuple_Label_ptr {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_2_Lambda::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_aa15(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_11_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_6ba44,
    __args_3: __Cr_integral_constant_Operand_1_b94e0,
) -> tuple_u16_StackCheckFlag {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_11_Lambda::call_a490(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_b199(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_4_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_0fd61,
) -> tuple_u16 {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_4_Lambda::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_247a(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_6_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_c009e,
) -> tuple_u16 {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_6_Lambda::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_deb1(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_35_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_6db59,
) -> tuple_i16 {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_35_Lambda::call_integral_constant_Operand_0(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_c999(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_7_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_3a810,
    __args_3: __Cr_integral_constant_Operand_1_c9cef,
) -> tuple_u16_i32 {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_7_Lambda::call_a4c4(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_b83b(
    ret: *mut tuple_i16_i16_586d,
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_54_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_3edd5,
    __args_3: __Cr_integral_constant_Operand_1_4f3ee,
    __args_4: __Cr_integral_constant_Operand_2_a88ca,
    __args_5: __Cr_integral_constant_Operand_3_b9fde,
    __args_6: __Cr_integral_constant_Operand_4_87536,
    __args_7: __Cr_integral_constant_Operand_5_7f29e,
) {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_54_Lambda::call_cb6d(
        ret, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_6f7c(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_56_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_2b53e,
    __args_3: __Cr_integral_constant_Operand_1_60e12,
    __args_4: __Cr_integral_constant_Operand_2_414b4,
    __args_5: __Cr_integral_constant_Operand_3_5046a,
    __args_6: __Cr_integral_constant_Operand_4_4e736,
    __args_7: __Cr_integral_constant_Operand_5_c4008,
) -> tuple_i16_i16_u16_i32_318b {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_56_Lambda::call_108b(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_388d(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_55_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_82ada,
    __args_3: __Cr_integral_constant_Operand_1_35e36,
    __args_4: __Cr_integral_constant_Operand_2_faca5,
    __args_5: __Cr_integral_constant_Operand_3_f2816,
    __args_6: __Cr_integral_constant_Operand_4_f6283,
    __args_7: __Cr_integral_constant_Operand_5_35f80,
    __args_8: __Cr_integral_constant_Operand_6_90c0a,
) -> tuple_i16_i16_u16_u32_186c {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_55_Lambda::call_2772(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_d527(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_57_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_3b4b2,
    __args_3: __Cr_integral_constant_Operand_1_b82ee,
    __args_4: __Cr_integral_constant_Operand_2_77ae8,
    __args_5: __Cr_integral_constant_Operand_3_975d4,
    __args_6: __Cr_integral_constant_Operand_4_27986,
    __args_7: __Cr_integral_constant_Operand_5_aad88,
    __args_8: __Cr_integral_constant_Operand_6_e2148,
) -> tuple_i16_i16_u16_u16_381b {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_57_Lambda::call_43fd(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_dfd5(
    ret: *mut tuple_i16_i16_u16_50c0,
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_58_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_2cdf1,
    __args_3: __Cr_integral_constant_Operand_1_bc771,
    __args_4: __Cr_integral_constant_Operand_2_f5827,
    __args_5: __Cr_integral_constant_Operand_3_91644,
    __args_6: __Cr_integral_constant_Operand_4_f0553,
    __args_7: __Cr_integral_constant_Operand_5_45252,
    __args_8: __Cr_integral_constant_Operand_6_3e766,
) {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_58_Lambda::call_f830(
        ret, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_e5da(
    ret: *mut tuple_i16_i16_8909,
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_60_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_30e22,
    __args_3: __Cr_integral_constant_Operand_1_4af44,
    __args_4: __Cr_integral_constant_Operand_2_4557d,
    __args_5: __Cr_integral_constant_Operand_3_77bb1,
    __args_6: __Cr_integral_constant_Operand_4_a7044,
    __args_7: __Cr_integral_constant_Operand_5_cb703,
    __args_8: __Cr_integral_constant_Operand_6_c6997,
    __args_9: __Cr_integral_constant_Operand_7_87eb5,
    __args_10: __Cr_integral_constant_Operand_8_77a1d,
    __args_11: __Cr_integral_constant_Operand_9_39746,
    __args_12: __Cr_integral_constant_Operand_10_bb25b,
    __args_13: __Cr_integral_constant_Operand_11_1a069,
    __args_14: integral_constant_Operand_12,
    __args_15: integral_constant_Operand_13,
    __args_16: integral_constant_Operand_14,
    __args_17: integral_constant_Operand_15,
    __args_18: integral_constant_Operand_16,
    __args_19: integral_constant_Operand_17,
    __args_20: integral_constant_Operand_18,
    __args_21: integral_constant_Operand_19,
) {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_60_Lambda::call_311d(
        ret, __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10,
        __args_11, __args_12, __args_13, __args_14, __args_15, __args_16, __args_17, __args_18, __args_19, __args_20,
        __args_21,
    );
}

#[inline]
pub unsafe fn __invoke_Lambda_5acc(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_59_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_b7636,
    __args_3: __Cr_integral_constant_Operand_1_d52c1,
    __args_4: __Cr_integral_constant_Operand_2_05c73,
    __args_5: __Cr_integral_constant_Operand_3_c2ec6,
    __args_6: __Cr_integral_constant_Operand_4_d2893,
    __args_7: __Cr_integral_constant_Operand_5_95683,
    __args_8: __Cr_integral_constant_Operand_6_c5074,
    __args_9: __Cr_integral_constant_Operand_7_89e57,
    __args_10: __Cr_integral_constant_Operand_8_17634,
    __args_11: __Cr_integral_constant_Operand_9_0b1e2,
    __args_12: __Cr_integral_constant_Operand_10_1614e,
    __args_13: __Cr_integral_constant_Operand_11_4a447,
) -> tuple_i16_i16_u32_u32_35e8 {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_59_Lambda::call_1721(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_e59c(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_3_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_6dd5a,
    __args_3: __Cr_integral_constant_Operand_1_a291a,
) -> tuple_u16_i16 {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_3_Lambda::call_c042(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_f493(
    __args: *mut CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_5_Lambda,
    __args_2: __Cr_integral_constant_Operand_0_47f22,
) -> tuple_u16 {
    CodeGenerator_GetArgumentValuesAsTuple_BytecodeOperands_5_Lambda::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_c91c(
    __args: *mut RawMatch_u16_Lambda_1000,
    __args_2: __Cr_integral_constant_Operand_0_7dfd6,
    __args_3: __Cr_integral_constant_Operand_1_48df3,
) -> tuple_StandardCharacterSet_u32 {
    RawMatch_u16_Lambda_1000::call_67fa(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_8847(
    __args: *mut RawMatch_u8_Lambda_1000,
    __args_2: __Cr_integral_constant_Operand_0_7dfd6,
    __args_3: __Cr_integral_constant_Operand_1_48df3,
) -> tuple_StandardCharacterSet_u32 {
    RawMatch_u8_Lambda_1000::call_ad86(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_d286(
    __args: *mut RawMatch_u16_Lambda_1010,
    __args_2: __Cr_integral_constant_Operand_0_2b53e,
    __args_3: __Cr_integral_constant_Operand_1_60e12,
    __args_4: __Cr_integral_constant_Operand_2_414b4,
    __args_5: __Cr_integral_constant_Operand_3_5046a,
    __args_6: __Cr_integral_constant_Operand_4_4e736,
    __args_7: __Cr_integral_constant_Operand_5_c4008,
) -> tuple_i16_i16_u16_i32_u32_u32 {
    RawMatch_u16_Lambda_1010::call_a71b(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7)
}

#[inline]
pub unsafe fn __invoke_Lambda_5762(
    __args: *mut RawMatch_u8_Lambda_1010,
    __args_2: __Cr_integral_constant_Operand_0_2b53e,
    __args_3: __Cr_integral_constant_Operand_1_60e12,
    __args_4: __Cr_integral_constant_Operand_2_414b4,
    __args_5: __Cr_integral_constant_Operand_3_5046a,
    __args_6: __Cr_integral_constant_Operand_4_4e736,
    __args_7: __Cr_integral_constant_Operand_5_c4008,
) -> tuple_i16_i16_u16_i32_u32_u32 {
    RawMatch_u8_Lambda_1010::call_f8a6(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7)
}

#[inline]
pub unsafe fn __invoke_Lambda_8ccd(
    __args: *mut RawMatch_u16_Lambda_1023,
    __args_2: __Cr_integral_constant_Operand_0_82ada,
    __args_3: __Cr_integral_constant_Operand_1_35e36,
    __args_4: __Cr_integral_constant_Operand_2_faca5,
    __args_5: __Cr_integral_constant_Operand_3_f2816,
    __args_6: __Cr_integral_constant_Operand_4_f6283,
    __args_7: __Cr_integral_constant_Operand_5_35f80,
    __args_8: __Cr_integral_constant_Operand_6_90c0a,
) -> tuple_i16_i16_u16_u32_i32_u32_u32 {
    RawMatch_u16_Lambda_1023::call_d0c0(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8)
}

#[inline]
pub unsafe fn __invoke_Lambda_38e9(
    __args: *mut RawMatch_u8_Lambda_1023,
    __args_2: __Cr_integral_constant_Operand_0_82ada,
    __args_3: __Cr_integral_constant_Operand_1_35e36,
    __args_4: __Cr_integral_constant_Operand_2_faca5,
    __args_5: __Cr_integral_constant_Operand_3_f2816,
    __args_6: __Cr_integral_constant_Operand_4_f6283,
    __args_7: __Cr_integral_constant_Operand_5_35f80,
    __args_8: __Cr_integral_constant_Operand_6_90c0a,
) -> tuple_i16_i16_u16_u32_i32_u32_u32 {
    RawMatch_u8_Lambda_1023::call_22c6(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8)
}

#[inline]
pub unsafe fn __invoke_Lambda_eaa9(
    __args: *mut RawMatch_u16_Lambda_1036,
    __args_2: __Cr_integral_constant_Operand_0_3edd5,
    __args_3: __Cr_integral_constant_Operand_1_4f3ee,
    __args_4: __Cr_integral_constant_Operand_2_a88ca,
    __args_5: __Cr_integral_constant_Operand_3_b9fde,
    __args_6: __Cr_integral_constant_Operand_4_87536,
    __args_7: __Cr_integral_constant_Operand_5_7f29e,
) -> tuple_i16_i16_const_u8_ptr_i32_u32_u32 {
    RawMatch_u16_Lambda_1036::call_b19c(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7)
}

#[inline]
pub unsafe fn __invoke_Lambda_06e5(
    __args: *mut RawMatch_u8_Lambda_1036,
    __args_2: __Cr_integral_constant_Operand_0_3edd5,
    __args_3: __Cr_integral_constant_Operand_1_4f3ee,
    __args_4: __Cr_integral_constant_Operand_2_a88ca,
    __args_5: __Cr_integral_constant_Operand_3_b9fde,
    __args_6: __Cr_integral_constant_Operand_4_87536,
    __args_7: __Cr_integral_constant_Operand_5_7f29e,
) -> tuple_i16_i16_const_u8_ptr_i32_u32_u32 {
    RawMatch_u8_Lambda_1036::call_36e2(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7)
}

#[inline]
pub unsafe fn __invoke_Lambda_25cf(
    __args: *mut RawMatch_u8_Lambda_1049,
    __args_2: __Cr_integral_constant_Operand_0_2cdf1,
    __args_3: __Cr_integral_constant_Operand_1_bc771,
    __args_4: __Cr_integral_constant_Operand_2_f5827,
    __args_5: __Cr_integral_constant_Operand_3_91644,
    __args_6: __Cr_integral_constant_Operand_4_f0553,
    __args_7: __Cr_integral_constant_Operand_5_45252,
    __args_8: __Cr_integral_constant_Operand_6_3e766,
) -> tuple_i16_i16_u16_3bcd {
    RawMatch_u8_Lambda_1049::call_a1b7(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8)
}

#[inline]
pub unsafe fn __invoke_Lambda_0d0c(
    __args: *mut RawMatch_u16_Lambda_1049,
    __args_2: __Cr_integral_constant_Operand_0_2cdf1,
    __args_3: __Cr_integral_constant_Operand_1_bc771,
    __args_4: __Cr_integral_constant_Operand_2_f5827,
    __args_5: __Cr_integral_constant_Operand_3_91644,
    __args_6: __Cr_integral_constant_Operand_4_f0553,
    __args_7: __Cr_integral_constant_Operand_5_45252,
    __args_8: __Cr_integral_constant_Operand_6_3e766,
) -> tuple_i16_i16_u16_3bcd {
    RawMatch_u16_Lambda_1049::call_65b5(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8)
}

#[inline]
pub unsafe fn __invoke_Lambda_dd74(
    __args: *mut RawMatch_u16_Lambda_1066,
    __args_2: __Cr_integral_constant_Operand_0_3b4b2,
    __args_3: __Cr_integral_constant_Operand_1_b82ee,
    __args_4: __Cr_integral_constant_Operand_2_77ae8,
    __args_5: __Cr_integral_constant_Operand_3_975d4,
    __args_6: __Cr_integral_constant_Operand_4_27986,
    __args_7: __Cr_integral_constant_Operand_5_aad88,
    __args_8: __Cr_integral_constant_Operand_6_e2148,
) -> tuple_i16_i16_u16_u16_i32_u32_u32 {
    RawMatch_u16_Lambda_1066::call_37c6(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8)
}

#[inline]
pub unsafe fn __invoke_Lambda_0300(
    __args: *mut RawMatch_u8_Lambda_1066,
    __args_2: __Cr_integral_constant_Operand_0_3b4b2,
    __args_3: __Cr_integral_constant_Operand_1_b82ee,
    __args_4: __Cr_integral_constant_Operand_2_77ae8,
    __args_5: __Cr_integral_constant_Operand_3_975d4,
    __args_6: __Cr_integral_constant_Operand_4_27986,
    __args_7: __Cr_integral_constant_Operand_5_aad88,
    __args_8: __Cr_integral_constant_Operand_6_e2148,
) -> tuple_i16_i16_u16_u16_i32_u32_u32 {
    RawMatch_u8_Lambda_1066::call_0cd0(__args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8)
}

#[inline]
pub unsafe fn __invoke_Lambda_e377(
    __args: *mut RawMatch_u16_Lambda_1086,
    __args_2: __Cr_integral_constant_Operand_0_b7636,
    __args_3: __Cr_integral_constant_Operand_1_d52c1,
    __args_4: __Cr_integral_constant_Operand_2_05c73,
    __args_5: __Cr_integral_constant_Operand_3_c2ec6,
    __args_6: __Cr_integral_constant_Operand_4_d2893,
    __args_7: __Cr_integral_constant_Operand_5_95683,
    __args_8: __Cr_integral_constant_Operand_6_c5074,
    __args_9: __Cr_integral_constant_Operand_7_89e57,
    __args_10: __Cr_integral_constant_Operand_8_17634,
    __args_11: __Cr_integral_constant_Operand_9_0b1e2,
    __args_12: __Cr_integral_constant_Operand_10_1614e,
    __args_13: __Cr_integral_constant_Operand_11_4a447,
) -> tuple_i16_i16_u32_u32_5949 {
    RawMatch_u16_Lambda_1086::call_cdf7(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_5720(
    __args: *mut RawMatch_u8_Lambda_1086,
    __args_2: __Cr_integral_constant_Operand_0_b7636,
    __args_3: __Cr_integral_constant_Operand_1_d52c1,
    __args_4: __Cr_integral_constant_Operand_2_05c73,
    __args_5: __Cr_integral_constant_Operand_3_c2ec6,
    __args_6: __Cr_integral_constant_Operand_4_d2893,
    __args_7: __Cr_integral_constant_Operand_5_95683,
    __args_8: __Cr_integral_constant_Operand_6_c5074,
    __args_9: __Cr_integral_constant_Operand_7_89e57,
    __args_10: __Cr_integral_constant_Operand_8_17634,
    __args_11: __Cr_integral_constant_Operand_9_0b1e2,
    __args_12: __Cr_integral_constant_Operand_10_1614e,
    __args_13: __Cr_integral_constant_Operand_11_4a447,
) -> tuple_i16_i16_u32_u32_5949 {
    RawMatch_u8_Lambda_1086::call_d925(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_ed20(
    __args: *mut RawMatch_u16_Lambda_1111,
    __args_2: __Cr_integral_constant_Operand_0_30e22,
    __args_3: __Cr_integral_constant_Operand_1_4af44,
    __args_4: __Cr_integral_constant_Operand_2_4557d,
    __args_5: __Cr_integral_constant_Operand_3_77bb1,
    __args_6: __Cr_integral_constant_Operand_4_a7044,
    __args_7: __Cr_integral_constant_Operand_5_cb703,
    __args_8: __Cr_integral_constant_Operand_6_c6997,
    __args_9: __Cr_integral_constant_Operand_7_87eb5,
    __args_10: __Cr_integral_constant_Operand_8_77a1d,
    __args_11: __Cr_integral_constant_Operand_9_39746,
    __args_12: __Cr_integral_constant_Operand_10_bb25b,
    __args_13: __Cr_integral_constant_Operand_11_1a069,
    __args_14: integral_constant_Operand_12,
    __args_15: integral_constant_Operand_13,
    __args_16: integral_constant_Operand_14,
    __args_17: integral_constant_Operand_15,
    __args_18: integral_constant_Operand_16,
    __args_19: integral_constant_Operand_17,
    __args_20: integral_constant_Operand_18,
    __args_21: integral_constant_Operand_19,
) -> tuple_i16_i16_3642 {
    RawMatch_u16_Lambda_1111::call_2501(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13, __args_14, __args_15, __args_16, __args_17, __args_18, __args_19, __args_20, __args_21,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_3817(
    __args: *mut RawMatch_u8_Lambda_1111,
    __args_2: __Cr_integral_constant_Operand_0_30e22,
    __args_3: __Cr_integral_constant_Operand_1_4af44,
    __args_4: __Cr_integral_constant_Operand_2_4557d,
    __args_5: __Cr_integral_constant_Operand_3_77bb1,
    __args_6: __Cr_integral_constant_Operand_4_a7044,
    __args_7: __Cr_integral_constant_Operand_5_cb703,
    __args_8: __Cr_integral_constant_Operand_6_c6997,
    __args_9: __Cr_integral_constant_Operand_7_87eb5,
    __args_10: __Cr_integral_constant_Operand_8_77a1d,
    __args_11: __Cr_integral_constant_Operand_9_39746,
    __args_12: __Cr_integral_constant_Operand_10_bb25b,
    __args_13: __Cr_integral_constant_Operand_11_1a069,
    __args_14: integral_constant_Operand_12,
    __args_15: integral_constant_Operand_13,
    __args_16: integral_constant_Operand_14,
    __args_17: integral_constant_Operand_15,
    __args_18: integral_constant_Operand_16,
    __args_19: integral_constant_Operand_17,
    __args_20: integral_constant_Operand_18,
    __args_21: integral_constant_Operand_19,
) -> tuple_i16_i16_3642 {
    RawMatch_u8_Lambda_1111::call_73b0(
        __args, __args_2, __args_3, __args_4, __args_5, __args_6, __args_7, __args_8, __args_9, __args_10, __args_11,
        __args_12, __args_13, __args_14, __args_15, __args_16, __args_17, __args_18, __args_19, __args_20, __args_21,
    )
}

#[inline]
pub unsafe fn __invoke_Lambda_5b00(
    __args: *mut RawMatch_u16_Lambda_585,
    __args_2: __Cr_integral_constant_Operand_0_01704,
) -> tuple_u32 {
    RawMatch_u16_Lambda_585::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_e3f2(
    __args: *mut RawMatch_u8_Lambda_585,
    __args_2: __Cr_integral_constant_Operand_0_01704,
) -> tuple_u32 {
    RawMatch_u8_Lambda_585::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_3180(
    __args: *mut RawMatch_u8_Lambda_592,
    __args_2: __Cr_integral_constant_Operand_0_6ba44,
    __args_3: __Cr_integral_constant_Operand_1_b94e0,
) -> tuple_u16_StackCheckFlag {
    RawMatch_u8_Lambda_592::call_23a4(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_bb64(
    __args: *mut RawMatch_u16_Lambda_592,
    __args_2: __Cr_integral_constant_Operand_0_6ba44,
    __args_3: __Cr_integral_constant_Operand_1_b94e0,
) -> tuple_u16_StackCheckFlag {
    RawMatch_u16_Lambda_592::call_f246(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_66f0(
    __args: *mut RawMatch_u8_Lambda_600,
    __args_2: __Cr_integral_constant_Operand_0_3a810,
    __args_3: __Cr_integral_constant_Operand_1_c9cef,
) -> tuple_u16_i32 {
    RawMatch_u8_Lambda_600::call_7181(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_d56a(
    __args: *mut RawMatch_u16_Lambda_600,
    __args_2: __Cr_integral_constant_Operand_0_3a810,
    __args_3: __Cr_integral_constant_Operand_1_c9cef,
) -> tuple_u16_i32 {
    RawMatch_u16_Lambda_600::call_2d83(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_a63c(
    __args: *mut RawMatch_u16_Lambda_605,
    __args_2: __Cr_integral_constant_Operand_0_57e32,
    __args_3: __Cr_integral_constant_Operand_1_ed09c,
) -> tuple_u16_u16 {
    RawMatch_u16_Lambda_605::call_ff49(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_6136(
    __args: *mut RawMatch_u8_Lambda_605,
    __args_2: __Cr_integral_constant_Operand_0_57e32,
    __args_3: __Cr_integral_constant_Operand_1_ed09c,
) -> tuple_u16_u16 {
    RawMatch_u8_Lambda_605::call_0533(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_464f(
    __args: *mut RawMatch_u8_Lambda_613,
    __args_2: __Cr_integral_constant_Operand_0_a71af,
    __args_3: __Cr_integral_constant_Operand_1_5ee1c,
) -> tuple_u16_i16 {
    RawMatch_u8_Lambda_613::call_ca47(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_5b3f(
    __args: *mut RawMatch_u16_Lambda_613,
    __args_2: __Cr_integral_constant_Operand_0_a71af,
    __args_3: __Cr_integral_constant_Operand_1_5ee1c,
) -> tuple_u16_i16 {
    RawMatch_u16_Lambda_613::call_1ea9(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_986a(
    __args: *mut RawMatch_u16_Lambda_618,
    __args_2: __Cr_integral_constant_Operand_0_6dd5a,
    __args_3: __Cr_integral_constant_Operand_1_a291a,
) -> tuple_u16_i16 {
    RawMatch_u16_Lambda_618::call_9d77(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_1c29(
    __args: *mut RawMatch_u8_Lambda_618,
    __args_2: __Cr_integral_constant_Operand_0_6dd5a,
    __args_3: __Cr_integral_constant_Operand_1_a291a,
) -> tuple_u16_i16 {
    RawMatch_u8_Lambda_618::call_97dc(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_9dab(
    __args: *mut RawMatch_u8_Lambda_623,
    __args_2: __Cr_integral_constant_Operand_0_0fd61,
) -> tuple_u16 {
    RawMatch_u8_Lambda_623::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_509e(
    __args: *mut RawMatch_u16_Lambda_623,
    __args_2: __Cr_integral_constant_Operand_0_0fd61,
) -> tuple_u16 {
    RawMatch_u16_Lambda_623::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_077a(
    __args: *mut RawMatch_u8_Lambda_628,
    __args_2: __Cr_integral_constant_Operand_0_47f22,
) -> tuple_u16 {
    RawMatch_u8_Lambda_628::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_e0f1(
    __args: *mut RawMatch_u16_Lambda_628,
    __args_2: __Cr_integral_constant_Operand_0_47f22,
) -> tuple_u16 {
    RawMatch_u16_Lambda_628::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_f968(
    __args: *mut RawMatch_u8_Lambda_633,
    __args_2: __Cr_integral_constant_Operand_0_c009e,
) -> tuple_u16 {
    RawMatch_u8_Lambda_633::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_d405(
    __args: *mut RawMatch_u16_Lambda_633,
    __args_2: __Cr_integral_constant_Operand_0_c009e,
) -> tuple_u16 {
    RawMatch_u16_Lambda_633::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_e712(
    __args: *mut RawMatch_u8_Lambda_643,
    __args_2: __Cr_integral_constant_Operand_0_4b42c,
) -> tuple_i16 {
    RawMatch_u8_Lambda_643::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_27f3(
    __args: *mut RawMatch_u16_Lambda_643,
    __args_2: __Cr_integral_constant_Operand_0_4b42c,
) -> tuple_i16 {
    RawMatch_u16_Lambda_643::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_2c15(
    __args: *mut RawMatch_u8_Lambda_657,
    __args_2: __Cr_integral_constant_Operand_0_d2d18,
) -> tuple_u16 {
    RawMatch_u8_Lambda_657::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_b4bf(
    __args: *mut RawMatch_u16_Lambda_657,
    __args_2: __Cr_integral_constant_Operand_0_d2d18,
) -> tuple_u16 {
    RawMatch_u16_Lambda_657::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_0eef(
    __args: *mut RawMatch_u16_Lambda_673,
    __args_2: __Cr_integral_constant_Operand_0_23b62,
) -> tuple_i16 {
    RawMatch_u16_Lambda_673::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_88d6(
    __args: *mut RawMatch_u8_Lambda_673,
    __args_2: __Cr_integral_constant_Operand_0_23b62,
) -> tuple_i16 {
    RawMatch_u8_Lambda_673::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_bf6a(
    __args: *mut RawMatch_u16_Lambda_678,
    __args_2: __Cr_integral_constant_Operand_0_9ed80,
) -> tuple_u32 {
    RawMatch_u16_Lambda_678::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_2288(
    __args: *mut RawMatch_u8_Lambda_678,
    __args_2: __Cr_integral_constant_Operand_0_9ed80,
) -> tuple_u32 {
    RawMatch_u8_Lambda_678::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_42ad(
    __args: *mut RawMatch_u8_Lambda_682,
    __args_2: __Cr_integral_constant_Operand_0_3e3bb,
    __args_3: __Cr_integral_constant_Operand_1_67e68,
) -> tuple_i16_u32 {
    RawMatch_u8_Lambda_682::call_1b43(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_d6ed(
    __args: *mut RawMatch_u16_Lambda_682,
    __args_2: __Cr_integral_constant_Operand_0_3e3bb,
    __args_3: __Cr_integral_constant_Operand_1_67e68,
) -> tuple_i16_u32 {
    RawMatch_u16_Lambda_682::call_4acf(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_f400(
    __args: *mut RawMatch_u16_Lambda_687,
    __args_2: __Cr_integral_constant_Operand_0_5fb1a,
) -> tuple_u32 {
    RawMatch_u16_Lambda_687::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ebe3(
    __args: *mut RawMatch_u8_Lambda_687,
    __args_2: __Cr_integral_constant_Operand_0_5fb1a,
) -> tuple_u32 {
    RawMatch_u8_Lambda_687::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_027a(
    __args: *mut RawMatch_u16_Lambda_696,
    __args_2: __Cr_integral_constant_Operand_0_ea09a,
    __args_3: __Cr_integral_constant_Operand_1_86524,
    __args_4: __Cr_integral_constant_Operand_2_34f1c,
) -> tuple_i16_i32_u32 {
    RawMatch_u16_Lambda_696::call_4f41(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_a3e5(
    __args: *mut RawMatch_u8_Lambda_696,
    __args_2: __Cr_integral_constant_Operand_0_ea09a,
    __args_3: __Cr_integral_constant_Operand_1_86524,
    __args_4: __Cr_integral_constant_Operand_2_34f1c,
) -> tuple_i16_i32_u32 {
    RawMatch_u8_Lambda_696::call_3ddb(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_c71c(
    __args: *mut RawMatch_u16_Lambda_705,
    __args_2: __Cr_integral_constant_Operand_0_cb9df,
) -> tuple_i16 {
    RawMatch_u16_Lambda_705::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_b6f1(
    __args: *mut RawMatch_u8_Lambda_705,
    __args_2: __Cr_integral_constant_Operand_0_cb9df,
) -> tuple_i16 {
    RawMatch_u8_Lambda_705::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_3cda(
    __args: *mut RawMatch_u16_Lambda_711,
    __args_2: __Cr_integral_constant_Operand_0_4c48d,
    __args_3: __Cr_integral_constant_Operand_1_758e2,
    __args_4: __Cr_integral_constant_Operand_2_7f1db,
) -> tuple_i16_i32_u32 {
    RawMatch_u16_Lambda_711::call_5572(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_4d29(
    __args: *mut RawMatch_u8_Lambda_711,
    __args_2: __Cr_integral_constant_Operand_0_4c48d,
    __args_3: __Cr_integral_constant_Operand_1_758e2,
    __args_4: __Cr_integral_constant_Operand_2_7f1db,
) -> tuple_i16_i32_u32 {
    RawMatch_u8_Lambda_711::call_10fd(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_df99(
    __args: *mut RawMatch_u8_Lambda_720,
    __args_2: __Cr_integral_constant_Operand_0_1a8fb,
) -> tuple_i16 {
    RawMatch_u8_Lambda_720::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_536d(
    __args: *mut RawMatch_u16_Lambda_720,
    __args_2: __Cr_integral_constant_Operand_0_1a8fb,
) -> tuple_i16 {
    RawMatch_u16_Lambda_720::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_30c5(
    __args: *mut RawMatch_u16_Lambda_726,
    __args_2: __Cr_integral_constant_Operand_0_fa2a4,
    __args_3: __Cr_integral_constant_Operand_1_ad654,
    __args_4: __Cr_integral_constant_Operand_2_84f80,
) -> tuple_i16_i32_u32 {
    RawMatch_u16_Lambda_726::call_29ff(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_8402(
    __args: *mut RawMatch_u8_Lambda_726,
    __args_2: __Cr_integral_constant_Operand_0_fa2a4,
    __args_3: __Cr_integral_constant_Operand_1_ad654,
    __args_4: __Cr_integral_constant_Operand_2_84f80,
) -> tuple_i16_i32_u32 {
    RawMatch_u8_Lambda_726::call_a7be(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_4912(
    __args: *mut RawMatch_u8_Lambda_736,
    __args_2: __Cr_integral_constant_Operand_0_3fc58,
) -> tuple_i16 {
    RawMatch_u8_Lambda_736::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_b1ff(
    __args: *mut RawMatch_u16_Lambda_736,
    __args_2: __Cr_integral_constant_Operand_0_3fc58,
) -> tuple_i16 {
    RawMatch_u16_Lambda_736::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_b2a6(
    __args: *mut RawMatch_u16_Lambda_743,
    __args_2: __Cr_integral_constant_Operand_0_87995,
    __args_3: __Cr_integral_constant_Operand_1_3d933,
) -> tuple_u32_u32 {
    RawMatch_u16_Lambda_743::call_ddfd(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_71fa(
    __args: *mut RawMatch_u8_Lambda_743,
    __args_2: __Cr_integral_constant_Operand_0_87995,
    __args_3: __Cr_integral_constant_Operand_1_3d933,
) -> tuple_u32_u32 {
    RawMatch_u8_Lambda_743::call_8e40(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_5e11(
    __args: *mut RawMatch_u16_Lambda_751,
    __args_2: __Cr_integral_constant_Operand_0_25fe5,
    __args_3: __Cr_integral_constant_Operand_1_2cf43,
) -> tuple_u16_u32 {
    RawMatch_u16_Lambda_751::call_6edf(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_da32(
    __args: *mut RawMatch_u8_Lambda_751,
    __args_2: __Cr_integral_constant_Operand_0_25fe5,
    __args_3: __Cr_integral_constant_Operand_1_2cf43,
) -> tuple_u16_u32 {
    RawMatch_u8_Lambda_751::call_59d0(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_4be9(
    __args: *mut RawMatch_u16_Lambda_759,
    __args_2: __Cr_integral_constant_Operand_0_f111e,
    __args_3: __Cr_integral_constant_Operand_1_ec36b,
) -> tuple_u32_u32 {
    RawMatch_u16_Lambda_759::call_eb79(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_d093(
    __args: *mut RawMatch_u8_Lambda_759,
    __args_2: __Cr_integral_constant_Operand_0_f111e,
    __args_3: __Cr_integral_constant_Operand_1_ec36b,
) -> tuple_u32_u32 {
    RawMatch_u8_Lambda_759::call_4096(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_15f2(
    __args: *mut RawMatch_u8_Lambda_767,
    __args_2: __Cr_integral_constant_Operand_0_419ab,
    __args_3: __Cr_integral_constant_Operand_1_4050f,
) -> tuple_u16_u32 {
    RawMatch_u8_Lambda_767::call_6854(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_5934(
    __args: *mut RawMatch_u16_Lambda_767,
    __args_2: __Cr_integral_constant_Operand_0_419ab,
    __args_3: __Cr_integral_constant_Operand_1_4050f,
) -> tuple_u16_u32 {
    RawMatch_u16_Lambda_767::call_921d(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_c140(
    __args: *mut RawMatch_u8_Lambda_775,
    __args_2: __Cr_integral_constant_Operand_0_e618b,
    __args_3: __Cr_integral_constant_Operand_1_f44d1,
    __args_4: __Cr_integral_constant_Operand_2_3c1fb,
) -> tuple_u32_u32_u32 {
    RawMatch_u8_Lambda_775::call_a52c(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_1ea8(
    __args: *mut RawMatch_u16_Lambda_775,
    __args_2: __Cr_integral_constant_Operand_0_e618b,
    __args_3: __Cr_integral_constant_Operand_1_f44d1,
    __args_4: __Cr_integral_constant_Operand_2_3c1fb,
) -> tuple_u32_u32_u32 {
    RawMatch_u16_Lambda_775::call_fcdd(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_3005(
    __args: *mut RawMatch_u16_Lambda_783,
    __args_2: __Cr_integral_constant_Operand_0_62aba,
    __args_3: __Cr_integral_constant_Operand_1_75611,
    __args_4: __Cr_integral_constant_Operand_2_0dd4e,
) -> tuple_u16_u32_u32 {
    RawMatch_u16_Lambda_783::call_1f10(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_9397(
    __args: *mut RawMatch_u8_Lambda_783,
    __args_2: __Cr_integral_constant_Operand_0_62aba,
    __args_3: __Cr_integral_constant_Operand_1_75611,
    __args_4: __Cr_integral_constant_Operand_2_0dd4e,
) -> tuple_u16_u32_u32 {
    RawMatch_u8_Lambda_783::call_51aa(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_5cf2(
    __args: *mut RawMatch_u8_Lambda_791,
    __args_2: __Cr_integral_constant_Operand_0_e142f,
    __args_3: __Cr_integral_constant_Operand_1_6c66f,
    __args_4: __Cr_integral_constant_Operand_2_a857b,
) -> tuple_u32_u32_u32 {
    RawMatch_u8_Lambda_791::call_30a3(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_6e26(
    __args: *mut RawMatch_u16_Lambda_791,
    __args_2: __Cr_integral_constant_Operand_0_e142f,
    __args_3: __Cr_integral_constant_Operand_1_6c66f,
    __args_4: __Cr_integral_constant_Operand_2_a857b,
) -> tuple_u32_u32_u32 {
    RawMatch_u16_Lambda_791::call_0787(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_dbf3(
    __args: *mut RawMatch_u8_Lambda_799,
    __args_2: __Cr_integral_constant_Operand_0_e04f6,
    __args_3: __Cr_integral_constant_Operand_1_e2104,
    __args_4: __Cr_integral_constant_Operand_2_626f3,
) -> tuple_u16_u32_u32 {
    RawMatch_u8_Lambda_799::call_fe1a(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_91de(
    __args: *mut RawMatch_u16_Lambda_799,
    __args_2: __Cr_integral_constant_Operand_0_e04f6,
    __args_3: __Cr_integral_constant_Operand_1_e2104,
    __args_4: __Cr_integral_constant_Operand_2_626f3,
) -> tuple_u16_u32_u32 {
    RawMatch_u16_Lambda_799::call_cf9c(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_b678(
    __args: *mut RawMatch_u8_Lambda_807,
    __args_2: __Cr_integral_constant_Operand_0_5054b,
    __args_3: __Cr_integral_constant_Operand_1_78841,
    __args_4: __Cr_integral_constant_Operand_2_003ec,
    __args_5: __Cr_integral_constant_Operand_3_1877b,
) -> tuple_u16_u16_u16_u32 {
    RawMatch_u8_Lambda_807::call_4f45(__args, __args_2, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __invoke_Lambda_1b23(
    __args: *mut RawMatch_u16_Lambda_807,
    __args_2: __Cr_integral_constant_Operand_0_5054b,
    __args_3: __Cr_integral_constant_Operand_1_78841,
    __args_4: __Cr_integral_constant_Operand_2_003ec,
    __args_5: __Cr_integral_constant_Operand_3_1877b,
) -> tuple_u16_u16_u16_u32 {
    RawMatch_u16_Lambda_807::call_d8fe(__args, __args_2, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __invoke_Lambda_a84e(
    __args: *mut RawMatch_u16_Lambda_816,
    __args_2: __Cr_integral_constant_Operand_0_073ae,
    __args_3: __Cr_integral_constant_Operand_1_1d35c,
    __args_4: __Cr_integral_constant_Operand_2_ba331,
) -> tuple_u16_u16_u32 {
    RawMatch_u16_Lambda_816::call_18ac(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_77f6(
    __args: *mut RawMatch_u8_Lambda_816,
    __args_2: __Cr_integral_constant_Operand_0_073ae,
    __args_3: __Cr_integral_constant_Operand_1_1d35c,
    __args_4: __Cr_integral_constant_Operand_2_ba331,
) -> tuple_u16_u16_u32 {
    RawMatch_u8_Lambda_816::call_4aa7(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_b859(
    __args: *mut RawMatch_u8_Lambda_824,
    __args_2: __Cr_integral_constant_Operand_0_3f4e1,
    __args_3: __Cr_integral_constant_Operand_1_96421,
    __args_4: __Cr_integral_constant_Operand_2_4daa1,
) -> tuple_u16_u16_u32 {
    RawMatch_u8_Lambda_824::call_dd1e(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_2724(
    __args: *mut RawMatch_u16_Lambda_824,
    __args_2: __Cr_integral_constant_Operand_0_3f4e1,
    __args_3: __Cr_integral_constant_Operand_1_96421,
    __args_4: __Cr_integral_constant_Operand_2_4daa1,
) -> tuple_u16_u16_u32 {
    RawMatch_u16_Lambda_824::call_990e(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_470b(
    __args: *mut RawMatch_u16_Lambda_832,
    __args_2: __Cr_integral_constant_Operand_0_6adcc,
    __args_3: __Cr_integral_constant_Operand_1_f4ee0,
) -> tuple_u32_const_u8_ptr {
    RawMatch_u16_Lambda_832::call_bc07(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_15aa(
    __args: *mut RawMatch_u8_Lambda_832,
    __args_2: __Cr_integral_constant_Operand_0_6adcc,
    __args_3: __Cr_integral_constant_Operand_1_f4ee0,
) -> tuple_u32_const_u8_ptr {
    RawMatch_u8_Lambda_832::call_51eb(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_33c7(
    __args: *mut RawMatch_u16_Lambda_840,
    __args_2: __Cr_integral_constant_Operand_0_48856,
    __args_3: __Cr_integral_constant_Operand_1_479cc,
) -> tuple_u16_u32 {
    RawMatch_u16_Lambda_840::call_10ce(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_1921(
    __args: *mut RawMatch_u8_Lambda_840,
    __args_2: __Cr_integral_constant_Operand_0_48856,
    __args_3: __Cr_integral_constant_Operand_1_479cc,
) -> tuple_u16_u32 {
    RawMatch_u8_Lambda_840::call_65be(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_8b88(
    __args: *mut RawMatch_u8_Lambda_848,
    __args_2: __Cr_integral_constant_Operand_0_93b07,
    __args_3: __Cr_integral_constant_Operand_1_84dd7,
) -> tuple_u16_u32 {
    RawMatch_u8_Lambda_848::call_d20b(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_f9e7(
    __args: *mut RawMatch_u16_Lambda_848,
    __args_2: __Cr_integral_constant_Operand_0_93b07,
    __args_3: __Cr_integral_constant_Operand_1_84dd7,
) -> tuple_u16_u32 {
    RawMatch_u16_Lambda_848::call_305a(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_4910(
    __args: *mut RawMatch_u16_Lambda_856,
    __args_2: __Cr_integral_constant_Operand_0_e2c40,
    __args_3: __Cr_integral_constant_Operand_1_9a2f8,
    __args_4: __Cr_integral_constant_Operand_2_b90f2,
) -> tuple_u16_i32_u32 {
    RawMatch_u16_Lambda_856::call_837c(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_6047(
    __args: *mut RawMatch_u8_Lambda_856,
    __args_2: __Cr_integral_constant_Operand_0_e2c40,
    __args_3: __Cr_integral_constant_Operand_1_9a2f8,
    __args_4: __Cr_integral_constant_Operand_2_b90f2,
) -> tuple_u16_i32_u32 {
    RawMatch_u8_Lambda_856::call_7f52(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_9201(
    __args: *mut RawMatch_u16_Lambda_864,
    __args_2: __Cr_integral_constant_Operand_0_82928,
    __args_3: __Cr_integral_constant_Operand_1_c6201,
    __args_4: __Cr_integral_constant_Operand_2_3408f,
) -> tuple_u16_i32_u32 {
    RawMatch_u16_Lambda_864::call_8597(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_7ded(
    __args: *mut RawMatch_u8_Lambda_864,
    __args_2: __Cr_integral_constant_Operand_0_82928,
    __args_3: __Cr_integral_constant_Operand_1_c6201,
    __args_4: __Cr_integral_constant_Operand_2_3408f,
) -> tuple_u16_i32_u32 {
    RawMatch_u8_Lambda_864::call_cad7(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_Lambda_3ce6(
    __args: *mut RawMatch_u16_Lambda_872,
    __args_2: __Cr_integral_constant_Operand_0_6da46,
    __args_3: __Cr_integral_constant_Operand_1_cbb11,
) -> tuple_u16_u32 {
    RawMatch_u16_Lambda_872::call_892d(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_67cf(
    __args: *mut RawMatch_u8_Lambda_872,
    __args_2: __Cr_integral_constant_Operand_0_6da46,
    __args_3: __Cr_integral_constant_Operand_1_cbb11,
) -> tuple_u16_u32 {
    RawMatch_u8_Lambda_872::call_1263(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_0a52(
    __args: *mut RawMatch_u8_Lambda_880,
    __args_2: __Cr_integral_constant_Operand_0_e8e77,
    __args_3: __Cr_integral_constant_Operand_1_a8ae3,
) -> tuple_u16_u32 {
    RawMatch_u8_Lambda_880::call_ab1d(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_9b3c(
    __args: *mut RawMatch_u16_Lambda_880,
    __args_2: __Cr_integral_constant_Operand_0_e8e77,
    __args_3: __Cr_integral_constant_Operand_1_a8ae3,
) -> tuple_u16_u32 {
    RawMatch_u16_Lambda_880::call_79a8(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_39cb(
    __args: *mut RawMatch_u8_Lambda_894,
    __args_2: __Cr_integral_constant_Operand_0_d4803,
    __args_3: __Cr_integral_constant_Operand_1_2595e,
) -> tuple_u16_u32 {
    RawMatch_u8_Lambda_894::call_1e77(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_9b36(
    __args: *mut RawMatch_u16_Lambda_894,
    __args_2: __Cr_integral_constant_Operand_0_d4803,
    __args_3: __Cr_integral_constant_Operand_1_2595e,
) -> tuple_u16_u32 {
    RawMatch_u16_Lambda_894::call_7e12(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_0f40(
    __args: *mut RawMatch_u8_Lambda_908,
    __args_2: __Cr_integral_constant_Operand_0_8dd96,
    __args_3: __Cr_integral_constant_Operand_1_69609,
) -> tuple_u16_u32 {
    RawMatch_u8_Lambda_908::call_1171(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_4df1(
    __args: *mut RawMatch_u16_Lambda_908,
    __args_2: __Cr_integral_constant_Operand_0_8dd96,
    __args_3: __Cr_integral_constant_Operand_1_69609,
) -> tuple_u16_u32 {
    RawMatch_u16_Lambda_908::call_aef3(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_8205(
    __args: *mut RawMatch_u8_Lambda_922,
    __args_2: __Cr_integral_constant_Operand_0_4a1bf,
    __args_3: __Cr_integral_constant_Operand_1_2831b,
) -> tuple_u16_u32 {
    RawMatch_u8_Lambda_922::call_50b0(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_307e(
    __args: *mut RawMatch_u16_Lambda_922,
    __args_2: __Cr_integral_constant_Operand_0_4a1bf,
    __args_3: __Cr_integral_constant_Operand_1_2831b,
) -> tuple_u16_u32 {
    RawMatch_u16_Lambda_922::call_ea2c(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_8159(
    __args: *mut RawMatch_u16_Lambda_937,
    __args_2: __Cr_integral_constant_Operand_0_bfeeb,
    __args_3: __Cr_integral_constant_Operand_1_94f19,
) -> tuple_u16_u32 {
    RawMatch_u16_Lambda_937::call_b021(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_444f(
    __args: *mut RawMatch_u8_Lambda_937,
    __args_2: __Cr_integral_constant_Operand_0_bfeeb,
    __args_3: __Cr_integral_constant_Operand_1_94f19,
) -> tuple_u16_u32 {
    RawMatch_u8_Lambda_937::call_a386(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_e93e(
    __args: *mut RawMatch_u8_Lambda_952,
    __args_2: __Cr_integral_constant_Operand_0_f49ce,
    __args_3: __Cr_integral_constant_Operand_1_418fa,
) -> tuple_u16_u32 {
    RawMatch_u8_Lambda_952::call_0302(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_4b37(
    __args: *mut RawMatch_u16_Lambda_952,
    __args_2: __Cr_integral_constant_Operand_0_f49ce,
    __args_3: __Cr_integral_constant_Operand_1_418fa,
) -> tuple_u16_u32 {
    RawMatch_u16_Lambda_952::call_0139(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_149f(
    __args: *mut RawMatch_u16_Lambda_967,
    __args_2: __Cr_integral_constant_Operand_0_56ad1,
    __args_3: __Cr_integral_constant_Operand_1_77354,
) -> tuple_i16_u32 {
    RawMatch_u16_Lambda_967::call_a00a(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_d6ae(
    __args: *mut RawMatch_u8_Lambda_967,
    __args_2: __Cr_integral_constant_Operand_0_56ad1,
    __args_3: __Cr_integral_constant_Operand_1_77354,
) -> tuple_i16_u32 {
    RawMatch_u8_Lambda_967::call_6912(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_be09(
    __args: *mut RawMatch_u8_Lambda_975,
    __args_2: __Cr_integral_constant_Operand_0_3236e,
    __args_3: __Cr_integral_constant_Operand_1_034f9,
) -> tuple_i16_u32 {
    RawMatch_u8_Lambda_975::call_7b92(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_1ee6(
    __args: *mut RawMatch_u16_Lambda_975,
    __args_2: __Cr_integral_constant_Operand_0_3236e,
    __args_3: __Cr_integral_constant_Operand_1_034f9,
) -> tuple_i16_u32 {
    RawMatch_u16_Lambda_975::call_5689(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_3a5a(
    __args: *mut RawMatch_u8_Lambda_983,
    __args_2: __Cr_integral_constant_Operand_0_6db59,
) -> tuple_i16 {
    RawMatch_u8_Lambda_983::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_1313(
    __args: *mut RawMatch_u16_Lambda_983,
    __args_2: __Cr_integral_constant_Operand_0_6db59,
) -> tuple_i16 {
    RawMatch_u16_Lambda_983::call_integral_constant_Operand_0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_a887(
    __args: *mut RawMatch_u16_Lambda_991,
    __args_2: __Cr_integral_constant_Operand_0_7ad3d,
    __args_3: __Cr_integral_constant_Operand_1_d7452,
) -> tuple_i16_u32 {
    RawMatch_u16_Lambda_991::call_b488(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_8bdd(
    __args: *mut RawMatch_u8_Lambda_991,
    __args_2: __Cr_integral_constant_Operand_0_7ad3d,
    __args_3: __Cr_integral_constant_Operand_1_d7452,
) -> tuple_i16_u32 {
    RawMatch_u8_Lambda_991::call_5bdb(__args, __args_2, __args_3)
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
pub unsafe fn __invoke_Lambda_ref_8198(
    __args: *mut WasmDecoder_FullValidationTag_ctor_Lambda,
    __args_2: pair_u32_u32,
    __args_3: pair_u32_i32,
) -> bool {
    WasmDecoder_FullValidationTag_ctor_Lambda::call(__args, __args_2, pair_u32_u32::new_u32_i32_0(__args_3))
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_1158(
    __args: *mut WasmDecoder_NoValidationTag_ctor_Lambda,
    __args_2: pair_u32_u32,
    __args_3: pair_u32_i32,
) -> bool {
    WasmDecoder_NoValidationTag_ctor_Lambda::call(__args, __args_2, pair_u32_u32::new_u32_i32_0(__args_3))
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_7f50(
    __args: *mut WasmDecoder_FullValidationTag_1_ctor_Lambda,
    __args_2: pair_u32_u32,
    __args_3: pair_u32_i32,
) -> bool {
    WasmDecoder_FullValidationTag_1_ctor_Lambda::call(__args, __args_2, pair_u32_u32::new_u32_i32_0(__args_3))
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_CatchCase_ref_Lambda_ref_CatchCase_ref_88_b855f(
    __args: *mut WasmFullDecoder_NoValidationTag_LiftoffCompiler_HasCatchAll_Lambda,
    __args_2: *mut CatchCase,
) -> bool {
    WasmFullDecoder_NoValidationTag_LiftoffCompiler_HasCatchAll_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_CatchCase_ref_Lambda_ref_CatchCase_ref_88_7a48b(
    __args: *mut WasmFullDecoder_NoValidationTag_cbac_HasCatchAll_Lambda,
    __args_2: *mut CatchCase,
) -> bool {
    WasmFullDecoder_NoValidationTag_cbac_HasCatchAll_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_CatchCase_ref_Lambda_ref_CatchCase_ref_88_f7383(
    __args: *mut WasmFullDecoder_FullValidationTag_EmptyInterface_HasCatchAll_Lambda,
    __args_2: *mut CatchCase,
) -> bool {
    WasmFullDecoder_FullValidationTag_EmptyInterface_HasCatchAll_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_CatchCase_ref_Lambda_ref_CatchCase_ref_88_2a9a2(
    __args: *mut WasmFullDecoder_NoValidationTag_6328_HasCatchAll_Lambda,
    __args_2: *mut CatchCase,
) -> bool {
    WasmFullDecoder_NoValidationTag_6328_HasCatchAll_Lambda::call(__args, __args_2)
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
pub unsafe fn __invoke_Lambda_ref_8867(
    __args: *mut ModuleDecoderImpl_DecodeExportSection_Lambda,
    __args_2: WasmExport,
    __args_3: WasmExport,
) -> bool {
    ModuleDecoderImpl_DecodeExportSection_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_4e8f(
    __args: *mut ModuleDecoderImpl_DecodeExportSection_Lambda,
    __args_2: WasmExport,
    __args_3: WasmExport,
) -> bool {
    ModuleDecoderImpl_DecodeExportSection_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_174d5(
    __args: *mut TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5818,
) -> V_Word32 {
    TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5818::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_683f7(
    __args: *mut TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5837,
) -> V_Word32 {
    TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5837::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_f0a7f(
    __args: *mut TurboshaftGraphBuildingInterface_ArrayFillImpl_Lambda,
) -> V_Word32 {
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
pub unsafe fn __Cr___invoke_Lambda_ref_Isolate_ptr_ref_Lambda_ref_Isolate_ptr_ref_88_a2e1e(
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
    __args_2: shared_ptr_NativeModule,
) {
    WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_4c16(
    __args: *mut WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda,
    __args_2: shared_ptr_NativeModule,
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
    ZoneList_Tree_ptr_StableSort_fn_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_e93e(
    __args: *mut ZoneList_Tree_ptr_StableSort_Lambda_Lambda,
    __args_2: *mut *mut Tree,
    __args_3: *const *mut Tree,
) -> bool {
    ZoneList_Tree_ptr_StableSort_Lambda_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_29b3(
    __args: *mut ZoneList_Tree_ptr_StableSort_fn_Lambda,
    __args_2: *const *mut Tree,
    __args_3: *mut *mut Tree,
) -> bool {
    ZoneList_Tree_ptr_StableSort_fn_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_59be(
    __args: *mut ZoneList_Tree_ptr_StableSort_Lambda_Lambda,
    __args_2: *const *mut Tree,
    __args_3: *mut *mut Tree,
) -> bool {
    ZoneList_Tree_ptr_StableSort_Lambda_Lambda::call(__args, __args_2, __args_3)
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
pub unsafe fn __invoke_Lambda_ref_ffea(
    __args: *mut FindByFirst_span_const_u8_Lambda,
    __args_2: *const pair_span_const_u8_span_const_u8,
    __args_3: span_const_u8,
) -> bool {
    FindByFirst_span_const_u8_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_2531(
    __args: *mut v8_crdtp_FindByFirst_member_Lambda_34_dc7f0,
    __args_2: *const __Cr_pair_span_const_u8_member_5423f,
    __args_3: span_const_u8,
) -> bool {
    v8_crdtp_FindByFirst_member_Lambda_34_dc7f0::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_e06d(
    __args: *mut v8_crdtp_FindByFirst_member_Lambda_34_de916,
    __args_2: *const __Cr_pair_span_const_u8_member_1a949,
    __args_3: span_const_u8,
) -> bool {
    v8_crdtp_FindByFirst_member_Lambda_34_de916::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_81d6(
    __args: *mut v8_crdtp_FindByFirst_member_Lambda_34_dbfbf,
    __args_2: *const __Cr_pair_span_const_u8_member_f376f,
    __args_3: span_const_u8,
) -> bool {
    v8_crdtp_FindByFirst_member_Lambda_34_dbfbf::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_c485(
    __args: *mut v8_crdtp_FindByFirst_member_Lambda_34_59b5d,
    __args_2: *const __Cr_pair_span_const_u8_member_220ec,
    __args_3: span_const_u8,
) -> bool {
    v8_crdtp_FindByFirst_member_Lambda_34_59b5d::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_679d(
    __args: *mut v8_crdtp_FindByFirst_member_Lambda_34_73dee,
    __args_2: *const __Cr_pair_span_const_u8_member_1bc98,
    __args_3: span_const_u8,
) -> bool {
    v8_crdtp_FindByFirst_member_Lambda_34_73dee::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_f23f(
    __args: *mut v8_crdtp_FindByFirst_member_Lambda_34_9708d,
    __args_2: *const __Cr_pair_span_const_u8_member_022b3,
    __args_3: span_const_u8,
) -> bool {
    v8_crdtp_FindByFirst_member_Lambda_34_9708d::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_f67a(
    __args: *mut FindByFirst_DomainDispatcher_Lambda,
    __args_2: *const pair_span_const_u8_f2cd,
    __args_3: span_const_u8,
) -> bool {
    FindByFirst_DomainDispatcher_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_18b21(
    __args: *mut JSONEncoder_vector_u8_HandleString8_Lambda,
    __args_2: u8,
) -> bool {
    JSONEncoder_vector_u8_HandleString8_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_cf0d0(
    __args: *mut JSONEncoder_string_HandleString8_Lambda,
    __args_2: u8,
) -> bool {
    JSONEncoder_string_HandleString8_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_8d13(
    __args: *mut DeserializerDescriptor_DeserializeField_Lambda,
    __args_2: *const DeserializerDescriptor_Field,
    __args_3: span_const_i8,
) -> bool {
    DeserializerDescriptor_DeserializeField_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_bool_ref_Lambda_ref_bool_ref_88_2a292(
    __args: *mut __all_of_const_bool_ptr_cca4_Lambda,
    __args_2: bool,
) -> bool {
    __all_of_const_bool_ptr_cca4_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_1778b(
    __args: *mut __all_of_590e_Lambda,
    __args_2: u8,
) -> bool {
    __all_of_590e_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_39f37(
    __args: *mut __all_of_7852_Lambda,
    __args_2: u8,
) -> bool {
    __all_of_7852_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_8122a(
    __args: *mut __all_of_const_u8_ptr_35f3_Lambda,
    __args_2: u8,
) -> bool {
    __all_of_const_u8_ptr_35f3_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_f5fd4(
    __args: *mut __all_of_d50d_Lambda,
    __args_2: u8,
) -> bool {
    __all_of_d50d_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_5f606(
    __args: *mut __all_of_const_u8_ptr_54e0_Lambda,
    __args_2: u8,
) -> bool {
    __all_of_const_u8_ptr_54e0_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_e7abe(
    __args: *mut __all_of_6fb8_Lambda,
    __args_2: u32,
) -> bool {
    __all_of_6fb8_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_usize_ref_Lambda_ref_usize_ref_88_899cb(
    __args: *mut __all_of_const_usize_ptr_c07f_Lambda,
    __args_2: usize,
) -> bool {
    __all_of_const_usize_ptr_c07f_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_a593(__args: *mut __all_of_3e0a_Lambda, __args_2: ContextWorklistPair) -> bool {
    __all_of_3e0a_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_eb299(
    __args: *mut __all_of_4947_Lambda,
    __args_2: ElementsKind,
) -> bool {
    __all_of_4947_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_cec28(
    __args: *mut __all_of_e240_Lambda,
    __args_2: ElementsKind,
) -> bool {
    __all_of_e240_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ElementsKind_ref_Lambda_ref_ElementsKind_ref_88_46e71(
    __args: *mut __all_of_0409_Lambda,
    __args_2: ElementsKind,
) -> bool {
    __all_of_0409_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_54016(
    __args: *mut __all_of_818a_Lambda,
    __args_2: OpIndex,
) -> bool {
    __all_of_818a_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_77230(
    __args: *mut __all_of_f0c7_Lambda,
    __args_2: OpIndex,
) -> bool {
    __all_of_f0c7_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_dab12(
    __args: *mut __all_of_98ab_Lambda,
    __args_2: OpIndex,
) -> bool {
    __all_of_98ab_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_55779(
    __args: *mut __all_of_6cd4_Lambda,
    __args_2: OpIndex,
) -> bool {
    __all_of_6cd4_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_58f40(
    __args: *mut __all_of_4a0b_Lambda,
    __args_2: OpIndex,
) -> bool {
    __all_of_4a0b_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_5d015(
    __args: *mut __all_of_118d_Lambda,
    __args_2: OpIndex,
) -> bool {
    __all_of_118d_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_3d1c1(
    __args: *mut __all_of_0b78_Lambda,
    __args_2: OpIndex,
) -> bool {
    __all_of_0b78_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_a045f(
    __args: *mut __all_of_c18d_Lambda,
    __args_2: OpIndex,
) -> bool {
    __all_of_c18d_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_307d3(
    __args: *mut __all_of_6e47_Lambda,
    __args_2: OpIndex,
) -> bool {
    __all_of_6e47_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_4dbec(
    __args: *mut __all_of_2680_Lambda,
    __args_2: OpIndex,
) -> bool {
    __all_of_2680_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_3459f(
    __args: *mut __all_of_b3ae_Lambda,
    __args_2: OpIndex,
) -> bool {
    __all_of_b3ae_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_feb16(
    __args: *mut __all_of_58c5_Lambda,
    __args_2: OpIndex,
) -> bool {
    __all_of_58c5_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_a309d(
    __args: *mut __all_of_348a_Lambda,
    __args_2: OpIndex,
) -> bool {
    __all_of_348a_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_d2c68(
    __args: *mut __all_of_3ba2_Lambda,
    __args_2: OpIndex,
) -> bool {
    __all_of_3ba2_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_b1334(
    __args: *mut __all_of_8dff_Lambda,
    __args_2: ValueType,
) -> bool {
    __all_of_8dff_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_33cd5(
    __args: *mut __all_of_7bf2_Lambda,
    __args_2: ValueType,
) -> bool {
    __all_of_7bf2_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ValueType_ref_Lambda_ref_ValueType_ref_88_0d37a(
    __args: *mut __all_of_0405_Lambda,
    __args_2: ValueType,
) -> bool {
    __all_of_0405_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Entry_ptr_ref_Lambda_ref_Entry_ptr_ref_88_f61b3(
    __args: *mut __all_of_e494_Lambda,
    __args_2: *mut FreeList_Entry,
) -> bool {
    __all_of_e494_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_a49aa(
    __args: *mut __all_of_7e2e_Lambda,
    __args_2: u8,
) -> bool {
    __all_of_7e2e_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_3c6e4(
    __args: *mut __all_of_u32_ptr_u32_ptr_81b5_Lambda,
    __args_2: u32,
) -> bool {
    __all_of_u32_ptr_u32_ptr_81b5_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_aa11c(
    __args: *mut __all_of_u32_ptr_u32_ptr_1c1a_Lambda,
    __args_2: u32,
) -> bool {
    __all_of_u32_ptr_u32_ptr_1c1a_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_9cd50(
    __args: *mut __all_of_u32_ptr_u32_ptr_8956_Lambda,
    __args_2: u32,
) -> bool {
    __all_of_u32_ptr_u32_ptr_8956_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_usize_ref_Lambda_ref_usize_ref_88_2a0e0(
    __args: *mut __all_of_usize_ptr_a582_Lambda,
    __args_2: usize,
) -> bool {
    __all_of_usize_ptr_a582_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_5e03e(
    __args: *mut __all_of_const_iterator_45c4_Lambda,
    __args_2: MapRef,
) -> bool {
    __all_of_const_iterator_45c4_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_3b804(
    __args: *mut __all_of_const_iterator_4895_Lambda,
    __args_2: MapRef,
) -> bool {
    __all_of_const_iterator_4895_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_cfccd(
    __args: *mut __all_of_const_iterator_5170_Lambda,
    __args_2: MapRef,
) -> bool {
    __all_of_const_iterator_5170_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_9fedd(
    __args: *mut __all_of_const_iterator_5bc8_Lambda,
    __args_2: MapRef,
) -> bool {
    __all_of_const_iterator_5bc8_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_5bbf3(
    __args: *mut __all_of_const_iterator_afa3_Lambda,
    __args_2: MapRef,
) -> bool {
    __all_of_const_iterator_afa3_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_b77ce(
    __args: *mut __all_of_const_iterator_467f_Lambda,
    __args_2: MapRef,
) -> bool {
    __all_of_const_iterator_467f_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_d55ac(
    __args: *mut __all_of_const_iterator_2549_Lambda,
    __args_2: MapRef,
) -> bool {
    __all_of_const_iterator_2549_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_fec6b(
    __args: *mut __all_of_const_iterator_b186_Lambda,
    __args_2: MapRef,
) -> bool {
    __all_of_const_iterator_b186_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_88_dae6f(
    __args: *mut __all_of_const_iterator_0c21_Lambda,
    __args_2: *mut Node,
) -> bool {
    __all_of_const_iterator_0c21_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_fda9e(
    __args: *mut __find_generic_const_u16_ptr_f076_Lambda,
    __args_2: u16,
) -> bool {
    __find_generic_const_u16_ptr_f076_Lambda::call_u16_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_156e(
    __args: *mut __find_generic_8d26_Lambda,
    __args_2: *const HeapObjectHeader,
) -> bool {
    __find_generic_8d26_Lambda::call_HeapObjectHeader_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u8_ref_Lambda_ref_u8_ref_88_8bbb5(
    __args: *mut __find_generic_const_u8_ptr_2342_Lambda,
    __args_2: u8,
) -> bool {
    __find_generic_const_u8_ptr_2342_Lambda::call_u8_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_usize_ref_Lambda_ref_usize_ref_88_eea70(
    __args: *mut __find_generic_const_usize_ptr_6fe7_Lambda,
    __args_2: usize,
) -> bool {
    __find_generic_const_usize_ptr_6fe7_Lambda::call_usize_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_u16_ref_Lambda_ref_u16_ref_88_c3f85(
    __args: *mut __find_generic_const_u16_ptr_0182_Lambda,
    __args_2: u16,
) -> bool {
    __find_generic_const_u16_ptr_0182_Lambda::call_u16_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_0f81(__args: *mut __find_generic_8d5b_Lambda, __args_2: ExternalPointerTag) -> bool {
    __find_generic_8d5b_Lambda::call_ExternalPointerTag_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_ref_Lambda_ref_MapRef_ref_88_923f9(
    __args: *mut __find_generic_const_MapRef_ptr_874b_Lambda,
    __args_2: MapRef,
) -> bool {
    __find_generic_const_MapRef_ptr_874b_Lambda::call_MapRef_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_OpIndex_ref_Lambda_ref_OpIndex_ref_88_9ff7b(
    __args: *mut __find_generic_0c27_Lambda,
    __args_2: OpIndex,
) -> bool {
    __find_generic_0c27_Lambda::call_OpIndex_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_BasicBlock_ptr_ref_Lambda_ref_BasicBlock_ptr_ref_88_a7619(
    __args: *mut __find_generic_51b7_Lambda,
    __args_2: *const BasicBlock,
) -> bool {
    __find_generic_51b7_Lambda::call_BasicBlock_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_BasePage_ptr_ref_Lambda_ref_BasePage_ptr_ref_88_d4c5d(
    __args: *mut __find_generic_1052_Lambda,
    __args_2: *mut BasePage,
) -> bool {
    __find_generic_1052_Lambda::call_BasePage_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_HeapBase_ptr_ref(
    __args: *mut __find_generic_HeapBase_ptr_ptr_c2a6_Lambda,
    __args_2: *mut HeapBase,
) -> bool {
    __find_generic_HeapBase_ptr_ptr_c2a6_Lambda::call_HeapBase_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_MoveListener_ptr_ref(
    __args: *mut __find_generic_fd94_Lambda,
    __args_2: *mut MoveListener,
) -> bool {
    __find_generic_fd94_Lambda::call_MoveListener_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_f180(
    __args: *mut __find_generic_c35c_Lambda,
    __args_2: *mut StatsCollector_AllocationObserver,
) -> bool {
    __find_generic_c35c_Lambda::call_AllocationObserver_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_f1ec(
    __args: *mut __find_generic_b779_Lambda,
    __args_2: *mut StatsCollector_AllocationObserver,
) -> bool {
    __find_generic_b779_Lambda::call_AllocationObserver_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_9604(
    __args: *mut __find_generic_4c90_Lambda,
    __args_2: *mut Sweeper_SweepingOnMutatorThreadObserver,
) -> bool {
    __find_generic_4c90_Lambda::call_bd8f(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_5ac0(
    __args: *mut __find_generic_288f_Lambda,
    __args_2: *mut pair_String16_5977,
) -> bool {
    __find_generic_288f_Lambda::call_ae1a(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_pair_fn_void_ptr_ref_Lambda_ref_pair_fn_void_ptr_ref_88_b2175(
    __args: *mut __find_generic_0f90_Lambda,
    __args_2: __Cr_pair_fn_void_ptr_b2c61,
) -> bool {
    __find_generic_0f90_Lambda::call_pair_fn_void_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_pair_fn_void_ptr_ref_Lambda_ref_pair_fn_void_ptr_ref_88_d6b6d(
    __args: *mut __find_generic_dc94_Lambda,
    __args_2: __Cr_pair_fn_void_ptr_77475,
) -> bool {
    __find_generic_dc94_Lambda::call_pair_fn_void_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_cee3(
    __args: *mut __find_generic_715b_Lambda,
    __args_2: __Cr_shared_ptr_BackingStore_908c5,
) -> bool {
    __find_generic_715b_Lambda::call_shared_ptr_BackingStore_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_string_ref(
    __args: *mut __find_generic_string_ptr_acbf_Lambda,
    __args_2: *mut string,
) -> bool {
    __find_generic_string_ptr_acbf_Lambda::call_string_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_usize_ref_Lambda_ref_usize_ref_88_ffa9c(
    __args: *mut __find_generic_usize_ptr_9c99_Lambda,
    __args_2: usize,
) -> bool {
    __find_generic_usize_ptr_9c99_Lambda::call_usize_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_a27c(
    __args: *mut __find_generic_18d6_Lambda,
    __args_2: *mut GCRootsProvider,
) -> bool {
    __find_generic_18d6_Lambda::call_GCRootsProvider_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_f8fd(
    __args: *mut __find_generic_a597_Lambda,
    __args_2: *mut HeapObjectAllocationTracker,
) -> bool {
    __find_generic_a597_Lambda::call_4272(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Isolate_ptr_ref_Lambda_ref_Isolate_ptr_ref_88_1d212(
    __args: *mut __find_generic_Isolate_ptr_ptr_9993_Lambda,
    __args_2: *mut Isolate,
) -> bool {
    __find_generic_Isolate_ptr_ptr_9993_Lambda::call_Isolate_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_Job_ptr_ref(
    __args: *mut __find_generic_Job_ptr_ptr_aa6a_Lambda,
    __args_2: *mut LazyCompileDispatcher_Job,
) -> bool {
    __find_generic_Job_ptr_ptr_aa6a_Lambda::call_Job_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_6e9b(
    __args: *mut __find_generic_8c16_Lambda,
    __args_2: *mut LogEventListener,
) -> bool {
    __find_generic_8c16_Lambda::call_LogEventListener_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_MutablePage_ptr_ref(
    __args: *mut __find_generic_7cd6_Lambda,
    __args_2: *mut MutablePage,
) -> bool {
    __find_generic_7cd6_Lambda::call_MutablePage_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_NormalPage_ptr_ref(
    __args: *mut __find_generic_4597_Lambda,
    __args_2: *mut NormalPage,
) -> bool {
    __find_generic_4597_Lambda::call_NormalPage_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_Zone_ptr_ref(
    __args: *mut __find_generic_Zone_ptr_ptr_d928_Lambda,
    __args_2: *mut Zone,
) -> bool {
    __find_generic_Zone_ptr_ptr_d928_Lambda::call_Zone_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_c38c(__args: *mut __find_generic_e422_Lambda, __args_2: *mut GraphDecorator) -> bool {
    __find_generic_e422_Lambda::call_GraphDecorator_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_8795(
    __args: *mut __find_generic_e70b_Lambda,
    __args_2: *mut InstructionOperand,
) -> bool {
    __find_generic_e70b_Lambda::call_InstructionOperand_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_372d(
    __args: *mut __find_generic_63bb_Lambda,
    __args_2: *mut InstructionScheduler_ScheduleGraphNode,
) -> bool {
    __find_generic_63bb_Lambda::call_ScheduleGraphNode_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_MapRef_Lambda_ref_MapRef_ref_88_b37ce(
    __args: *mut __find_generic_const_iterator_3e61_Lambda,
    __args_2: MapRef,
) -> bool {
    __find_generic_const_iterator_3e61_Lambda::call_MapRef(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_d7d2(
    __args: *mut __find_generic_1ee7_Lambda,
    __args_2: *mut TopLevelLiveRange,
) -> bool {
    __find_generic_1ee7_Lambda::call_TopLevelLiveRange_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_BasicBlock_ptr_ref_Lambda_ref_BasicBlock_ptr_ref_88_db28a(
    __args: *mut __find_generic_50fb_Lambda,
    __args_2: *mut BasicBlock,
) -> bool {
    __find_generic_50fb_Lambda::call_BasicBlock_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_Node_ptr_ref(
    __args: *mut __find_generic_Node_ptr_ptr_3df7_Lambda,
    __args_2: *mut crate::src::maglev::maglev_ir::Node,
) -> bool {
    __find_generic_Node_ptr_ptr_3df7_Lambda::call_Node_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_Sampler_ptr_ref(
    __args: *mut __find_generic_Sampler_ptr_ptr_fa7e_Lambda,
    __args_2: *mut Sampler,
) -> bool {
    __find_generic_Sampler_ptr_ptr_fa7e_Lambda::call_Sampler_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_String16_ref(
    __args: *mut __find_generic_String16_ptr_3d0d_Lambda,
    __args_2: *mut String16,
) -> bool {
    __find_generic_String16_ptr_3d0d_Lambda::call_String16_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_6ac6(
    __args: *mut __find_generic_271c_Lambda,
    __args_2: *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
) -> bool {
    __find_generic_271c_Lambda::call_HeapSnapshotTask_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_fn_ref(
    __args: *mut __find_generic_fn_ptr_fn_ptr_fn___identity_Lambda,
    __args_2: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
) -> bool {
    __find_generic_fn_ptr_fn_ptr_fn___identity_Lambda::call_fn_ref(__args, __args_2)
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
    __args: *mut __dtor_217f___destroy_Lambda,
    __args_2: *mut __alt_0_Ok__string,
) {
    __dtor_217f___destroy_Lambda::call___alt_0_Ok__string(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_c04e(
    __args: *mut __dtor_e400___destroy_Lambda,
    __args_2: *mut __alt_0_Ok__unique_ptr_Duration,
) {
    __dtor_e400___destroy_Lambda::call___alt_0_Ok__unique_ptr_Duration(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_c9f1(
    __args: *mut __dtor_9a8d___destroy_Lambda,
    __args_2: *mut __alt_0_Ok__unique_ptr_Instant,
) {
    __dtor_9a8d___destroy_Lambda::call___alt_0_Ok__unique_ptr_Instant(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_b927(
    __args: *mut __dtor_7ffd___destroy_Lambda,
    __args_2: *mut __alt_0_Ok__unique_ptr_ParsedDate,
) {
    __dtor_7ffd___destroy_Lambda::call_20eb(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_9975(
    __args: *mut __dtor_8d8c___destroy_Lambda,
    __args_2: *mut __alt_0_Ok__unique_ptr_ParsedDateTime,
) {
    __dtor_8d8c___destroy_Lambda::call_a1ef(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_c81c(__args: *mut __dtor_f6d5___destroy_Lambda, __args_2: *mut __alt_0_cfa0) {
    __dtor_f6d5___destroy_Lambda::call_fbe5(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_afae(
    __args: *mut __dtor_2379___destroy_Lambda,
    __args_2: *mut __alt_0_Ok__unique_ptr_PlainDate,
) {
    __dtor_2379___destroy_Lambda::call___alt_0_Ok__unique_ptr_PlainDate(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_dcd6(
    __args: *mut __dtor_fdb0___destroy_Lambda,
    __args_2: *mut __alt_0_Ok__unique_ptr_PlainDateTime,
) {
    __dtor_fdb0___destroy_Lambda::call_0f49(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_9c53(
    __args: *mut __dtor_18ac___destroy_Lambda,
    __args_2: *mut __alt_0_Ok__unique_ptr_PlainMonthDay,
) {
    __dtor_18ac___destroy_Lambda::call_3a14(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_124f(
    __args: *mut __dtor_5192___destroy_Lambda,
    __args_2: *mut __alt_0_Ok__unique_ptr_PlainTime,
) {
    __dtor_5192___destroy_Lambda::call___alt_0_Ok__unique_ptr_PlainTime(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_0642(
    __args: *mut __dtor_92ab___destroy_Lambda,
    __args_2: *mut __alt_0_Ok__unique_ptr_PlainYearMonth,
) {
    __dtor_92ab___destroy_Lambda::call_cd54(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_85ed(
    __args: *mut __dtor_208a___destroy_Lambda,
    __args_2: *mut __alt_0_Ok__unique_ptr_Provider,
) {
    __dtor_208a___destroy_Lambda::call___alt_0_Ok__unique_ptr_Provider(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_764b(
    __args: *mut __dtor_9234___destroy_Lambda,
    __args_2: *mut __alt_0_Ok__unique_ptr_ZonedDateTime,
) {
    __dtor_9234___destroy_Lambda::call_9faa(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_cb09(
    __args: *mut __dtor_37d9___destroy_Lambda,
    __args_2: *mut __alt_0_Ok__OwnedRelativeTo,
) {
    __dtor_37d9___destroy_Lambda::call___alt_0_Ok__OwnedRelativeTo(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_4423(__args: *mut HashKey_Hash_8f1e, __args_2: usize) -> usize {
    HashKey_Hash_8f1e::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_8862(
    __args: *mut container_internal_HashKey_Hash_HeapObjectHeader_ptr_1_0_a17f6,
    __args_2: usize,
) -> usize {
    container_internal_HashKey_Hash_HeapObjectHeader_ptr_1_0_a17f6::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6c0d(__args: *mut HashKey_Hash_const_AstRawString_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_const_AstRawString_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_49f8(__args: *mut HashKey_Hash_const_Instruction_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_const_Instruction_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7299(__args: *mut HashKey_Hash_const_AllocateOp_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_const_AllocateOp_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2926(__args: *mut HashKey_Hash_const_PackNode_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_const_PackNode_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4c96(__args: *mut HashKey_Hash_const_BasicBlock_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_const_BasicBlock_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e4dc(__args: *mut HashKey_Hash_const_NodeBase_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_const_NodeBase_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_96bb(
    __args: *mut container_internal_HashKey_Hash_HeapObjectHeader_ptr_1_0_d32be,
    __args_2: usize,
) -> usize {
    container_internal_HashKey_Hash_HeapObjectHeader_ptr_1_0_d32be::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e3c8(__args: *mut HashKey_Hash_Isolate_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Isolate_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_5355(__args: *mut HashKey_Hash_NormalPage_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_NormalPage_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_dc99(__args: *mut HashKey_Hash_Block_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Block_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b80d(__args: *mut HashKey_Hash_BasicBlock_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_BasicBlock_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_a7b6(__args: *mut HashKey_Hash_DeoptFrame_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_DeoptFrame_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_728e(__args: *mut HashKey_Hash_InlinedAllocation_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_InlinedAllocation_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3dff(
    __args: *mut container_internal_HashKey_Hash_LoadTaggedField_ptr_1_0_a034f,
    __args_2: usize,
) -> usize {
    container_internal_HashKey_Hash_LoadTaggedField_ptr_1_0_a034f::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_1829(__args: *mut HashKey_Hash_Abort_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Abort_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_eed3(__args: *mut HashKey_Hash_30d6, __args_2: usize) -> usize {
    HashKey_Hash_30d6::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_5bfc(__args: *mut HashKey_Hash_AllocationBlock_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_AllocationBlock_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_30a6(__args: *mut HashKey_Hash_ArgumentsElements_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ArgumentsElements_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_1370(__args: *mut HashKey_Hash_ArgumentsLength_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ArgumentsLength_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_dba8(__args: *mut HashKey_Hash_AssertInt32_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_AssertInt32_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c148(__args: *mut HashKey_Hash_AssertPeeled_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_AssertPeeled_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c245(__args: *mut HashKey_Hash_AssertRangeFloat64_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_AssertRangeFloat64_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_5365(__args: *mut HashKey_Hash_AssertRangeInt32_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_AssertRangeInt32_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_11b5(__args: *mut HashKey_Hash_AssumeMap_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_AssumeMap_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6c3b(__args: *mut HashKey_Hash_AssumeType_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_AssumeType_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_a689(__args: *mut HashKey_Hash_e1b1, __args_2: usize) -> usize {
    HashKey_Hash_e1b1::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d7d2(__args: *mut HashKey_Hash_BigIntCompare_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_BigIntCompare_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3e3b(__args: *mut HashKey_Hash_BigIntNegate_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_BigIntNegate_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4b00(__args: *mut HashKey_Hash_0f34, __args_2: usize) -> usize {
    HashKey_Hash_0f34::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d7ca(__args: *mut HashKey_Hash_89f8, __args_2: usize) -> usize {
    HashKey_Hash_89f8::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9448(__args: *mut HashKey_Hash_cde9, __args_2: usize) -> usize {
    HashKey_Hash_cde9::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f9fc(__args: *mut HashKey_Hash_225d, __args_2: usize) -> usize {
    HashKey_Hash_225d::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_77f4(__args: *mut HashKey_Hash_2a7e, __args_2: usize) -> usize {
    HashKey_Hash_2a7e::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_98f8(__args: *mut HashKey_Hash_30d9, __args_2: usize) -> usize {
    HashKey_Hash_30d9::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2a5e(__args: *mut HashKey_Hash_4743, __args_2: usize) -> usize {
    HashKey_Hash_4743::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_8ec4(__args: *mut HashKey_Hash_2db9, __args_2: usize) -> usize {
    HashKey_Hash_2db9::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_13ad(__args: *mut HashKey_Hash_9987, __args_2: usize) -> usize {
    HashKey_Hash_9987::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b2cd(__args: *mut HashKey_Hash_BranchIfJSReceiver_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_BranchIfJSReceiver_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f224(__args: *mut HashKey_Hash_9160, __args_2: usize) -> usize {
    HashKey_Hash_9160::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e174(__args: *mut HashKey_Hash_6a1f, __args_2: usize) -> usize {
    HashKey_Hash_6a1f::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d90f(__args: *mut HashKey_Hash_BranchIfSmi_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_BranchIfSmi_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_1a4d(__args: *mut HashKey_Hash_5763, __args_2: usize) -> usize {
    HashKey_Hash_5763::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b920(__args: *mut HashKey_Hash_eafa, __args_2: usize) -> usize {
    HashKey_Hash_eafa::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_89a6(__args: *mut HashKey_Hash_6315, __args_2: usize) -> usize {
    HashKey_Hash_6315::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_0a53(__args: *mut HashKey_Hash_5784, __args_2: usize) -> usize {
    HashKey_Hash_5784::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_8af5(__args: *mut HashKey_Hash_4d49, __args_2: usize) -> usize {
    HashKey_Hash_4d49::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7703(__args: *mut HashKey_Hash_54dd, __args_2: usize) -> usize {
    HashKey_Hash_54dd::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3f77(__args: *mut HashKey_Hash_6a83, __args_2: usize) -> usize {
    HashKey_Hash_6a83::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_8d46(__args: *mut HashKey_Hash_Call_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Call_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b74e(__args: *mut HashKey_Hash_CallBuiltin_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CallBuiltin_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b7c7(__args: *mut HashKey_Hash_CallForwardVarargs_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CallForwardVarargs_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_a5e2(__args: *mut HashKey_Hash_5db1, __args_2: usize) -> usize {
    HashKey_Hash_5db1::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3b78(__args: *mut HashKey_Hash_CallKnownBuiltin_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CallKnownBuiltin_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2477(__args: *mut HashKey_Hash_CallKnownJSFunction_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CallKnownJSFunction_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7216(__args: *mut HashKey_Hash_CallRuntime_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CallRuntime_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_31b4(__args: *mut HashKey_Hash_CallSelf_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CallSelf_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_1ee8(__args: *mut HashKey_Hash_CallWithArrayLike_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CallWithArrayLike_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3702(__args: *mut HashKey_Hash_CallWithSpread_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CallWithSpread_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9fb4(__args: *mut HashKey_Hash_a3fd, __args_2: usize) -> usize {
    HashKey_Hash_a3fd::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d8d5(__args: *mut HashKey_Hash_cd65, __args_2: usize) -> usize {
    HashKey_Hash_cd65::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b594(__args: *mut HashKey_Hash_702c, __args_2: usize) -> usize {
    HashKey_Hash_702c::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_bb88(__args: *mut HashKey_Hash_74d4, __args_2: usize) -> usize {
    HashKey_Hash_74d4::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f21e(__args: *mut HashKey_Hash_fb54, __args_2: usize) -> usize {
    HashKey_Hash_fb54::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_a41e(__args: *mut HashKey_Hash_0f0e, __args_2: usize) -> usize {
    HashKey_Hash_0f0e::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f642(__args: *mut HashKey_Hash_659b, __args_2: usize) -> usize {
    HashKey_Hash_659b::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_12bf(__args: *mut HashKey_Hash_8f0e, __args_2: usize) -> usize {
    HashKey_Hash_8f0e::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_63f4(__args: *mut HashKey_Hash_8a9a, __args_2: usize) -> usize {
    HashKey_Hash_8a9a::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7b04(__args: *mut HashKey_Hash_3c15, __args_2: usize) -> usize {
    HashKey_Hash_3c15::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_0505(__args: *mut HashKey_Hash_CheckDynamicValue_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckDynamicValue_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7d61(__args: *mut HashKey_Hash_CheckFloat64IsSmi_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckFloat64IsSmi_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f845(__args: *mut HashKey_Hash_a21e, __args_2: usize) -> usize {
    HashKey_Hash_a21e::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6c21(__args: *mut HashKey_Hash_CheckHeapObject_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckHeapObject_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f981(__args: *mut HashKey_Hash_1443, __args_2: usize) -> usize {
    HashKey_Hash_1443::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_0980(__args: *mut HashKey_Hash_73c4, __args_2: usize) -> usize {
    HashKey_Hash_73c4::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6463(__args: *mut HashKey_Hash_CheckHomomorphicMap_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckHomomorphicMap_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b025(__args: *mut HashKey_Hash_CheckInstanceType_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckInstanceType_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_739e(__args: *mut HashKey_Hash_CheckInt32Condition_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckInt32Condition_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_38c1(__args: *mut HashKey_Hash_CheckInt32IsSmi_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckInt32IsSmi_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_db23(__args: *mut HashKey_Hash_CheckIntPtrIsSmi_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckIntPtrIsSmi_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_20fe(__args: *mut HashKey_Hash_08b6, __args_2: usize) -> usize {
    HashKey_Hash_08b6::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_bb4f(__args: *mut HashKey_Hash_3269, __args_2: usize) -> usize {
    HashKey_Hash_3269::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_1961(__args: *mut HashKey_Hash_CheckMaglevType_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckMaglevType_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6101(__args: *mut HashKey_Hash_CheckMaps_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckMaps_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d8fe(__args: *mut HashKey_Hash_e2a5, __args_2: usize) -> usize {
    HashKey_Hash_e2a5::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_26f1(__args: *mut HashKey_Hash_ef4b, __args_2: usize) -> usize {
    HashKey_Hash_ef4b::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4f69(__args: *mut HashKey_Hash_f08b, __args_2: usize) -> usize {
    HashKey_Hash_f08b::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2a12(__args: *mut HashKey_Hash_CheckNotHole_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckNotHole_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_bfd1(__args: *mut HashKey_Hash_CheckNotUndefined_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckNotUndefined_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d4de(__args: *mut HashKey_Hash_CheckNumber_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckNumber_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c834(__args: *mut HashKey_Hash_CheckSmi_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckSmi_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_5f9e(__args: *mut HashKey_Hash_CheckString_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckString_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_fdae(__args: *mut HashKey_Hash_986c, __args_2: usize) -> usize {
    HashKey_Hash_986c::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2fda(__args: *mut HashKey_Hash_023b, __args_2: usize) -> usize {
    HashKey_Hash_023b::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f414(__args: *mut HashKey_Hash_CheckSymbol_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckSymbol_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c3c8(__args: *mut HashKey_Hash_c8af, __args_2: usize) -> usize {
    HashKey_Hash_c8af::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d71e(__args: *mut HashKey_Hash_6345, __args_2: usize) -> usize {
    HashKey_Hash_6345::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ce38(__args: *mut HashKey_Hash_CheckUint32IsSmi_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckUint32IsSmi_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_47a0(__args: *mut HashKey_Hash_CheckValue_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckValue_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c989(__args: *mut HashKey_Hash_4871, __args_2: usize) -> usize {
    HashKey_Hash_4871::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7cda(__args: *mut HashKey_Hash_1d54, __args_2: usize) -> usize {
    HashKey_Hash_1d54::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ec73(__args: *mut HashKey_Hash_5678, __args_2: usize) -> usize {
    HashKey_Hash_5678::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_fc3f(__args: *mut HashKey_Hash_e132, __args_2: usize) -> usize {
    HashKey_Hash_e132::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_1dd2(__args: *mut HashKey_Hash_d3cf, __args_2: usize) -> usize {
    HashKey_Hash_d3cf::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c385(__args: *mut HashKey_Hash_085d, __args_2: usize) -> usize {
    HashKey_Hash_085d::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_abe7(__args: *mut HashKey_Hash_dd82, __args_2: usize) -> usize {
    HashKey_Hash_dd82::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3805(__args: *mut HashKey_Hash_9909, __args_2: usize) -> usize {
    HashKey_Hash_9909::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7148(__args: *mut HashKey_Hash_d36a, __args_2: usize) -> usize {
    HashKey_Hash_d36a::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3aa8(__args: *mut HashKey_Hash_4a8f, __args_2: usize) -> usize {
    HashKey_Hash_4a8f::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d39a(__args: *mut HashKey_Hash_cbeb, __args_2: usize) -> usize {
    HashKey_Hash_cbeb::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2f26(__args: *mut HashKey_Hash_ea4a, __args_2: usize) -> usize {
    HashKey_Hash_ea4a::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_374d(__args: *mut HashKey_Hash_1a35, __args_2: usize) -> usize {
    HashKey_Hash_1a35::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_aa81(__args: *mut HashKey_Hash_30fa, __args_2: usize) -> usize {
    HashKey_Hash_30fa::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_184c(__args: *mut HashKey_Hash_b739, __args_2: usize) -> usize {
    HashKey_Hash_b739::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b561(__args: *mut HashKey_Hash_5624, __args_2: usize) -> usize {
    HashKey_Hash_5624::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f8d1(__args: *mut HashKey_Hash_0ba6, __args_2: usize) -> usize {
    HashKey_Hash_0ba6::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7db7(__args: *mut HashKey_Hash_ed95, __args_2: usize) -> usize {
    HashKey_Hash_ed95::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_80ef(__args: *mut HashKey_Hash_a900, __args_2: usize) -> usize {
    HashKey_Hash_a900::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_52a3(__args: *mut HashKey_Hash_CheckedSmiDecrement_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckedSmiDecrement_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_af48(__args: *mut HashKey_Hash_CheckedSmiIncrement_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckedSmiIncrement_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6647(__args: *mut HashKey_Hash_2cb1, __args_2: usize) -> usize {
    HashKey_Hash_2cb1::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c413(__args: *mut HashKey_Hash_fa41, __args_2: usize) -> usize {
    HashKey_Hash_fa41::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_aa20(__args: *mut HashKey_Hash_1f99, __args_2: usize) -> usize {
    HashKey_Hash_1f99::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9f47(__args: *mut HashKey_Hash_CheckedSmiTagInt32_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckedSmiTagInt32_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_623d(__args: *mut HashKey_Hash_CheckedSmiTagIntPtr_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckedSmiTagIntPtr_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4b6c(__args: *mut HashKey_Hash_CheckedSmiTagUint32_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckedSmiTagUint32_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_0e1d(__args: *mut HashKey_Hash_CheckedSmiUntag_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckedSmiUntag_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3019(__args: *mut HashKey_Hash_5519, __args_2: usize) -> usize {
    HashKey_Hash_5519::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ab37(__args: *mut HashKey_Hash_CheckpointedJump_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CheckpointedJump_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_511a(__args: *mut HashKey_Hash_ConsStringMap_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ConsStringMap_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_cc5e(__args: *mut HashKey_Hash_ConstantGapMove_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ConstantGapMove_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_abf5(__args: *mut HashKey_Hash_Construct_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Construct_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_5b4b(__args: *mut HashKey_Hash_760f, __args_2: usize) -> usize {
    HashKey_Hash_760f::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2950(__args: *mut HashKey_Hash_ConstructWithSpread_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ConstructWithSpread_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4667(__args: *mut HashKey_Hash_eade, __args_2: usize) -> usize {
    HashKey_Hash_eade::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3e1e(__args: *mut HashKey_Hash_ConvertReceiver_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ConvertReceiver_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_cc60(__args: *mut HashKey_Hash_CreateArrayLiteral_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CreateArrayLiteral_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_8525(__args: *mut HashKey_Hash_CreateClosure_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CreateClosure_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9de0(__args: *mut HashKey_Hash_457d, __args_2: usize) -> usize {
    HashKey_Hash_457d::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b494(__args: *mut HashKey_Hash_2910, __args_2: usize) -> usize {
    HashKey_Hash_2910::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_61e6(__args: *mut HashKey_Hash_CreateObjectLiteral_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CreateObjectLiteral_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_44a0(__args: *mut HashKey_Hash_CreateRegExpLiteral_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_CreateRegExpLiteral_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_acb3(__args: *mut HashKey_Hash_c614, __args_2: usize) -> usize {
    HashKey_Hash_c614::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_bd50(__args: *mut HashKey_Hash_ecd3, __args_2: usize) -> usize {
    HashKey_Hash_ecd3::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_bf8e(__args: *mut HashKey_Hash_Dead_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Dead_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_1754(__args: *mut HashKey_Hash_DeadValue_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_DeadValue_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9b69(__args: *mut HashKey_Hash_DebugBreak_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_DebugBreak_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_8911(__args: *mut HashKey_Hash_8ea2, __args_2: usize) -> usize {
    HashKey_Hash_8ea2::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ae6d(__args: *mut HashKey_Hash_5b5a, __args_2: usize) -> usize {
    HashKey_Hash_5b5a::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_62bf(__args: *mut HashKey_Hash_DeleteProperty_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_DeleteProperty_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_06d0(__args: *mut HashKey_Hash_Deopt_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Deopt_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_5311(__args: *mut HashKey_Hash_b365, __args_2: usize) -> usize {
    HashKey_Hash_b365::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_06c5(__args: *mut HashKey_Hash_c7bb, __args_2: usize) -> usize {
    HashKey_Hash_c7bb::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_fafa(__args: *mut HashKey_Hash_FastCreateClosure_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_FastCreateClosure_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9b45(__args: *mut HashKey_Hash_Float64Abs_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Abs_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e909(__args: *mut HashKey_Hash_Float64Add_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Add_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6f97(__args: *mut HashKey_Hash_Float64Compare_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Compare_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e83c(__args: *mut HashKey_Hash_Float64Constant_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Constant_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_87be(__args: *mut HashKey_Hash_3e90, __args_2: usize) -> usize {
    HashKey_Hash_3e90::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f88a(__args: *mut HashKey_Hash_Float64Divide_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Divide_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3894(__args: *mut HashKey_Hash_Float64Exponentiate_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Exponentiate_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c3f3(__args: *mut HashKey_Hash_2c09, __args_2: usize) -> usize {
    HashKey_Hash_2c09::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_5c04(__args: *mut HashKey_Hash_Float64Ieee754Unary_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Ieee754Unary_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ddbe(__args: *mut HashKey_Hash_Float64Max_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Max_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_445d(__args: *mut HashKey_Hash_Float64Min_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Min_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b6c2(__args: *mut HashKey_Hash_Float64Modulus_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Modulus_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_26c2(__args: *mut HashKey_Hash_Float64Multiply_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Multiply_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d562(__args: *mut HashKey_Hash_Float64Negate_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Negate_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_1cd4(__args: *mut HashKey_Hash_Float64Round_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Round_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3073(__args: *mut HashKey_Hash_5cd2, __args_2: usize) -> usize {
    HashKey_Hash_5cd2::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e901(__args: *mut HashKey_Hash_Float64SameValue_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64SameValue_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_8ba1(__args: *mut HashKey_Hash_4d9e, __args_2: usize) -> usize {
    HashKey_Hash_4d9e::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_1f0c(__args: *mut HashKey_Hash_Float64Sqrt_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Sqrt_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7303(__args: *mut HashKey_Hash_Float64Subtract_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64Subtract_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f924(__args: *mut HashKey_Hash_Float64ToBoolean_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64ToBoolean_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_80f9(__args: *mut HashKey_Hash_ae49, __args_2: usize) -> usize {
    HashKey_Hash_ae49::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3c1d(__args: *mut HashKey_Hash_Float64ToString_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64ToString_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e1fd(__args: *mut HashKey_Hash_Float64ToTagged_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Float64ToTagged_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e43b(__args: *mut HashKey_Hash_240e, __args_2: usize) -> usize {
    HashKey_Hash_240e::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d678(__args: *mut HashKey_Hash_ForInNext_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ForInNext_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e070(__args: *mut HashKey_Hash_ForInPrepare_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ForInPrepare_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3ca0(__args: *mut HashKey_Hash_FulfillPromise_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_FulfillPromise_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_33c8(__args: *mut HashKey_Hash_df4c, __args_2: usize) -> usize {
    HashKey_Hash_df4c::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_64b3(__args: *mut HashKey_Hash_GapMove_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GapMove_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_5413(__args: *mut HashKey_Hash_15de, __args_2: usize) -> usize {
    HashKey_Hash_15de::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3e87(__args: *mut HashKey_Hash_GeneratorStore_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GeneratorStore_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_a5dc(__args: *mut HashKey_Hash_GenericAdd_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericAdd_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_bab7(__args: *mut HashKey_Hash_GenericBitwiseAnd_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericBitwiseAnd_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_a22e(__args: *mut HashKey_Hash_GenericBitwiseNot_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericBitwiseNot_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_8587(__args: *mut HashKey_Hash_GenericBitwiseOr_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericBitwiseOr_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b338(__args: *mut HashKey_Hash_GenericBitwiseXor_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericBitwiseXor_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_959c(__args: *mut HashKey_Hash_GenericDecrement_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericDecrement_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_59e3(__args: *mut HashKey_Hash_GenericDivide_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericDivide_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4601(__args: *mut HashKey_Hash_GenericEqual_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericEqual_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f0e5(__args: *mut HashKey_Hash_GenericExponentiate_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericExponentiate_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e9bc(__args: *mut HashKey_Hash_GenericGreaterThan_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericGreaterThan_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_735d(__args: *mut HashKey_Hash_6dd0, __args_2: usize) -> usize {
    HashKey_Hash_6dd0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c067(__args: *mut HashKey_Hash_GenericIncrement_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericIncrement_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7c8b(__args: *mut HashKey_Hash_GenericLessThan_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericLessThan_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_de02(__args: *mut HashKey_Hash_680a, __args_2: usize) -> usize {
    HashKey_Hash_680a::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_48b1(__args: *mut HashKey_Hash_GenericModulus_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericModulus_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d031(__args: *mut HashKey_Hash_GenericMultiply_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericMultiply_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_de93(__args: *mut HashKey_Hash_GenericNegate_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericNegate_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_8f36(__args: *mut HashKey_Hash_GenericShiftLeft_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericShiftLeft_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_844a(__args: *mut HashKey_Hash_GenericShiftRight_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericShiftRight_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_802e(__args: *mut HashKey_Hash_6f70, __args_2: usize) -> usize {
    HashKey_Hash_6f70::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_5a20(__args: *mut HashKey_Hash_GenericStrictEqual_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericStrictEqual_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9bcb(__args: *mut HashKey_Hash_GenericSubtract_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GenericSubtract_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_bd3a(__args: *mut HashKey_Hash_2a64, __args_2: usize) -> usize {
    HashKey_Hash_2a64::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_cbd5(__args: *mut HashKey_Hash_GetIterator_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GetIterator_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e171(__args: *mut HashKey_Hash_GetKeyedGeneric_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GetKeyedGeneric_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ecb8(__args: *mut HashKey_Hash_ff0f, __args_2: usize) -> usize {
    HashKey_Hash_ff0f::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c939(__args: *mut HashKey_Hash_GetTemplateObject_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_GetTemplateObject_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_14f7(__args: *mut HashKey_Hash_9f32, __args_2: usize) -> usize {
    HashKey_Hash_9f32::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_20e2(__args: *mut HashKey_Hash_HasInPrototypeChain_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_HasInPrototypeChain_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6377(__args: *mut HashKey_Hash_HeapConstant_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_HeapConstant_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ae69(__args: *mut HashKey_Hash_8bee, __args_2: usize) -> usize {
    HashKey_Hash_8bee::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b20e(__args: *mut HashKey_Hash_31ea, __args_2: usize) -> usize {
    HashKey_Hash_31ea::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_0956(__args: *mut HashKey_Hash_e9e4, __args_2: usize) -> usize {
    HashKey_Hash_e9e4::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4afe(__args: *mut HashKey_Hash_Identity_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Identity_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9b8d(__args: *mut HashKey_Hash_InitialValue_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_InitialValue_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f2fd(__args: *mut HashKey_Hash_8271, __args_2: usize) -> usize {
    HashKey_Hash_8271::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_73ae(__args: *mut HashKey_Hash_Int32Add_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32Add_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4f5e(__args: *mut HashKey_Hash_c6f9, __args_2: usize) -> usize {
    HashKey_Hash_c6f9::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_34d2(__args: *mut HashKey_Hash_Int32BitwiseAnd_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32BitwiseAnd_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_525e(__args: *mut HashKey_Hash_Int32BitwiseNot_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32BitwiseNot_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_fb27(__args: *mut HashKey_Hash_Int32BitwiseOr_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32BitwiseOr_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_1703(__args: *mut HashKey_Hash_Int32BitwiseXor_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32BitwiseXor_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6336(__args: *mut HashKey_Hash_Int32Compare_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32Compare_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_445b(__args: *mut HashKey_Hash_Int32Constant_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32Constant_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_90df(__args: *mut HashKey_Hash_b3e4, __args_2: usize) -> usize {
    HashKey_Hash_b3e4::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7568(__args: *mut HashKey_Hash_Int32Decrement_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32Decrement_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d57f(__args: *mut HashKey_Hash_84d8, __args_2: usize) -> usize {
    HashKey_Hash_84d8::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b4e0(__args: *mut HashKey_Hash_Int32Divide_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32Divide_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_750b(__args: *mut HashKey_Hash_0358, __args_2: usize) -> usize {
    HashKey_Hash_0358::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6a86(__args: *mut HashKey_Hash_Int32Increment_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32Increment_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_407e(__args: *mut HashKey_Hash_dd00, __args_2: usize) -> usize {
    HashKey_Hash_dd00::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e202(__args: *mut HashKey_Hash_77aa, __args_2: usize) -> usize {
    HashKey_Hash_77aa::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_0e36(__args: *mut HashKey_Hash_Int32Multiply_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32Multiply_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_5ca9(__args: *mut HashKey_Hash_1abf, __args_2: usize) -> usize {
    HashKey_Hash_1abf::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_01f2(__args: *mut HashKey_Hash_f7a3, __args_2: usize) -> usize {
    HashKey_Hash_f7a3::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e29c(__args: *mut HashKey_Hash_1f32, __args_2: usize) -> usize {
    HashKey_Hash_1f32::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_319d(__args: *mut HashKey_Hash_Int32ShiftLeft_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32ShiftLeft_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_98d0(__args: *mut HashKey_Hash_Int32ShiftRight_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32ShiftRight_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_1fd9(__args: *mut HashKey_Hash_5958, __args_2: usize) -> usize {
    HashKey_Hash_5958::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_08de(__args: *mut HashKey_Hash_Int32Subtract_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32Subtract_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_901a(__args: *mut HashKey_Hash_7145, __args_2: usize) -> usize {
    HashKey_Hash_7145::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d94f(__args: *mut HashKey_Hash_Int32ToBoolean_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32ToBoolean_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_a44a(__args: *mut HashKey_Hash_Int32ToNumber_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32ToNumber_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_47dc(__args: *mut HashKey_Hash_Int32ToString_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32ToString_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c1b4(__args: *mut HashKey_Hash_Int32ToUint8Clamped_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Int32ToUint8Clamped_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2f8a(__args: *mut HashKey_Hash_IntPtrConstant_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_IntPtrConstant_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4eec(__args: *mut HashKey_Hash_IntPtrToBoolean_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_IntPtrToBoolean_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4df2(__args: *mut HashKey_Hash_IntPtrToNumber_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_IntPtrToNumber_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7126(__args: *mut HashKey_Hash_Jump_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Jump_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d231(__args: *mut HashKey_Hash_JumpLoop_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_JumpLoop_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2e47(__args: *mut HashKey_Hash_LoadContextSlot_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_LoadContextSlot_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_0628(__args: *mut HashKey_Hash_3d57, __args_2: usize) -> usize {
    HashKey_Hash_3d57::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9a77(__args: *mut HashKey_Hash_743b, __args_2: usize) -> usize {
    HashKey_Hash_743b::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_958b(__args: *mut HashKey_Hash_75ee, __args_2: usize) -> usize {
    HashKey_Hash_75ee::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_cf12(__args: *mut HashKey_Hash_LoadDictionaryField_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_LoadDictionaryField_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_22fe(__args: *mut HashKey_Hash_9963, __args_2: usize) -> usize {
    HashKey_Hash_9963::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_bdd6(__args: *mut HashKey_Hash_2283, __args_2: usize) -> usize {
    HashKey_Hash_2283::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e120(__args: *mut HashKey_Hash_5746, __args_2: usize) -> usize {
    HashKey_Hash_5746::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_84b8(__args: *mut HashKey_Hash_LoadEnumCacheLength_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_LoadEnumCacheLength_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_40b7(__args: *mut HashKey_Hash_0e9a, __args_2: usize) -> usize {
    HashKey_Hash_0e9a::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3de2(__args: *mut HashKey_Hash_cf4b, __args_2: usize) -> usize {
    HashKey_Hash_cf4b::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_efd3(__args: *mut HashKey_Hash_LoadFloat64_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_LoadFloat64_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_81ce(__args: *mut HashKey_Hash_LoadGlobal_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_LoadGlobal_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_aec0(__args: *mut HashKey_Hash_d3ea, __args_2: usize) -> usize {
    HashKey_Hash_d3ea::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_602f(__args: *mut HashKey_Hash_LoadInt32_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_LoadInt32_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9d23(__args: *mut HashKey_Hash_58f8, __args_2: usize) -> usize {
    HashKey_Hash_58f8::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b524(__args: *mut HashKey_Hash_496f, __args_2: usize) -> usize {
    HashKey_Hash_496f::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ad23(__args: *mut HashKey_Hash_LoadNamedGeneric_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_LoadNamedGeneric_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_1fc1(__args: *mut HashKey_Hash_05a1, __args_2: usize) -> usize {
    HashKey_Hash_05a1::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6968(__args: *mut HashKey_Hash_f6d3, __args_2: usize) -> usize {
    HashKey_Hash_f6d3::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_fae8(
    __args: *mut container_internal_HashKey_Hash_LoadTaggedField_ptr_1_0_1c3a4,
    __args_2: usize,
) -> usize {
    container_internal_HashKey_Hash_LoadTaggedField_ptr_1_0_1c3a4::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_0f3e(__args: *mut HashKey_Hash_ff29, __args_2: usize) -> usize {
    HashKey_Hash_ff29::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_8696(__args: *mut HashKey_Hash_f44b, __args_2: usize) -> usize {
    HashKey_Hash_f44b::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2953(__args: *mut HashKey_Hash_09ae, __args_2: usize) -> usize {
    HashKey_Hash_09ae::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_5b05(__args: *mut HashKey_Hash_75d3, __args_2: usize) -> usize {
    HashKey_Hash_75d3::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2f15(__args: *mut HashKey_Hash_9b15, __args_2: usize) -> usize {
    HashKey_Hash_9b15::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f5a6(__args: *mut HashKey_Hash_LogicalNot_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_LogicalNot_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9a74(__args: *mut HashKey_Hash_7e5d, __args_2: usize) -> usize {
    HashKey_Hash_7e5d::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_feec(__args: *mut HashKey_Hash_MapPrototypeGet_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_MapPrototypeGet_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_a36f(__args: *mut HashKey_Hash_d7d3, __args_2: usize) -> usize {
    HashKey_Hash_d7d3::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_bbe0(__args: *mut HashKey_Hash_8f59, __args_2: usize) -> usize {
    HashKey_Hash_8f59::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_85fc(__args: *mut HashKey_Hash_MigrateMapIfNeeded_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_MigrateMapIfNeeded_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_808e(__args: *mut HashKey_Hash_NewConsString_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_NewConsString_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e299(__args: *mut HashKey_Hash_NumberToString_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_NumberToString_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7f9d(__args: *mut HashKey_Hash_ObjectIsArray_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ObjectIsArray_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7bf5(__args: *mut HashKey_Hash_ProcessWasmArgument_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ProcessWasmArgument_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_465d(__args: *mut HashKey_Hash_876d, __args_2: usize) -> usize {
    HashKey_Hash_876d::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7f80(__args: *mut HashKey_Hash_75e8, __args_2: usize) -> usize {
    HashKey_Hash_75e8::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_04a1(__args: *mut HashKey_Hash_RegisterInput_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_RegisterInput_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_8ed7(__args: *mut HashKey_Hash_RestLength_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_RestLength_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ba61(__args: *mut HashKey_Hash_Retain_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Retain_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_75c0(__args: *mut HashKey_Hash_Return_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Return_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_1c1a(__args: *mut HashKey_Hash_ReturnedValue_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ReturnedValue_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d6da(__args: *mut HashKey_Hash_RootConstant_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_RootConstant_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4eda(__args: *mut HashKey_Hash_65c4, __args_2: usize) -> usize {
    HashKey_Hash_65c4::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7315(__args: *mut HashKey_Hash_SetKeyedGeneric_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_SetKeyedGeneric_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c050(__args: *mut HashKey_Hash_SetNamedGeneric_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_SetNamedGeneric_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_759d(__args: *mut HashKey_Hash_SetPendingMessage_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_SetPendingMessage_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2d30(__args: *mut HashKey_Hash_SetPrototypeHas_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_SetPrototypeHas_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_389f(__args: *mut HashKey_Hash_SmiConstant_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_SmiConstant_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_0b52(__args: *mut HashKey_Hash_SmiToString_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_SmiToString_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_0f88(__args: *mut HashKey_Hash_a9dc, __args_2: usize) -> usize {
    HashKey_Hash_a9dc::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7966(__args: *mut HashKey_Hash_11e3, __args_2: usize) -> usize {
    HashKey_Hash_11e3::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_5ec6(__args: *mut HashKey_Hash_f7d6, __args_2: usize) -> usize {
    HashKey_Hash_f7d6::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_482c(__args: *mut HashKey_Hash_b218, __args_2: usize) -> usize {
    HashKey_Hash_b218::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3c43(__args: *mut HashKey_Hash_77ee, __args_2: usize) -> usize {
    HashKey_Hash_77ee::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_33fc(__args: *mut HashKey_Hash_ab4e, __args_2: usize) -> usize {
    HashKey_Hash_ab4e::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_04db(__args: *mut HashKey_Hash_789b, __args_2: usize) -> usize {
    HashKey_Hash_789b::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_19d5(__args: *mut HashKey_Hash_9445, __args_2: usize) -> usize {
    HashKey_Hash_9445::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_821d(__args: *mut HashKey_Hash_6a3e, __args_2: usize) -> usize {
    HashKey_Hash_6a3e::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_95c1(__args: *mut HashKey_Hash_StoreFloat64_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_StoreFloat64_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6516(__args: *mut HashKey_Hash_c6c4, __args_2: usize) -> usize {
    HashKey_Hash_c6c4::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_fa01(__args: *mut HashKey_Hash_StoreGlobal_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_StoreGlobal_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_8dbe(__args: *mut HashKey_Hash_9ab0, __args_2: usize) -> usize {
    HashKey_Hash_9ab0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_73f7(__args: *mut HashKey_Hash_StoreInt32_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_StoreInt32_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_714a(__args: *mut HashKey_Hash_a94a, __args_2: usize) -> usize {
    HashKey_Hash_a94a::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b4a7(__args: *mut HashKey_Hash_8440, __args_2: usize) -> usize {
    HashKey_Hash_8440::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_a2ce(__args: *mut HashKey_Hash_1bc7, __args_2: usize) -> usize {
    HashKey_Hash_1bc7::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3531(__args: *mut HashKey_Hash_1367, __args_2: usize) -> usize {
    HashKey_Hash_1367::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4f17(__args: *mut HashKey_Hash_StoreMap_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_StoreMap_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d20e(__args: *mut HashKey_Hash_StoreSmiContextCell_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_StoreSmiContextCell_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9347(__args: *mut HashKey_Hash_1817, __args_2: usize) -> usize {
    HashKey_Hash_1817::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6d3d(__args: *mut HashKey_Hash_88ad, __args_2: usize) -> usize {
    HashKey_Hash_88ad::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7210(__args: *mut HashKey_Hash_e4ff, __args_2: usize) -> usize {
    HashKey_Hash_e4ff::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6139(__args: *mut HashKey_Hash_StringAt_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_StringAt_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_47eb(__args: *mut HashKey_Hash_StringConcat_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_StringConcat_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9d78(__args: *mut HashKey_Hash_StringEqual_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_StringEqual_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b400(__args: *mut HashKey_Hash_StringIndexOf_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_StringIndexOf_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_cbdd(__args: *mut HashKey_Hash_StringLength_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_StringLength_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_882d(__args: *mut HashKey_Hash_a507, __args_2: usize) -> usize {
    HashKey_Hash_a507::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2fa3(__args: *mut HashKey_Hash_StringSlice_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_StringSlice_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_65af(__args: *mut HashKey_Hash_StringSubstring_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_StringSubstring_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_168b(__args: *mut HashKey_Hash_Switch_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Switch_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ecdd(__args: *mut HashKey_Hash_901d, __args_2: usize) -> usize {
    HashKey_Hash_901d::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_0af7(__args: *mut HashKey_Hash_TaggedEqual_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_TaggedEqual_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_10b0(__args: *mut HashKey_Hash_TaggedIndexConstant_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_TaggedIndexConstant_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_18d7(__args: *mut HashKey_Hash_TaggedNotEqual_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_TaggedNotEqual_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3723(__args: *mut HashKey_Hash_TestInstanceOf_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_TestInstanceOf_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b51c(__args: *mut HashKey_Hash_TestTypeOf_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_TestTypeOf_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e833(__args: *mut HashKey_Hash_TestUndetectable_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_TestUndetectable_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_5e96(__args: *mut HashKey_Hash_Throw_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Throw_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_37b0(__args: *mut HashKey_Hash_ThrowIfNotCallable_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ThrowIfNotCallable_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_990d(__args: *mut HashKey_Hash_bfcc, __args_2: usize) -> usize {
    HashKey_Hash_bfcc::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3111(__args: *mut HashKey_Hash_c3d4, __args_2: usize) -> usize {
    HashKey_Hash_c3d4::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2d0e(__args: *mut HashKey_Hash_7a0e, __args_2: usize) -> usize {
    HashKey_Hash_7a0e::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3866(__args: *mut HashKey_Hash_f4e9, __args_2: usize) -> usize {
    HashKey_Hash_f4e9::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4d99(__args: *mut HashKey_Hash_ToBoolean_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ToBoolean_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6983(__args: *mut HashKey_Hash_ToBooleanLogicalNot_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ToBooleanLogicalNot_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_73bc(__args: *mut HashKey_Hash_ToName_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ToName_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_3f4a(__args: *mut HashKey_Hash_ToNumberOrNumeric_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ToNumberOrNumeric_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_73cd(__args: *mut HashKey_Hash_ToObject_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ToObject_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_0781(__args: *mut HashKey_Hash_ToString_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ToString_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6c51(__args: *mut HashKey_Hash_e137, __args_2: usize) -> usize {
    HashKey_Hash_e137::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4dd7(__args: *mut HashKey_Hash_0ef8, __args_2: usize) -> usize {
    HashKey_Hash_0ef8::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_8aa2(__args: *mut HashKey_Hash_4afa, __args_2: usize) -> usize {
    HashKey_Hash_4afa::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4c4c(__args: *mut HashKey_Hash_Trap_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Trap_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_2d14(__args: *mut HashKey_Hash_6f2c, __args_2: usize) -> usize {
    HashKey_Hash_6f2c::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c1ab(__args: *mut HashKey_Hash_8377, __args_2: usize) -> usize {
    HashKey_Hash_8377::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e719(__args: *mut HashKey_Hash_79b9, __args_2: usize) -> usize {
    HashKey_Hash_79b9::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_39cd(__args: *mut HashKey_Hash_3710, __args_2: usize) -> usize {
    HashKey_Hash_3710::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_439c(__args: *mut HashKey_Hash_30c5, __args_2: usize) -> usize {
    HashKey_Hash_30c5::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f8cb(__args: *mut HashKey_Hash_c041, __args_2: usize) -> usize {
    HashKey_Hash_c041::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_917a(__args: *mut HashKey_Hash_e533, __args_2: usize) -> usize {
    HashKey_Hash_e533::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c25f(__args: *mut HashKey_Hash_e8bf, __args_2: usize) -> usize {
    HashKey_Hash_e8bf::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_630b(__args: *mut HashKey_Hash_ef65, __args_2: usize) -> usize {
    HashKey_Hash_ef65::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4c13(__args: *mut HashKey_Hash_TrustedConstant_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_TrustedConstant_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6a2d(__args: *mut HashKey_Hash_43ad, __args_2: usize) -> usize {
    HashKey_Hash_43ad::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_af8b(__args: *mut HashKey_Hash_Uint32Constant_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Uint32Constant_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c122(__args: *mut HashKey_Hash_Uint32ToNumber_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_Uint32ToNumber_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_8bde(__args: *mut HashKey_Hash_db35, __args_2: usize) -> usize {
    HashKey_Hash_db35::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4953(__args: *mut HashKey_Hash_8a1e, __args_2: usize) -> usize {
    HashKey_Hash_8a1e::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c35d(__args: *mut HashKey_Hash_d6f9, __args_2: usize) -> usize {
    HashKey_Hash_d6f9::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_8be5(__args: *mut HashKey_Hash_1082, __args_2: usize) -> usize {
    HashKey_Hash_1082::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7010(__args: *mut HashKey_Hash_455f, __args_2: usize) -> usize {
    HashKey_Hash_455f::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9a55(__args: *mut HashKey_Hash_UnsafeInt32ToUint32_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_UnsafeInt32ToUint32_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ae9a(__args: *mut HashKey_Hash_10c6, __args_2: usize) -> usize {
    HashKey_Hash_10c6::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_5a67(__args: *mut HashKey_Hash_6b5d, __args_2: usize) -> usize {
    HashKey_Hash_6b5d::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e6ad(__args: *mut HashKey_Hash_413b, __args_2: usize) -> usize {
    HashKey_Hash_413b::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7e26(__args: *mut HashKey_Hash_UnsafeSmiTagFloat64_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_UnsafeSmiTagFloat64_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f2a2(__args: *mut HashKey_Hash_1650, __args_2: usize) -> usize {
    HashKey_Hash_1650::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6277(__args: *mut HashKey_Hash_UnsafeSmiTagInt32_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_UnsafeSmiTagInt32_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_bfb7(__args: *mut HashKey_Hash_UnsafeSmiTagIntPtr_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_UnsafeSmiTagIntPtr_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_564e(__args: *mut HashKey_Hash_UnsafeSmiTagUint32_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_UnsafeSmiTagUint32_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c182(__args: *mut HashKey_Hash_UnsafeSmiUntag_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_UnsafeSmiUntag_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ccd5(__args: *mut HashKey_Hash_UnwrapStringWrapper_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_UnwrapStringWrapper_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_174c(__args: *mut HashKey_Hash_UpdateJSArrayLength_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_UpdateJSArrayLength_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_4f11(
    __args: *mut container_internal_HashKey_Hash_VirtualObject_ptr_1_0_9145d,
    __args_2: usize,
) -> usize {
    container_internal_HashKey_Hash_VirtualObject_ptr_1_0_9145d::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_db3b(__args: *mut HashKey_Hash_WeakMapPrototypeGet_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_WeakMapPrototypeGet_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b7e7(__args: *mut container_internal_HashKey_Hash_Phi_ptr_1_0_700d5, __args_2: usize) -> usize {
    container_internal_HashKey_Hash_Phi_ptr_1_0_700d5::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_1b69(__args: *mut container_internal_HashKey_Hash_Phi_ptr_1_0_63fad, __args_2: usize) -> usize {
    container_internal_HashKey_Hash_Phi_ptr_1_0_63fad::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_967a(__args: *mut HashKey_Hash_ValueNode_ptr_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ValueNode_ptr_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_119b(
    __args: *mut container_internal_HashKey_Hash_VirtualObject_ptr_1_0_18328,
    __args_2: usize,
) -> usize {
    container_internal_HashKey_Hash_VirtualObject_ptr_1_0_18328::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9fe7(__args: *mut HashKey_StringHash_string_view_1_0, __args_2: usize) -> usize {
    HashKey_StringHash_string_view_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_b78a(__args: *mut HashKey_Hash_i32_i32_1_0, __args_2: usize) -> usize {
    HashKey_Hash_i32_i32_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_d08f(__args: *mut HashKey_d41a, __args_2: usize) -> usize {
    HashKey_d41a::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_16b8(__args: *mut HashKey_Hash_u32_u32_1_0, __args_2: usize) -> usize {
    HashKey_Hash_u32_u32_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ed24(__args: *mut HashKey_Hash_usize_usize_1_0, __args_2: usize) -> usize {
    HashKey_Hash_usize_usize_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_7f85(__args: *mut HashKey_96a3, __args_2: usize) -> usize {
    HashKey_96a3::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_aff3(__args: *mut HashKey_Hash_BlockIndex_BlockIndex_1_0, __args_2: usize) -> usize {
    HashKey_Hash_BlockIndex_BlockIndex_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_adf8(__args: *mut HashKey_d413, __args_2: usize) -> usize {
    HashKey_d413::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_f082(__args: *mut HashKey_Hash_OpIndex_OpIndex_1_0, __args_2: usize) -> usize {
    HashKey_Hash_OpIndex_OpIndex_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_9040(__args: *mut HashKey_Hash_V_String__V_String__1_0, __args_2: usize) -> usize {
    HashKey_Hash_V_String__V_String__1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_31c4(__args: *mut HashKey_Hash_V_None__V_None__1_0, __args_2: usize) -> usize {
    HashKey_Hash_V_None__V_None__1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_be4b(__args: *mut HashKey_Hash_ObjectField_ObjectField_1_0, __args_2: usize) -> usize {
    HashKey_Hash_ObjectField_ObjectField_1_0::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c408(__args: *mut HashKey_8aa7, __args_2: usize) -> usize {
    HashKey_8aa7::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ce46(__args: *mut HashKey_e0ec, __args_2: usize) -> usize {
    HashKey_e0ec::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_1bfd(__args: *mut HashKey_Hasher_c28c, __args_2: usize) -> usize {
    HashKey_Hasher_c28c::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_e2a0(__args: *mut HashKey_Hasher_93d2, __args_2: usize) -> usize {
    HashKey_Hasher_93d2::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c49c(__args: *mut HashKey_Hasher_Tagged_ExternalString_0_8, __args_2: usize) -> usize {
    HashKey_Hasher_Tagged_ExternalString_0_8::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_5b11(__args: *mut HashKey_Hasher_Tagged_HeapObject_0_8, __args_2: usize) -> usize {
    HashKey_Hasher_Tagged_HeapObject_0_8::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c85a(__args: *mut HashKey_Hasher_Tagged_JSObject_0_8, __args_2: usize) -> usize {
    HashKey_Hasher_Tagged_JSObject_0_8::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_6e5a(__args: *mut HashKey_Hasher_Tagged_String__0_8, __args_2: usize) -> usize {
    HashKey_Hasher_Tagged_String__0_8::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_fn_ref_i8_ref_i8_ref(
    __args: Option<unsafe fn(i8, i8) -> bool>,
    __args_2: i8,
    __args_3: i8,
) -> bool {
    rt::known(__args)(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_fn_ref_u16_ref_u16_ref(
    __args: Option<unsafe fn(u16, u16) -> bool>,
    __args_2: u16,
    __args_3: u16,
) -> bool {
    rt::known(__args)(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_fn_ref_const_i8_ptr(__args: Option<unsafe fn(*const i8) -> bool>, __args_2: *const i8) -> bool {
    rt::known(__args)(__args_2)
}

#[inline]
pub unsafe fn __invoke_fn_ref_3264(
    __args: Option<unsafe fn(*const pair_i32_i32, *const pair_i32_i32) -> bool>,
    __args_2: *const pair_i32_i32,
    __args_3: *const pair_i32_i32,
) -> bool {
    rt::known(__args)(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_fn_ref_c3af(
    __args: Option<unsafe fn(*const TrappingInstructionData, *const TrappingInstructionData) -> bool>,
    __args_2: *const TrappingInstructionData,
    __args_3: *const TrappingInstructionData,
) -> bool {
    rt::known(__args)(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_fn_ref_InstanceType(
    __args: Option<unsafe fn(InstanceType) -> bool>,
    __args_2: InstanceType,
) -> bool {
    rt::known(__args)(__args_2)
}

#[inline]
pub unsafe fn __invoke_fn_ref_VariableMode(
    __args: Option<unsafe fn(VariableMode) -> bool>,
    __args_2: VariableMode,
) -> bool {
    rt::known(__args)(__args_2)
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
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_86590(
    __args: *const FactoryBase_LocalFactory_NewJSDispatchHandle_Lambda,
) -> bool {
    FactoryBase_LocalFactory_NewJSDispatchHandle_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_4c99e(
    __args: *const FactoryBase_Factory_NewJSDispatchHandle_Lambda,
) -> bool {
    FactoryBase_Factory_NewJSDispatchHandle_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_81849(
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
pub unsafe fn __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_3e652(
    __args: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_0_Lambda_14129,
    __args_2: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    MaglevGraphBuilder_BuildVirtualArgumentsObject_0_Lambda_14129::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_81e4a(
    __args: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_1_Lambda_14129,
    __args_2: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    MaglevGraphBuilder_BuildVirtualArgumentsObject_1_Lambda_14129::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_29a1a(
    __args: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_2_Lambda_14129,
    __args_2: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    MaglevGraphBuilder_BuildVirtualArgumentsObject_2_Lambda_14129::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_df250(
    __args: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_1_Lambda_14134,
) -> *mut SmiConstant {
    MaglevGraphBuilder_BuildVirtualArgumentsObject_1_Lambda_14134::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_2aaee(
    __args: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_2_Lambda_14134,
) -> *mut SmiConstant {
    MaglevGraphBuilder_BuildVirtualArgumentsObject_2_Lambda_14134::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_fbc5d(
    __args: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_0_Lambda_14134,
) -> *mut SmiConstant {
    MaglevGraphBuilder_BuildVirtualArgumentsObject_0_Lambda_14134::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_77b1f(
    __args: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_0_Lambda_14135,
) -> *mut ValueNode {
    MaglevGraphBuilder_BuildVirtualArgumentsObject_0_Lambda_14135::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b9524(
    __args: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_2_Lambda_14135,
) -> *mut ValueNode {
    MaglevGraphBuilder_BuildVirtualArgumentsObject_2_Lambda_14135::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_82b2e(
    __args: *const MaglevGraphBuilder_BuildVirtualArgumentsObject_1_Lambda_14135,
) -> *mut ValueNode {
    MaglevGraphBuilder_BuildVirtualArgumentsObject_1_Lambda_14135::call(__args)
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
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_72ee0(
    __args: *const MaglevGraphBuilder_TryBuildNamedAccess_FunctionRef_fn_ref_Lambda,
) -> ReduceResult {
    MaglevGraphBuilder_TryBuildNamedAccess_FunctionRef_fn_ref_Lambda::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_4ab47(
    __args: *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_38d0e,
) -> ReduceResult {
    maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_38d0e::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_1f54f(
    __args: *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_a9797,
) -> ReduceResult {
    maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_a9797::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_dd8ee(
    __args: *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_4c8a9,
) -> ReduceResult {
    maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_4c8a9::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_a131f(
    __args: *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_e4008,
) -> ReduceResult {
    maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_e4008::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_65a77(
    __args: *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_5c7ff,
) -> ReduceResult {
    maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_5c7ff::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_0e7b3(
    __args: *const maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_90181,
) -> ReduceResult {
    maglev_MaglevGraphBuilder_TryBuildNamedAccess_Lambda_ref_Lambda_4725_90181::call(__args)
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
pub unsafe fn __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_0d50f(
    __args: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6385_dc62f,
    __args_2: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6385_dc62f::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_784f8(
    __args: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6385_71620,
    __args_2: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6385_71620::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_BranchBuilder_ref_Lambda_ref_BranchBuilder_ref_88_6301a(
    __args: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6385_2150c,
    __args_2: *mut MaglevReducer_MaglevGraphBuilder_BranchBuilder,
) -> BranchResult {
    maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6385_2150c::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ecf97(
    __args: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6389_ef63e,
) -> ReduceResult {
    maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6389_ef63e::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_dbe46(
    __args: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6389_b56ff,
) -> ReduceResult {
    maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6389_b56ff::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_ac206(
    __args: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6389_edba5,
) -> ReduceResult {
    maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6389_edba5::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_a7c96(
    __args: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6390_deb26,
) -> ReduceResult {
    maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6390_deb26::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_370e2(
    __args: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6390_02dd2,
) -> ReduceResult {
    maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6390_02dd2::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_61ee1(
    __args: *const maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6390_4c40d,
) -> ReduceResult {
    maglev_MaglevGraphBuilder_TryBuildProxyPropertyAccess_Lambda_ref_Lambda_6390_4c40d::call(__args)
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
    ret: *mut MaglevReducer_MaglevGraphBuilder_LazyDeoptFrameScope,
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
    ret: *mut MaglevReducer_MaglevGraphBuilder_EagerDeoptFrameScope,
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
    ret: *mut MaglevReducer_MaglevGraphBuilder_LazyDeoptFrameScope,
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
    ret: *mut MaglevReducer_MaglevGraphBuilder_EagerDeoptFrameScope,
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
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_8a0e4(
    __args: *const maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_77e96,
) -> ReduceResult {
    maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_77e96::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_64c17(
    __args: *const maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_09181,
) -> ReduceResult {
    maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_09181::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_5b3d1(
    __args: *const maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_36fe0,
) -> ReduceResult {
    maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_36fe0::call(
        __args,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_41ef9(
    __args: *const maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_813d3,
) -> ReduceResult {
    maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_813d3::call(
        __args,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_807f8(
    __args: *const maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_914a4,
) -> ReduceResult {
    maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_914a4::call(
        __args,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_de6bd(
    __args: *const maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_c3ac6,
) -> ReduceResult {
    maglev_MaglevReducer_MaglevGraphOptimizer_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_c3ac6::call(
        __args,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_76336(
    __args: *const maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_43b22,
) -> ReduceResult {
    maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_43b22::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_dcdb9(
    __args: *const maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_fe757,
) -> ReduceResult {
    maglev_MaglevReducer_MaglevGraphBuilder_TryWithArrayIterationArgs_Lambda_Lambda_call_Lambda_1122_fe757::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_5d782(
    __args: *const maglev_MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_f2321,
) -> ReduceResult {
    maglev_MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_f2321::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_6d030(
    __args: *const maglev_MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_d82c9,
) -> ReduceResult {
    maglev_MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_d82c9::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_5d829(
    __args: *const maglev_MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_6bf0d,
) -> ReduceResult {
    maglev_MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_6bf0d::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_297d0(
    __args: *const maglev_MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_f9bc4,
) -> ReduceResult {
    maglev_MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1310_f9bc4::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_59a60(
    __args: *const MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1329,
) -> ReduceResult {
    MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1329::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_f05bc(
    __args: *const MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1329,
) -> ReduceResult {
    MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1329::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e2818(
    __args: *const MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1335,
) -> ReduceResult {
    MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1335::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_49dd0(
    __args: *const MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1335,
) -> ReduceResult {
    MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1335::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_c7ff6(
    __args: *const MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1379,
) -> ReduceResult {
    MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1379::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_2ced7(
    __args: *const MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1379,
) -> ReduceResult {
    MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_call_Lambda_1379::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b12b7(
    __args: *const MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1383,
) -> ReduceResult {
    MaglevReducer_MaglevGraphOptimizer_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1383::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_eae3a(
    __args: *const MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1383,
) -> ReduceResult {
    MaglevReducer_MaglevGraphBuilder_TryReduceArrayPrototypeAt_Lambda_call_Lambda_1383::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_433fa(
    __args: *const maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Max_Lambda_4503_c7d23,
) -> ReduceResult {
    maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Max_Lambda_4503_c7d23::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_3837d(
    __args: *const maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Max_Lambda_4503_8c606,
) -> ReduceResult {
    maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Max_Lambda_4503_8c606::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_f0eb3(
    __args: *const maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Max_Lambda_4503_a86eb,
) -> ReduceResult {
    maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Max_Lambda_4503_a86eb::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_5d85e(
    __args: *const maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Max_Lambda_4503_c1b86,
) -> ReduceResult {
    maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Max_Lambda_4503_c1b86::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_03979(
    __args: *const maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Min_Lambda_4517_d3eaa,
) -> ReduceResult {
    maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Min_Lambda_4517_d3eaa::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e728a(
    __args: *const maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Min_Lambda_4517_6f18c,
) -> ReduceResult {
    maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Min_Lambda_4517_6f18c::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_6fa00(
    __args: *const maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Min_Lambda_4517_fdbb7,
) -> ReduceResult {
    maglev_MaglevReducer_MaglevGraphBuilder_BuildInt32Min_Lambda_4517_fdbb7::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_6ecbd(
    __args: *const maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Min_Lambda_4517_0fb8c,
) -> ReduceResult {
    maglev_MaglevReducer_MaglevGraphOptimizer_BuildInt32Min_Lambda_4517_0fb8c::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_8af0e(
    __args: *const MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_4527,
) -> ReduceResult {
    MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_4527::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_59ceb(
    __args: *const MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_4527,
) -> ReduceResult {
    MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_4527::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_6a815(
    __args: *const MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_4528,
) -> ReduceResult {
    MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_4528::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_09f26(
    __args: *const MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_4528,
) -> ReduceResult {
    MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_4528::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_2f391(
    __args: *const MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_call_Lambda_4534,
) -> ReduceResult {
    MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_call_Lambda_4534::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_bf8eb(
    __args: *const MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_call_Lambda_4534,
) -> ReduceResult {
    MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_call_Lambda_4534::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_55945(
    __args: *const MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_call_Lambda_4535,
) -> ReduceResult {
    MaglevReducer_MaglevGraphBuilder_BuildInt32Sign_Lambda_call_Lambda_4535::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_2ce25(
    __args: *const MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_call_Lambda_4535,
) -> ReduceResult {
    MaglevReducer_MaglevGraphOptimizer_BuildInt32Sign_Lambda_call_Lambda_4535::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_00945(
    __args: *const MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_4546,
) -> ReduceResult {
    MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_4546::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_0bd44(
    __args: *const MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_4546,
) -> ReduceResult {
    MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_4546::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_5d534(
    __args: *const MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_4547,
) -> ReduceResult {
    MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_4547::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_63c33(
    __args: *const MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_4547,
) -> ReduceResult {
    MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_4547::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_81b13(
    __args: *const MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_call_Lambda_4553,
) -> ReduceResult {
    MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_call_Lambda_4553::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_48e5a(
    __args: *const MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_call_Lambda_4553,
) -> ReduceResult {
    MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_call_Lambda_4553::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_19481(
    __args: *const MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_call_Lambda_4556,
) -> ReduceResult {
    MaglevReducer_MaglevGraphOptimizer_BuildFloat64Sign_Lambda_call_Lambda_4556::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_1fbe2(
    __args: *const MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_call_Lambda_4556,
) -> ReduceResult {
    MaglevReducer_MaglevGraphBuilder_BuildFloat64Sign_Lambda_call_Lambda_4556::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b8fe7(
    __args: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharAt_Lambda_6767,
) -> ReduceResult {
    MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharAt_Lambda_6767::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_1d815(
    __args: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharAt_Lambda_6767,
) -> ReduceResult {
    MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharAt_Lambda_6767::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_b040a(
    __args: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharAt_Lambda_6768,
) -> ReduceResult {
    MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharAt_Lambda_6768::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_546ab(
    __args: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharAt_Lambda_6768,
) -> ReduceResult {
    MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharAt_Lambda_6768::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_c46fb(
    __args: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharCodeAt_Lambda_6824,
) -> ReduceResult {
    MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharCodeAt_Lambda_6824::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_a85ac(
    __args: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharCodeAt_Lambda_6824,
) -> ReduceResult {
    MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharCodeAt_Lambda_6824::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_7a240(
    __args: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharCodeAt_Lambda_6825,
) -> ReduceResult {
    MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCharCodeAt_Lambda_6825::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_3aacf(
    __args: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharCodeAt_Lambda_6825,
) -> ReduceResult {
    MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCharCodeAt_Lambda_6825::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_65534(
    __args: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCodePointAt_Lambda_6873,
) -> ReduceResult {
    MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCodePointAt_Lambda_6873::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_4114b(
    __args: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCodePointAt_Lambda_6873,
) -> ReduceResult {
    MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCodePointAt_Lambda_6873::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_55087(
    __args: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCodePointAt_Lambda_6874,
) -> ReduceResult {
    MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeCodePointAt_Lambda_6874::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_c887c(
    __args: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCodePointAt_Lambda_6874,
) -> ReduceResult {
    MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeCodePointAt_Lambda_6874::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_8fe58(
    __args: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeSlice_Lambda_6907,
) -> *mut RootConstant {
    MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeSlice_Lambda_6907::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_7ef63(
    __args: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeSlice_Lambda_6907,
) -> *mut RootConstant {
    MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeSlice_Lambda_6907::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_e8564(
    __args: *const MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeSlice_Lambda_6908,
) -> ReduceResult {
    MaglevReducer_MaglevGraphBuilder_TryReduceStringPrototypeSlice_Lambda_6908::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_a478a(
    __args: *const MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeSlice_Lambda_6908,
) -> ReduceResult {
    MaglevReducer_MaglevGraphOptimizer_TryReduceStringPrototypeSlice_Lambda_6908::call(__args)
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
    __args: *const GetBufferSizeAndAlignmentFor_CanonicalValueType_Lambda,
    __args_2: usize,
    __args_3: i32,
) {
    GetBufferSizeAndAlignmentFor_CanonicalValueType_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_usize_i32_Lambda_ref_usize_ref_i32_ref_88_eaf9b(
    __args: *const GetBufferSizeAndAlignmentFor_ValueType_Lambda,
    __args_2: usize,
    __args_3: i32,
) {
    GetBufferSizeAndAlignmentFor_ValueType_Lambda::call(__args, __args_2, __args_3);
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
    __args: *mut __bind_front_t_member_448a,
    __args_2: *const TypeCanonicalizer_CanonicalType,
    __args_3: *const TypeCanonicalizer_CanonicalType,
) -> bool {
    __perfect_forward_impl___bind_front_op_2092::call_eb76(
        __args as *mut __perfect_forward_impl___bind_front_op_2092,
        __args_2,
        __args_3,
    )
}

#[inline]
pub unsafe fn __invoke_3bdb(
    __args: *mut __bind_front_t_member_4648,
    __args_2: CanonicalValueType,
    __args_3: CanonicalValueType,
) -> bool {
    __perfect_forward_impl___bind_front_op_7509::call_8482(
        __args as *mut __perfect_forward_impl___bind_front_op_7509,
        __args_2,
        __args_3,
    )
}

#[inline]
pub unsafe fn __invoke_d52c(__args: __convert_to_bool_equal_to, __args_2: monostate, __args_3: monostate) -> bool {
    __args.call_monostate_ref_monostate_ref(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_cfae(
    __args: __convert_to_bool_equal_to,
    __args_2: BinaryOperationHint,
    __args_3: BinaryOperationHint,
) -> bool {
    __args.call_e899(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_b750(
    __args: __convert_to_bool_equal_to,
    __args_2: CompareOperationHint,
    __args_3: CompareOperationHint,
) -> bool {
    __args.call_1fd5(__args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke___equal_to_ref_i8_ref_i8_ref___equal_to_ref_i8_ref_i8_ref_88_06f42(
    __args: __equal_to,
    __args_2: i8,
    __args_3: i8,
) -> bool {
    __args.call_i8_i8(__args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke___equal_to_ref_i8_ref_i8_ref___equal_to_ref_i8_ref_i8_ref_88_98e07(
    __args: __equal_to,
    __args_2: i8,
    __args_3: i8,
) -> bool {
    __args.call_i8_i8(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___equal_to_ref_i8_ref_u8_ref(__args: __equal_to, __args_2: i8, __args_3: u8) -> bool {
    __args.call_i8_u8(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___equal_to_ref_35e4(
    __args: __equal_to,
    __args_2: pair_const_Node_ptr_89b7,
    __args_3: pair_const_Node_ptr_89b7,
) -> bool {
    __args.call_2166(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___equal_to_ref_5510(
    __args: __equal_to,
    __args_2: *const __Cr_pair_const_Node_ptr_FieldInfo_6db4b,
    __args_3: *const __Cr_pair_const_Node_ptr_FieldInfo_6db4b,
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
pub unsafe fn __invoke___equal_to_ref_i32_ref_i32_ref(__args: __equal_to, __args_2: i32, __args_3: i32) -> bool {
    __args.call_i32_i32(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___equal_to_ref_u32_ref_u32_ref(__args: __equal_to, __args_2: u32, __args_3: u32) -> bool {
    __args.call_u32_u32(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___equal_to_ref_2736(__args: __equal_to, __args_2: usize, __args_3: usize) -> bool {
    __args.call_usize_usize(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___equal_to_ref_c7d8(__args: __equal_to, __args_2: MachineType, __args_3: MachineType) -> bool {
    __args.call_MachineType_MachineType(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___identity_ref_i8_ref(__args: __identity, __args_2: *mut i8) -> *mut i8 {
    __args.__Cr_call_i8_ref_i8_ref_const_29_48461(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_bool_ref(__args: __identity, __args_2: *const bool) -> *const bool {
    __args.call_bool_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_i8_ptr_ref(__args: __identity, __args_2: *const *const i8) -> *const *const i8 {
    __args.__Cr_call_i8_ptr_ref_i8_ptr_ref_const_29_878b3(__args_2)
}

#[inline]
pub unsafe fn __Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_c5b6f(
    __args: __identity,
    __args_2: *const u16,
) -> *const u16 {
    __args.__Cr_call_u16_ref_u16_ref_const_29_c2305(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_d986(
    __args: __identity,
    __args_2: *const *const HeapObjectHeader,
) -> *const *const HeapObjectHeader {
    __args.__Cr_call_HeapObjectHeader_ptr_ref_HeapObjectHeader_ptr_ref_const_29_300cb(__args_2)
}

#[inline]
pub unsafe fn __Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_10238(
    __args: __identity,
    __args_2: *const i32,
) -> *const i32 {
    __args.__Cr_call_i32_ref_i32_ref_const_29_d1993(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_0862(
    __args: __identity,
    __args_2: *const pair_const_usize_u32,
) -> *const pair_const_usize_u32 {
    __args.call_pair_const_usize_u32_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_a364(
    __args: __identity,
    __args_2: *const pair_const_void_ptr_const_void_ptr,
) -> *const pair_const_void_ptr_const_void_ptr {
    __args.call_0701(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_pair_i32_i32_ref(
    __args: __identity,
    __args_2: *const pair_i32_i32,
) -> *const pair_i32_i32 {
    __args.__Cr_call_pair_i32_i32_ref_pair_i32_i32_ref_const_29_fdb26(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_ab30(
    __args: __identity,
    __args_2: *const pair_i32_V8StackTraceId,
) -> *const pair_i32_V8StackTraceId {
    __args.call_pair_i32_V8StackTraceId_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_d81a(
    __args: __identity,
    __args_2: *const pair_span_const_u8_span_const_u8,
) -> *const pair_span_const_u8_span_const_u8 {
    __args.call_3524(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_93af(
    __args: __identity,
    __args_2: *const pair_span_const_u8_f2cd,
) -> *const pair_span_const_u8_f2cd {
    __args.call_1e00(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_6bbd(
    __args: __identity,
    __args_2: *const __Cr_pair_span_const_u8_member_5423f,
) -> *const __Cr_pair_span_const_u8_member_5423f {
    __args.__Cr_call_pair_span_const_u8_member_ref_pair_span_const_u8_member_ref_const_29_563fb(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_7b42(
    __args: __identity,
    __args_2: *const __Cr_pair_span_const_u8_member_1a949,
) -> *const __Cr_pair_span_const_u8_member_1a949 {
    __args.__Cr_call_pair_span_const_u8_member_ref_pair_span_const_u8_member_ref_const_29_bc360(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_95d9(
    __args: __identity,
    __args_2: *const __Cr_pair_span_const_u8_member_f376f,
) -> *const __Cr_pair_span_const_u8_member_f376f {
    __args.__Cr_call_pair_span_const_u8_member_ref_pair_span_const_u8_member_ref_const_29_5ad16(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_38ac(
    __args: __identity,
    __args_2: *const __Cr_pair_span_const_u8_member_220ec,
) -> *const __Cr_pair_span_const_u8_member_220ec {
    __args.__Cr_call_pair_span_const_u8_member_ref_pair_span_const_u8_member_ref_const_29_bf2e5(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_57d1(
    __args: __identity,
    __args_2: *const __Cr_pair_span_const_u8_member_1bc98,
) -> *const __Cr_pair_span_const_u8_member_1bc98 {
    __args.__Cr_call_pair_span_const_u8_member_ref_pair_span_const_u8_member_ref_const_29_f644b(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_f53b(
    __args: __identity,
    __args_2: *const __Cr_pair_span_const_u8_member_022b3,
) -> *const __Cr_pair_span_const_u8_member_022b3 {
    __args.__Cr_call_pair_span_const_u8_member_ref_pair_span_const_u8_member_ref_const_29_5ec1b(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_pair_u32_u32_ref(
    __args: __identity,
    __args_2: *const pair_u32_u32,
) -> *const pair_u32_u32 {
    __args.call_pair_u32_u32_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_724e(
    __args: __identity,
    __args_2: *const pair_const_Node_ptr_89b7,
) -> *const pair_const_Node_ptr_89b7 {
    __args.call_eeee(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_10ef(
    __args: __identity,
    __args_2: *const __Cr_pair_const_Node_ptr_FieldInfo_6db4b,
) -> *const __Cr_pair_const_Node_ptr_FieldInfo_6db4b {
    __args.call_b08b(__args_2)
}

#[inline]
pub unsafe fn __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_08364(
    __args: __identity,
    __args_2: *const string,
) -> *const string {
    __args.__Cr_call_string_ref_string_ref_const_29_21579(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_47ba(
    __args: __identity,
    __args_2: *const tuple_ValueNode_ptr_i32,
) -> *const tuple_ValueNode_ptr_i32 {
    __args.call_tuple_ValueNode_ptr_i32_ref(__args_2)
}

#[inline]
pub unsafe fn __Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_a63ef(
    __args: __identity,
    __args_2: *const u8,
) -> *const u8 {
    __args.__Cr_call_u8_ref_u8_ref_const_29_e24c5(__args_2)
}

#[inline]
pub unsafe fn __Cr___invoke___identity_ref_u32_ref___identity_ref_u32_ref_88_7eecb(
    __args: __identity,
    __args_2: *const u32,
) -> *const u32 {
    __args.__Cr_call_u32_ref_u32_ref_const_29_9bb7a(__args_2)
}

#[inline]
pub unsafe fn __Cr___invoke___identity_ref_usize_ref___identity_ref_usize_ref_88_5a6cc(
    __args: __identity,
    __args_2: *const usize,
) -> *const usize {
    __args.__Cr_call_usize_ref_usize_ref_const_29_fd476(__args_2)
}

#[inline]
pub unsafe fn __Cr___invoke___identity_ref_u16_ref___identity_ref_u16_ref_88_696ae(
    __args: __identity,
    __args_2: *const u16,
) -> *const u16 {
    __args.__Cr_call_u16_ref_u16_ref_const_29_ce735(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_MemoryRange_ref(
    __args: __identity,
    __args_2: *const MemoryRange,
) -> *const MemoryRange {
    __args.__Cr_call_MemoryRange_ref_MemoryRange_ref_const_29_d83fa(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_Builtin_ref(__args: __identity, __args_2: *const Builtin) -> *const Builtin {
    __args.call_Builtin_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_72fb(
    __args: __identity,
    __args_2: *const ContextWorklistPair,
) -> *const ContextWorklistPair {
    __args.__Cr_call_ContextWorklistPair_ref_ContextWorklistPair_ref_const_29_4a61c(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_ElementsKind_ref(
    __args: __identity,
    __args_2: *const ElementsKind,
) -> *const ElementsKind {
    __args.call_ElementsKind_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_3925(
    __args: __identity,
    __args_2: *const EmbeddedData_BuiltinLookupEntry,
) -> *const EmbeddedData_BuiltinLookupEntry {
    __args.call_BuiltinLookupEntry_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_e88b(
    __args: __identity,
    __args_2: *const ExternalPointerTag,
) -> *const ExternalPointerTag {
    __args.call_ExternalPointerTag_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_0201(
    __args: __identity,
    __args_2: *const SourcePositionTable_SourcePositionTuple,
) -> *const SourcePositionTable_SourcePositionTuple {
    __args.call_SourcePositionTuple_ref(__args_2)
}

#[inline]
pub unsafe fn __Cr___invoke___identity_ref_MapRef_ref___identity_ref_MapRef_ref_88_cad70(
    __args: __identity,
    __args_2: *const MapRef,
) -> *const MapRef {
    __args.__Cr_call_MapRef_ref_MapRef_ref_const_29_9d7b8(__args_2)
}

#[inline]
pub unsafe fn __Cr___invoke___identity_ref_UseInterval_ref___identity_ref_UseInterval_ref_88_21688(
    __args: __identity,
    __args_2: *const UseInterval,
) -> *const UseInterval {
    __args.__Cr_call_UseInterval_ref_UseInterval_ref_const_29_dec2a(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_OpIndex_ref(__args: __identity, __args_2: *const OpIndex) -> *const OpIndex {
    __args.call_OpIndex_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_05c9(
    __args: __identity,
    __args_2: *const *const BasicBlock,
) -> *const *const BasicBlock {
    __args.__Cr_call_BasicBlock_ptr_ref_BasicBlock_ptr_ref_const_29_9c202(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_8a92(
    __args: __identity,
    __args_2: *const TrappingInstructionData,
) -> *const TrappingInstructionData {
    __args.call_TrappingInstructionData_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_bb80(
    __args: __identity,
    __args_2: *const CanonicalValueType,
) -> *const CanonicalValueType {
    __args.call_CanonicalValueType_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_Entry_ref(
    __args: __identity,
    __args_2: *const DebugSideTable_Entry,
) -> *const DebugSideTable_Entry {
    __args.call_Entry_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_Value_ref(
    __args: __identity,
    __args_2: *const DebugSideTable_Entry_Value,
) -> *const DebugSideTable_Entry_Value {
    __args.call_Value_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_CanonicalType_ref(
    __args: __identity,
    __args_2: *const TypeCanonicalizer_CanonicalType,
) -> *const TypeCanonicalizer_CanonicalType {
    __args.call_CanonicalType_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_ValueType_ref(
    __args: __identity,
    __args_2: *const ValueType,
) -> *const ValueType {
    __args.call_ValueType_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_WasmMemory_ref(
    __args: __identity,
    __args_2: *const WasmMemory,
) -> *const WasmMemory {
    __args.call_WasmMemory_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_e382(
    __args: __identity,
    __args_2: *const WasmModuleBuilder_WasmDataSegment,
) -> *const WasmModuleBuilder_WasmDataSegment {
    __args.call_WasmDataSegment_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_Field_ref(
    __args: __identity,
    __args_2: *const DeserializerDescriptor_Field,
) -> *const DeserializerDescriptor_Field {
    __args.call_Field_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_SweepingState_ref(
    __args: __identity,
    __args_2: *mut SweepingState,
) -> *mut SweepingState {
    __args.call_SweepingState_ref(__args_2)
}

#[inline]
pub unsafe fn __Cr___invoke___identity_ref_BasePage_ptr_ref___identity_ref_BasePage_ptr_ref_88_e44a3(
    __args: __identity,
    __args_2: *mut *mut BasePage,
) -> *mut *mut BasePage {
    __args.__Cr_call_BasePage_ptr_ref_BasePage_ptr_ref_const_29_c3380(__args_2)
}

#[inline]
pub unsafe fn __Cr___invoke___identity_ref_BasePage_ptr_ref___identity_ref_BasePage_ptr_ref_88_ae617(
    __args: __identity,
    __args_2: *const *mut BasePage,
) -> *const *mut BasePage {
    __args.__Cr_call_BasePage_ptr_ref_BasePage_ptr_ref_const_29_f828d(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_085f(
    __args: __identity,
    __args_2: *mut BasicPersistent_MicrotaskQueue_1c92,
) -> *mut BasicPersistent_MicrotaskQueue_1c92 {
    __args.call_0507(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_Entry_ptr_ref(
    __args: __identity,
    __args_2: *const *mut FreeList_Entry,
) -> *const *mut FreeList_Entry {
    __args.call_Entry_ptr_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_HeapBase_ptr_ref(
    __args: __identity,
    __args_2: *mut *mut HeapBase,
) -> *mut *mut HeapBase {
    __args.__Cr_call_HeapBase_ptr_ref_HeapBase_ptr_ref_const_29_936fd(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_982f(
    __args: __identity,
    __args_2: *const *mut HeapObjectHeader,
) -> *const *mut HeapObjectHeader {
    __args.__Cr_call_HeapObjectHeader_ptr_ref_HeapObjectHeader_ptr_ref_const_29_fa50f(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_514a(
    __args: __identity,
    __args_2: *mut *mut MoveListener,
) -> *mut *mut MoveListener {
    __args.call_MoveListener_ptr_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_PreFinalizer_ref(
    __args: __identity,
    __args_2: *mut PreFinalizer,
) -> *mut PreFinalizer {
    __args.call_PreFinalizer_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_5801(
    __args: __identity,
    __args_2: *mut *mut StatsCollector_AllocationObserver,
) -> *mut *mut StatsCollector_AllocationObserver {
    __args.call_AllocationObserver_ptr_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_df39(
    __args: __identity,
    __args_2: *mut *mut Sweeper_SweepingOnMutatorThreadObserver,
) -> *mut *mut Sweeper_SweepingOnMutatorThreadObserver {
    __args.call_8589(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_f64_ref(__args: __identity, __args_2: *mut f64) -> *mut f64 {
    __args.call_f64_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_f32_ref(__args: __identity, __args_2: *mut f32) -> *mut f32 {
    __args.call_f32_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_Local_ref(
    __args: __identity,
    __args_2: *mut Worklist_Tagged_HeapObject_64_Local,
) -> *mut Worklist_Tagged_HeapObject_64_Local {
    __args.call_Local_ref(__args_2)
}

#[inline]
pub unsafe fn __Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_ec429(
    __args: __identity,
    __args_2: *mut i32,
) -> *mut i32 {
    __args.__Cr_call_i32_ref_i32_ref_const_29_ec92c(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_i32(__args: __identity, __args_2: *mut i32) -> *mut i32 {
    __args.call_i32(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_b7ce(
    __args: __identity,
    __args_2: *mut pair_i32_Node_ptr,
) -> *mut pair_i32_Node_ptr {
    __args.call_pair_i32_Node_ptr_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_0921(
    __args: __identity,
    __args_2: *mut pair_span_const_u8_span_const_u8,
) -> *mut pair_span_const_u8_span_const_u8 {
    __args.call_2995(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_c21d(
    __args: __identity,
    __args_2: *mut pair_span_const_u8_f2cd,
) -> *mut pair_span_const_u8_f2cd {
    __args.call_268e(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_5065(
    __args: __identity,
    __args_2: *mut pair_InstanceType_MapRef,
) -> *mut pair_InstanceType_MapRef {
    __args.call_pair_InstanceType_MapRef_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_6ae7(
    __args: __identity,
    __args_2: *mut pair_String16_5977,
) -> *mut pair_String16_5977 {
    __args.call_fe7a(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_de8c(
    __args: __identity,
    __args_2: *mut __Cr_pair_fn_void_ptr_b2c61,
) -> *mut __Cr_pair_fn_void_ptr_b2c61 {
    __args.__Cr_call_pair_fn_void_ptr_ref_pair_fn_void_ptr_ref_const_29_0b71b(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_5a70(
    __args: __identity,
    __args_2: *mut __Cr_pair_fn_void_ptr_77475,
) -> *mut __Cr_pair_fn_void_ptr_77475 {
    __args.__Cr_call_pair_fn_void_ptr_ref_pair_fn_void_ptr_ref_const_29_be7ab(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_599a(
    __args: __identity,
    __args_2: *mut __Cr_shared_ptr_BackingStore_908c5,
) -> *mut __Cr_shared_ptr_BackingStore_908c5 {
    __args.call_shared_ptr_BackingStore_ref(__args_2)
}

#[inline]
pub unsafe fn __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_27335(
    __args: __identity,
    __args_2: *mut string,
) -> *mut string {
    __args.__Cr_call_string_ref_string_ref_const_29_8b566(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_7291(
    __args: __identity,
    __args_2: *mut unique_ptr_array_PersistentNode_256,
) -> *mut unique_ptr_array_PersistentNode_256 {
    __args.call_72c4(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_dbfc(
    __args: __identity,
    __args_2: *mut unique_ptr_CpuProfile,
) -> *mut unique_ptr_CpuProfile {
    __args.call_unique_ptr_CpuProfile_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_9179(
    __args: __identity,
    __args_2: *mut unique_ptr_HeapSnapshot,
) -> *mut unique_ptr_HeapSnapshot {
    __args.call_unique_ptr_HeapSnapshot_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_7745(
    __args: __identity,
    __args_2: *mut unique_ptr_CompilationEventCallback,
) -> *mut unique_ptr_CompilationEventCallback {
    __args.call_bb3a(__args_2)
}

#[inline]
pub unsafe fn __Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_f37ee(
    __args: __identity,
    __args_2: *mut u8,
) -> *mut u8 {
    __args.__Cr_call_u8_ref_u8_ref_const_29_19c9f(__args_2)
}

#[inline]
pub unsafe fn __Cr___invoke___identity_ref_u32_ref___identity_ref_u32_ref_88_5c1ac(
    __args: __identity,
    __args_2: *mut u32,
) -> *mut u32 {
    __args.__Cr_call_u32_ref_u32_ref_const_29_e998e(__args_2)
}

#[inline]
pub unsafe fn __Cr___invoke___identity_ref_usize_ref___identity_ref_usize_ref_88_6c0b9(
    __args: __identity,
    __args_2: *mut usize,
) -> *mut usize {
    __args.__Cr_call_usize_ref_usize_ref_const_29_bcda7(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_a2c2(
    __args: __identity,
    __args_2: *mut MaybeLocal_Value,
) -> *mut MaybeLocal_Value {
    __args.call_MaybeLocal_Value_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_be5e(
    __args: __identity,
    __args_2: *mut AllocationCounter_AllocationObserverCounter,
) -> *mut AllocationCounter_AllocationObserverCounter {
    __args.call_AllocationObserverCounter_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_Cluster_ptr_ref(
    __args: __identity,
    __args_2: *mut *mut Cluster,
) -> *mut *mut Cluster {
    __args.call_Cluster_ptr_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_4b82(
    __args: __identity,
    __args_2: *mut ContextWorklistPair,
) -> *mut ContextWorklistPair {
    __args.__Cr_call_ContextWorklistPair_ref_ContextWorklistPair_ref_const_29_45644(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_SampleInfo_ref(
    __args: __identity,
    __args_2: *mut CpuProfile_SampleInfo,
) -> *mut CpuProfile_SampleInfo {
    __args.call_SampleInfo_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_Flag_ref(__args: __identity, __args_2: *mut Flag) -> *mut Flag {
    __args.call_Flag_ref(__args_2)
}

#[inline]
pub unsafe fn __Cr___invoke___identity_ref_CallbackData_ref___identity_ref_CallbackData_ref_88_2c9fa(
    __args: __identity,
    __args_2: *mut GCCallbacks_CallbackData,
) -> *mut GCCallbacks_CallbackData {
    __args.__Cr_call_CallbackData_ref_CallbackData_ref_const_29_a009e(__args_2)
}

#[inline]
pub unsafe fn __Cr___invoke___identity_ref_CallbackData_ref___identity_ref_CallbackData_ref_88_f05bd(
    __args: __identity,
    __args_2: *mut GCCallbacksInSafepoint_CallbackData,
) -> *mut GCCallbacksInSafepoint_CallbackData {
    __args.__Cr_call_CallbackData_ref_CallbackData_ref_const_29_f56f5(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_4609(
    __args: __identity,
    __args_2: *mut *mut GCRootsProvider,
) -> *mut *mut GCRootsProvider {
    __args.call_GCRootsProvider_ptr_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_d3b7(
    __args: __identity,
    __args_2: *mut *mut HeapObjectAllocationTracker,
) -> *mut *mut HeapObjectAllocationTracker {
    __args.call_3593(__args_2)
}

#[inline]
pub unsafe fn __Cr___invoke___identity_ref_Isolate_ptr_ref___identity_ref_Isolate_ptr_ref_88_e20ff(
    __args: __identity,
    __args_2: *mut *mut Isolate,
) -> *mut *mut Isolate {
    __args.__Cr_call_Isolate_ptr_ref_Isolate_ptr_ref_const_29_f3500(__args_2)
}

#[inline]
pub unsafe fn __Cr___invoke___identity_ref_Isolate_ptr_ref___identity_ref_Isolate_ptr_ref_88_4d063(
    __args: __identity,
    __args_2: *const *mut Isolate,
) -> *const *mut Isolate {
    __args.__Cr_call_Isolate_ptr_ref_Isolate_ptr_ref_const_29_cc07e(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_LargePage_ptr_ref(
    __args: __identity,
    __args_2: *mut *mut LargePage,
) -> *mut *mut LargePage {
    __args.call_LargePage_ptr_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_Job_ptr_ref(
    __args: __identity,
    __args_2: *mut *mut LazyCompileDispatcher_Job,
) -> *mut *mut LazyCompileDispatcher_Job {
    __args.call_Job_ptr_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_8441(
    __args: __identity,
    __args_2: *mut *mut LogEventListener,
) -> *mut *mut LogEventListener {
    __args.call_LogEventListener_ptr_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_MachineType_ref(
    __args: __identity,
    __args_2: *mut MachineType,
) -> *mut MachineType {
    __args.call_MachineType_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_6b83(
    __args: __identity,
    __args_2: *mut MemoryPool_PooledVirtualMemory,
) -> *mut MemoryPool_PooledVirtualMemory {
    __args.call_PooledVirtualMemory_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_dfc3(
    __args: __identity,
    __args_2: *mut *mut MutablePage,
) -> *mut *mut MutablePage {
    __args.call_MutablePage_ptr_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_eef7(__args: __identity, __args_2: *mut *mut NormalPage) -> *mut *mut NormalPage {
    __args.call_NormalPage_ptr_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_NormalPage_ptr(
    __args: __identity,
    __args_2: *mut *mut NormalPage,
) -> *mut *mut NormalPage {
    __args.call_NormalPage_ptr(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_PooledPage_ref(__args: __identity, __args_2: *mut PooledPage) -> *mut PooledPage {
    __args.call_PooledPage_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_7b8b(
    __args: __identity,
    __args_2: *mut *mut TurbofanCompilationJob,
) -> *mut *mut TurbofanCompilationJob {
    __args.call_TurbofanCompilationJob_ptr_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_Zone_ptr_ref(__args: __identity, __args_2: *mut *mut Zone) -> *mut *mut Zone {
    __args.call_Zone_ptr_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_CaseInfo_ref(__args: __identity, __args_2: *mut CaseInfo) -> *mut CaseInfo {
    __args.call_CaseInfo_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_a63b(
    __args: __identity,
    __args_2: *mut *mut GraphDecorator,
) -> *mut *mut GraphDecorator {
    __args.call_GraphDecorator_ptr_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_dd3c(
    __args: __identity,
    __args_2: *mut *mut Instruction,
) -> *mut *mut Instruction {
    __args.call_Instruction_ptr_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_31de(
    __args: __identity,
    __args_2: *mut InstructionOperand,
) -> *mut InstructionOperand {
    __args.__Cr_call_InstructionOperand_ref_InstructionOperand_ref_const_29_47599(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_e27e(
    __args: __identity,
    __args_2: *mut *mut InstructionScheduler_ScheduleGraphNode,
) -> *mut *mut InstructionScheduler_ScheduleGraphNode {
    __args.call_ScheduleGraphNode_ptr_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_LiveRange_ptr_ref(
    __args: __identity,
    __args_2: *mut *mut LiveRange,
) -> *mut *mut LiveRange {
    __args.call_LiveRange_ptr_ref(__args_2)
}

#[inline]
pub unsafe fn __Cr___invoke___identity_ref_MapRef_ref___identity_ref_MapRef_ref_88_e6321(
    __args: __identity,
    __args_2: *mut MapRef,
) -> *mut MapRef {
    __args.__Cr_call_MapRef_ref_MapRef_ref_const_29_9bbfc(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_MapRef(__args: __identity, __args_2: *mut MapRef) -> *mut MapRef {
    __args.call_MapRef(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_Node_ptr(__args: __identity, __args_2: *mut *mut Node) -> *mut *mut Node {
    __args.call_Node_ptr(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_cf37(__args: __identity, __args_2: *mut *mut ObjectData) -> *mut *mut ObjectData {
    __args.call_ObjectData_ptr_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_RpoNumber_ref(__args: __identity, __args_2: *mut RpoNumber) -> *mut RpoNumber {
    __args.call_RpoNumber_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_d7af(__args: __identity, __args_2: *mut *mut SpillRange) -> *mut *mut SpillRange {
    __args.call_SpillRange_ptr_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_516e(
    __args: __identity,
    __args_2: *mut *mut TopLevelLiveRange,
) -> *mut *mut TopLevelLiveRange {
    __args.call_TopLevelLiveRange_ptr_ref(__args_2)
}

#[inline]
pub unsafe fn __Cr___invoke___identity_ref_UseInterval_ref___identity_ref_UseInterval_ref_88_d0839(
    __args: __identity,
    __args_2: *mut UseInterval,
) -> *mut UseInterval {
    __args.__Cr_call_UseInterval_ref_UseInterval_ref_const_29_5164e(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_1045(
    __args: __identity,
    __args_2: *mut *mut UsePosition,
) -> *mut *mut UsePosition {
    __args.__Cr_call_UsePosition_ptr_ref_UsePosition_ptr_ref_const_29_e3b10(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_6b99(
    __args: __identity,
    __args_2: *const *mut UsePosition,
) -> *const *mut UsePosition {
    __args.__Cr_call_UsePosition_ptr_ref_UsePosition_ptr_ref_const_29_63a3f(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_Block_ptr_ref(
    __args: __identity,
    __args_2: *const *mut Block,
) -> *const *mut Block {
    __args.__Cr_call_Block_ptr_ref_Block_ptr_ref_const_29_45d2f(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_EffectHandler_ref(
    __args: __identity,
    __args_2: *mut EffectHandler,
) -> *mut EffectHandler {
    __args.call_EffectHandler_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_Case_ref(__args: __identity, __args_2: *mut SwitchOp_Case) -> *mut SwitchOp_Case {
    __args.call_Case_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_edfc(__args: __identity, __args_2: *mut *mut BasicBlock) -> *mut *mut BasicBlock {
    __args.__Cr_call_BasicBlock_ptr_ref_BasicBlock_ptr_ref_const_29_8ffa4(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_1492(
    __args: __identity,
    __args_2: *mut MaglevLoopPeelInfo,
) -> *mut MaglevLoopPeelInfo {
    __args.call_MaglevLoopPeelInfo_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_Node_ptr_ref(
    __args: __identity,
    __args_2: *mut *mut crate::src::maglev::maglev_ir::Node,
) -> *mut *mut crate::src::maglev::maglev_ir::Node {
    __args.__Cr_call_Node_ptr_ref_Node_ptr_ref_const_29_f7881(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_SpillSlotInfo_ref(
    __args: __identity,
    __args_2: *mut StraightForwardRegisterAllocator_SpillSlotInfo,
) -> *mut StraightForwardRegisterAllocator_SpillSlotInfo {
    __args.call_SpillSlotInfo_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_Tree_ptr_ref(__args: __identity, __args_2: *mut *mut Tree) -> *mut *mut Tree {
    __args.call_Tree_ptr_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_36d8(
    __args: __identity,
    __args_2: *mut WeakScriptHandle,
) -> *mut WeakScriptHandle {
    __args.call_WeakScriptHandle_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_CatchCase_ref(__args: __identity, __args_2: *mut CatchCase) -> *mut CatchCase {
    __args.call_CatchCase_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_WasmExport_ref(__args: __identity, __args_2: *mut WasmExport) -> *mut WasmExport {
    __args.call_WasmExport_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_Sampler_ptr_ref(
    __args: __identity,
    __args_2: *mut *mut Sampler,
) -> *mut *mut Sampler {
    __args.call_Sampler_ptr_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_String16_ref(__args: __identity, __args_2: *mut String16) -> *mut String16 {
    __args.call_String16_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_CachedScript_ref(
    __args: __identity,
    __args_2: *mut V8DebuggerAgentImpl_CachedScript,
) -> *mut V8DebuggerAgentImpl_CachedScript {
    __args.call_CachedScript_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_5643(
    __args: __identity,
    __args_2: *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask,
) -> *mut *mut V8HeapProfilerAgentImpl_HeapSnapshotTask {
    __args.call_HeapSnapshotTask_ptr_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_fn_ref(
    __args: __identity,
    __args_2: *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)>,
) -> *mut Option<unsafe fn(*mut crate::include::v8_isolate::Isolate)> {
    __args.call_fn_ref(__args_2)
}

#[inline]
pub unsafe fn __Cr___invoke___less_ref_i32_ref_i32_ref___less_ref_i32_ref_i32_ref_88_9db1b(
    __args: __less,
    __args_2: i32,
    __args_3: i32,
) -> bool {
    __args.call_i32_i32(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___less_ref_u8_ref_u8_ref(__args: __less, __args_2: u8, __args_3: u8) -> bool {
    __args.call_u8_u8(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___less_ref_usize_ref_usize_ref(__args: __less, __args_2: usize, __args_3: usize) -> bool {
    __args.call_usize_usize(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___less_ref_11fc(
    __args: __less,
    __args_2: SourcePositionTable_SourcePositionTuple,
    __args_3: SourcePositionTable_SourcePositionTuple,
) -> bool {
    __args.call_dee9(__args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke___less_ref_i32_ref_i32_ref___less_ref_i32_ref_i32_ref_88_15cfd(
    __args: __less,
    __args_2: i32,
    __args_3: i32,
) -> bool {
    __args.call_i32_i32(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___less_ref_i32_i32_ref(__args: __less, __args_2: i32, __args_3: i32) -> bool {
    __args.call_i32_i32(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___less_ref_48e2(__args: __less, __args_2: *mut ObjectData, __args_3: *const ObjectData) -> bool {
    __args.call_ObjectData_ptr_b499(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___less_ref_f25a(__args: __less, __args_2: *mut ObjectData, __args_3: *mut ObjectData) -> bool {
    __args.call_ObjectData_ptr_ObjectData_ptr(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___less_ref_62cb(__args: __less, __args_2: UseInterval, __args_3: UseInterval) -> bool {
    __args.call_UseInterval_UseInterval(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_1f66(
    __args: *mut __variant___value_visitor___convert_to_bool_equal_to,
    __args_2: __alt_0_monostate,
    __args_3: __alt_0_monostate,
) -> bool {
    __variant___value_visitor___convert_to_bool_equal_to::call_b1eb(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_e0ed(
    __args: *mut __variant___value_visitor___convert_to_bool_equal_to,
    __args_2: __alt_1_CompareOperationHint,
    __args_3: __alt_1_CompareOperationHint,
) -> bool {
    __variant___value_visitor___convert_to_bool_equal_to::call_2ac3(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_c78e(
    __args: *mut __variant___value_visitor___convert_to_bool_equal_to,
    __args_2: __alt_2_BinaryOperationHint,
    __args_3: __alt_2_BinaryOperationHint,
) -> bool {
    __variant___value_visitor___convert_to_bool_equal_to::call_aaba(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_fn_ref_6f4b(
    __args: Option<unsafe fn(usize, usize, usize, usize, usize) -> array_i8_108>,
    __args_2: impl__FormattedStringPart_i8_array_3188d,
    __args_3: FormattedStringPart_usize,
    __args_4: impl__FormattedStringPart_i8_array_4494f,
    __args_5: FormattedStringPart_usize,
    __args_6: impl__FormattedStringPart_i8_array_5c014,
) -> array_i8_108 {
    rt::known(__args)(
        rt::same_bytes(__args_2),
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
    )
}

#[inline]
pub unsafe fn __invoke_fn_ref_5856(
    __args: Option<unsafe fn(usize, usize, usize, usize, usize) -> array_i8_110>,
    __args_2: impl__FormattedStringPart_i8_array_c6431,
    __args_3: FormattedStringPart_usize,
    __args_4: impl__FormattedStringPart_i8_array_8ae2f,
    __args_5: FormattedStringPart_usize,
    __args_6: impl__FormattedStringPart_i8_array_5c014,
) -> array_i8_110 {
    rt::known(__args)(
        rt::same_bytes(__args_2),
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
    )
}

#[inline]
pub unsafe fn __invoke_fn_ref_03ac(
    __args: Option<unsafe fn(usize, usize) -> array_i8_34>,
    __args_2: impl__FormattedStringPart_i8_array_a4f1a,
    __args_3: FormattedStringPart_usize,
) -> array_i8_34 {
    rt::known(__args)(rt::same_bytes(__args_2), rt::same_bytes(__args_3))
}

#[inline]
pub unsafe fn __invoke_fn_ref_927d(
    __args: Option<unsafe fn(usize, u32) -> array_i8_38>,
    __args_2: impl__FormattedStringPart_i8_array_adb19,
    __args_3: FormattedStringPart_u32,
) -> array_i8_38 {
    rt::known(__args)(rt::same_bytes(__args_2), rt::same_bytes(__args_3))
}

#[inline]
pub unsafe fn __invoke_fn_ref_48c6(
    __args: Option<unsafe fn(usize, usize, usize, u32) -> array_i8_53>,
    __args_2: impl__FormattedStringPart_i8_array_ec7eb,
    __args_3: FormattedStringPart_usize,
    __args_4: impl__FormattedStringPart_i8_array_515a8,
    __args_5: FormattedStringPart_u32,
) -> array_i8_53 {
    rt::known(__args)(
        rt::same_bytes(__args_2),
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
    )
}

#[inline]
pub unsafe fn __invoke_fn_ref_5ee0(
    __args: Option<unsafe fn(usize, usize, usize) -> array_i8_56>,
    __args_2: impl__FormattedStringPart_i8_array_ec7eb,
    __args_3: FormattedStringPart_usize,
    __args_4: impl__FormattedStringPart_i8_array_19ae7,
) -> array_i8_56 {
    rt::known(__args)(rt::same_bytes(__args_2), rt::same_bytes(__args_3), rt::same_bytes(__args_4))
}

#[inline]
pub unsafe fn __invoke_fn_ref_a212(
    __args: Option<unsafe fn(usize, usize, usize) -> array_i8_58>,
    __args_2: impl__FormattedStringPart_i8_array_ec7eb,
    __args_3: FormattedStringPart_usize,
    __args_4: impl__FormattedStringPart_i8_array_c6431,
) -> array_i8_58 {
    rt::known(__args)(rt::same_bytes(__args_2), rt::same_bytes(__args_3), rt::same_bytes(__args_4))
}

#[inline]
pub unsafe fn __invoke_fn_ref_cde0(
    __args: Option<unsafe fn(usize, usize, usize) -> array_i8_73>,
    __args_2: impl__FormattedStringPart_i8_array_e1fce,
    __args_3: FormattedStringPart_usize,
    __args_4: impl__FormattedStringPart_i8_array_d0ffb,
) -> array_i8_73 {
    rt::known(__args)(rt::same_bytes(__args_2), rt::same_bytes(__args_3), rt::same_bytes(__args_4))
}

#[inline]
pub unsafe fn __invoke_fn_ref_8b1b(
    __args: Option<unsafe fn(usize, usize, usize, usize) -> array_i8_78>,
    __args_2: impl__FormattedStringPart_i8_array_2ff66,
    __args_3: FormattedStringPart_usize,
    __args_4: impl__FormattedStringPart_i8_array_22504,
    __args_5: FormattedStringPart_usize,
) -> array_i8_78 {
    rt::known(__args)(
        rt::same_bytes(__args_2),
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
    )
}

#[inline]
pub unsafe fn __invoke_fn_ref_4646(
    __args: Option<unsafe fn(usize, usize, usize, usize, usize) -> array_i8_93>,
    __args_2: impl__FormattedStringPart_i8_array_d024e,
    __args_3: FormattedStringPart_usize,
    __args_4: impl__FormattedStringPart_i8_array_60473,
    __args_5: FormattedStringPart_usize,
    __args_6: impl__FormattedStringPart_i8_array_5c014,
) -> array_i8_93 {
    rt::known(__args)(
        rt::same_bytes(__args_2),
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
    )
}

#[inline]
pub unsafe fn __invoke_identity_ref_ExitEdge_ref(
    __args: identity,
    __args_2: *const MaglevLoopPeeler_ExitEdge,
) -> *const MaglevLoopPeeler_ExitEdge {
    __args.call_ExitEdge_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke_identity_ref_isize_ref(__args: identity, __args_2: *mut isize) -> *mut isize {
    __args.call_isize_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke_identity_ref_ValueNode_ptr_ref(
    __args: identity,
    __args_2: *mut *mut ValueNode,
) -> *mut *mut ValueNode {
    __args.call_ValueNode_ptr_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke_less_ref_u32_u32_ref(__args: less, __args_2: u32, __args_3: u32) -> bool {
    __args.call_u32_u32_ref(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_logical_not_usize_ref_usize_ref(__args: logical_not_usize, __args_2: usize) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_less_ref_i32_ref_i32_ref(
    __args: crate::lib::__functional::ranges_operations::less,
    __args_2: i32,
    __args_3: i32,
) -> bool {
    __args.call_i32_ref_i32_ref(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_less_ref_i32_i32_ref(
    __args: crate::lib::__functional::ranges_operations::less,
    __args_2: i32,
    __args_3: i32,
) -> bool {
    __args.call_i32_i32_ref(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_less_ref_i32_i32(
    __args: crate::lib::__functional::ranges_operations::less,
    __args_2: i32,
    __args_3: i32,
) -> bool {
    __args.call_i32_i32(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_less_ref_isize_ref_isize_ref(
    __args: crate::lib::__functional::ranges_operations::less,
    __args_2: isize,
    __args_3: isize,
) -> bool {
    __args.call_isize_ref_isize_ref(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_fn_ref_1eb0(
    __args: Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle_JSArray>,
    __args_2: *mut Isolate,
    __args_3: *const FormattedValue,
) -> MaybeDirectHandle_JSArray {
    rt::known(__args)(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_fn_ref_6696(
    __args: Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle_String_>,
    __args_2: *mut Isolate,
    __args_3: *const FormattedValue,
) -> MaybeDirectHandle_String_ {
    rt::known(__args)(__args_2, __args_3)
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
pub unsafe fn __invoke_0d25(__args: LiveRangeOrdering, __args_2: *mut LiveRange, __args_3: *mut LiveRange) -> bool {
    __args.call(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_fb21(__args: LiveRangeOrdering, __args_2: *mut LiveRange, __args_3: *mut LiveRange) -> bool {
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
pub unsafe fn __invoke_7cc1(
    __args: *mut FirstLessThan_span_const_u8,
    __args_2: *const pair_span_const_u8_span_const_u8,
    __args_3: *mut pair_span_const_u8_span_const_u8,
) -> bool {
    FirstLessThan_span_const_u8::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_e187(
    __args: *mut FirstLessThan_span_const_u8,
    __args_2: *mut pair_span_const_u8_span_const_u8,
    __args_3: *const pair_span_const_u8_span_const_u8,
) -> bool {
    FirstLessThan_span_const_u8::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_d7ed(
    __args: *mut FirstLessThan_unique_ptr_DomainDispatcher,
    __args_2: *const pair_span_const_u8_f2cd,
    __args_3: *mut pair_span_const_u8_f2cd,
) -> bool {
    FirstLessThan_unique_ptr_DomainDispatcher::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_2f58(
    __args: *mut FirstLessThan_unique_ptr_DomainDispatcher,
    __args_2: *mut pair_span_const_u8_f2cd,
    __args_3: *const pair_span_const_u8_f2cd,
) -> bool {
    FirstLessThan_unique_ptr_DomainDispatcher::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_fn_ref_Heap_ptr_usize_usize_bool(
    __args: Option<unsafe fn(*mut Heap, usize, usize, bool)>,
    __args_2: *mut Heap,
    __args_3: usize,
    __args_4: usize,
    __args_5: bool,
) {
    rt::known(__args)(__args_2, __args_3, __args_4, __args_5);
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
pub unsafe fn __invoke_fn_ref_fd0b(
    __args: Option<unsafe fn(*mut MaglevAssembler, u8, u8, u8, usize, *mut Int32ToNumber)>,
    __args_2: *mut MaglevAssembler,
    __args_3: Register,
    __args_4: Register,
    __args_5: Register,
    __args_6: ZoneLabelRef,
    __args_7: *mut Int32ToNumber,
) {
    rt::known(__args)(
        __args_2,
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
        __args_7,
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
    __args_9: optional_Register,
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
pub unsafe fn __invoke_fn_ref_30c5(
    __args: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut CheckedObjectToIndex)>,
    __args_2: *mut MaglevAssembler,
    __args_3: Register,
    __args_4: Register,
    __args_5: ZoneLabelRef,
    __args_6: *mut CheckedObjectToIndex,
) {
    rt::known(__args)(__args_2, rt::same_bytes(__args_3), rt::same_bytes(__args_4), rt::same_bytes(__args_5), __args_6);
}

#[inline]
pub unsafe fn __invoke_fn_ref_6947(
    __args: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut IntPtrToNumber)>,
    __args_2: *mut MaglevAssembler,
    __args_3: Register,
    __args_4: Register,
    __args_5: ZoneLabelRef,
    __args_6: *mut IntPtrToNumber,
) {
    rt::known(__args)(__args_2, rt::same_bytes(__args_3), rt::same_bytes(__args_4), rt::same_bytes(__args_5), __args_6);
}

#[inline]
pub unsafe fn __invoke_fn_ref_7b6f(
    __args: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, *mut Uint32ToNumber)>,
    __args_2: *mut MaglevAssembler,
    __args_3: Register,
    __args_4: Register,
    __args_5: ZoneLabelRef,
    __args_6: *mut Uint32ToNumber,
) {
    rt::known(__args)(__args_2, rt::same_bytes(__args_3), rt::same_bytes(__args_4), rt::same_bytes(__args_5), __args_6);
}

#[inline]
pub unsafe fn __invoke_fn_ref_464b(
    __args: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>,
    __args_2: *mut MaglevAssembler,
    __args_3: Register,
    __args_4: Register,
    __args_5: ZoneLabelRef,
    __args_6: ZoneLabelRef,
) {
    rt::known(__args)(
        __args_2,
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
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
pub unsafe fn __invoke_fn_ref_f686(
    __args: Option<unsafe fn(*mut MaglevAssembler, u8, usize, usize)>,
    __args_2: *mut MaglevAssembler,
    __args_3: Register,
    __args_4: ZoneLabelRef,
    __args_5: ZoneLabelRef,
) {
    rt::known(__args)(__args_2, rt::same_bytes(__args_3), rt::same_bytes(__args_4), rt::same_bytes(__args_5));
}

#[inline]
pub unsafe fn __invoke_fn_ref_93d6(
    __args: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize)>,
    __args_2: *mut MaglevAssembler,
    __args_3: XMMRegister,
    __args_4: Register,
    __args_5: ZoneLabelRef,
) {
    rt::known(__args)(__args_2, rt::same_bytes(__args_3), rt::same_bytes(__args_4), rt::same_bytes(__args_5));
}

#[inline]
pub unsafe fn __invoke_fn_ref_b436(
    __args: Option<unsafe fn(*mut MaglevAssembler, u8, u8, usize, usize)>,
    __args_2: *mut MaglevAssembler,
    __args_3: XMMRegister,
    __args_4: Register,
    __args_5: ZoneLabelRef,
    __args_6: ZoneLabelRef,
) {
    rt::known(__args)(
        __args_2,
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
    );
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
pub unsafe fn __invoke_fn_ref_5b20(
    __args: Option<unsafe fn(*mut MaglevAssembler, *mut CheckDerivedConstructResult)>,
    __args_2: *mut MaglevAssembler,
    __args_3: *mut CheckDerivedConstructResult,
) {
    rt::known(__args)(__args_2, __args_3);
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
pub unsafe fn __invoke_fn_ref_c50b(
    __args: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotCallable)>,
    __args_2: *mut MaglevAssembler,
    __args_3: *mut ThrowIfNotCallable,
) {
    rt::known(__args)(__args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_fn_ref_1559(
    __args: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowIfNotSuperConstructor)>,
    __args_2: *mut MaglevAssembler,
    __args_3: *mut ThrowIfNotSuperConstructor,
) {
    rt::known(__args)(__args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_fn_ref_a4e6(
    __args: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowReferenceErrorIfTdzHole)>,
    __args_2: *mut MaglevAssembler,
    __args_3: *mut ThrowReferenceErrorIfTdzHole,
) {
    rt::known(__args)(__args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_fn_ref_6009(
    __args: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperAlreadyCalledIfNotTdzHole)>,
    __args_2: *mut MaglevAssembler,
    __args_3: *mut ThrowSuperAlreadyCalledIfNotTdzHole,
) {
    rt::known(__args)(__args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_fn_ref_f105(
    __args: Option<unsafe fn(*mut MaglevAssembler, *mut ThrowSuperNotCalledIfTdzHole)>,
    __args_2: *mut MaglevAssembler,
    __args_3: *mut ThrowSuperNotCalledIfTdzHole,
) {
    rt::known(__args)(__args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_fn_ref_e777(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, TrustedPointerTag)>,
    __args_2: *mut MaglevAssembler,
    __args_3: ZoneLabelRef,
    __args_4: Register,
    __args_5: i32,
    __args_6: Register,
    __args_7: RegisterSnapshot,
    __args_8: TrustedPointerTag,
) {
    rt::known(__args)(
        __args_2,
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        __args_5,
        rt::same_bytes(__args_6),
        __args_7,
        __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_fn_ref_1b32(
    __args: Option<
        unsafe fn(*mut MaglevAssembler, usize, u8, i32, u8, RegisterSnapshot, MaglevAssembler_ValueIsCompressed),
    >,
    __args_2: *mut MaglevAssembler,
    __args_3: ZoneLabelRef,
    __args_4: Register,
    __args_5: i32,
    __args_6: Register,
    __args_7: RegisterSnapshot,
    __args_8: MaglevAssembler_ValueIsCompressed,
) {
    rt::known(__args)(
        __args_2,
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        __args_5,
        rt::same_bytes(__args_6),
        __args_7,
        __args_8,
    );
}

#[inline]
pub unsafe fn __invoke_fn_ref_031d(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, u8, *mut MaybeGrowFastElements)>,
    __args_2: *mut MaglevAssembler,
    __args_3: ZoneLabelRef,
    __args_4: Register,
    __args_5: Register,
    __args_6: Register,
    __args_7: *mut MaybeGrowFastElements,
) {
    rt::known(__args)(
        __args_2,
        rt::same_bytes(__args_3),
        rt::same_bytes(__args_4),
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
        __args_7,
    );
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
pub unsafe fn __invoke_fn_ref_9fe0(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, *mut Int32ModulusWithOverflow)>,
    __args_2: *mut MaglevAssembler,
    __args_3: ZoneLabelRef,
    __args_4: Register,
    __args_5: Register,
    __args_6: *mut Int32ModulusWithOverflow,
) {
    rt::known(__args)(__args_2, rt::same_bytes(__args_3), rt::same_bytes(__args_4), rt::same_bytes(__args_5), __args_6);
}

#[inline]
pub unsafe fn __invoke_fn_ref_1e3f(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, u8, u8, RegisterSnapshot)>,
    __args_2: *mut MaglevAssembler,
    __args_3: ZoneLabelRef,
    __args_4: Register,
    __args_5: Register,
    __args_6: RegisterSnapshot,
) {
    rt::known(__args)(__args_2, rt::same_bytes(__args_3), rt::same_bytes(__args_4), rt::same_bytes(__args_5), __args_6);
}

#[inline]
pub unsafe fn __invoke_fn_ref_8979(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32DivideWithOverflow)>,
    __args_2: *mut MaglevAssembler,
    __args_3: ZoneLabelRef,
    __args_4: Register,
    __args_5: *mut Int32DivideWithOverflow,
) {
    rt::known(__args)(__args_2, rt::same_bytes(__args_3), rt::same_bytes(__args_4), __args_5);
}

#[inline]
pub unsafe fn __invoke_fn_ref_6521(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, u8, *mut Int32ModulusWithOverflow)>,
    __args_2: *mut MaglevAssembler,
    __args_3: ZoneLabelRef,
    __args_4: Register,
    __args_5: *mut Int32ModulusWithOverflow,
) {
    rt::known(__args)(__args_2, rt::same_bytes(__args_3), rt::same_bytes(__args_4), __args_5);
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
pub unsafe fn __invoke_fn_ref_5d68(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, *mut LoadDictionaryField, u8, u8, u8)>,
    __args_2: *mut MaglevAssembler,
    __args_3: ZoneLabelRef,
    __args_4: *mut LoadDictionaryField,
    __args_5: Register,
    __args_6: Register,
    __args_7: Register,
) {
    rt::known(__args)(
        __args_2,
        rt::same_bytes(__args_3),
        __args_4,
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
        rt::same_bytes(__args_7),
    );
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

#[inline]
pub unsafe fn __invoke_fn_ref_f324(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, *mut ReduceInterruptBudgetForLoop, u8, u8, u32)>,
    __args_2: *mut MaglevAssembler,
    __args_3: ZoneLabelRef,
    __args_4: *mut ReduceInterruptBudgetForLoop,
    __args_5: Register,
    __args_6: Register,
    __args_7: FeedbackSlot,
) {
    rt::known(__args)(
        __args_2,
        rt::same_bytes(__args_3),
        __args_4,
        rt::same_bytes(__args_5),
        rt::same_bytes(__args_6),
        rt::same_bytes(__args_7),
    );
}

#[inline]
pub unsafe fn __invoke_fn_ref_a3eb(
    __args: Option<unsafe fn(*mut MaglevAssembler, usize, usize, u8)>,
    __args_2: *mut MaglevAssembler,
    __args_3: ZoneLabelRef,
    __args_4: ZoneLabelRef,
    __args_5: Register,
) {
    rt::known(__args)(__args_2, rt::same_bytes(__args_3), rt::same_bytes(__args_4), rt::same_bytes(__args_5));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_f64_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_f32_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_string_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_8360 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_6dfc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_b309 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_ca8b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_db5c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_2ce7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_852d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_usize_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_Handle_Object_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_MaybeDirectHandle_JSArray_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_MaybeDirectHandle_String__0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_MaybeHandle_Map_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_TNode_Boolean_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_TNode_Object_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_TNode_String__0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_TNode_UintPtrT_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_TNode_Number_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_TNode_Word32T_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_Tagged_Smi_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_CallDescriptor_ptr_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_Type_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_V_Word32_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_BasicBlock_ptr_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_void_ptr_0 {
    pub _empty: u8,
}

impl __invoke_void_return_wrapper_bool_0 {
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
    pub unsafe fn __call_Lambda_ref_397b(
        __args: *mut TypeInferenceReducer_5838_Analyze_Lambda,
        __args_2: *mut ostream,
        __args_3: *const Graph,
        __args_4: OpIndex,
    ) -> bool {
        __invoke_Lambda_ref_082f(__args, __args_2, __args_3, __args_4)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_4424(
        __args: *mut TypeInferenceReducer_7c92_Analyze_Lambda,
        __args_2: *mut ostream,
        __args_3: *const Graph,
        __args_4: OpIndex,
    ) -> bool {
        __invoke_Lambda_ref_5715(__args, __args_2, __args_3, __args_4)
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
        __args_2: DirectHandle_String_,
        __args_3: DirectHandle_Object,
        __args_4: ScopeIterator_ScopeType,
    ) -> bool {
        __invoke_Lambda_ref_ebb1(__args, __args_2, __args_3, __args_4)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_3f79(
        __args: *mut ScopeIterator_GetVariableInfo_Lambda,
        __args_2: DirectHandle_String_,
        __args_3: DirectHandle_Object,
        __args_4: ScopeIterator_ScopeType,
    ) -> bool {
        __invoke_Lambda_ref_e2a6(__args, __args_2, __args_3, __args_4)
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_e6c6(
        __args: *mut ScopeIterator_ScopeObject_Lambda,
        __args_2: DirectHandle_String_,
        __args_3: DirectHandle_Object,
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
    pub unsafe fn __call_Lambda_ref_const_i8_ptr(
        __args: *mut AvailableNumberingSystems_Lambda_2349,
        __args_2: *const i8,
    ) -> bool {
        __Cr___invoke_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_88_e5c38(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_fn_ref_const_i8_ptr(
        __args: Option<unsafe fn(*const i8) -> bool>,
        __args_2: *const i8,
    ) -> bool {
        __invoke_fn_ref_const_i8_ptr(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_fn_ref_InstanceType(
        __args: Option<unsafe fn(InstanceType) -> bool>,
        __args_2: InstanceType,
    ) -> bool {
        __invoke_fn_ref_InstanceType(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __call_fn_ref_VariableMode(
        __args: Option<unsafe fn(VariableMode) -> bool>,
        __args_2: VariableMode,
    ) -> bool {
        __invoke_fn_ref_VariableMode(__args, __args_2)
    }
}

impl __invoke_void_return_wrapper_f64_0 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_eee41(
        __args: *mut FloatOperationTyper_64_Add_Lambda,
        __args_2: f64,
        __args_3: f64,
    ) -> f64 {
        __Cr___invoke_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_88_617e3(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_23c09(
        __args: *mut FloatOperationTyper_64_Subtract_Lambda,
        __args_2: f64,
        __args_3: f64,
    ) -> f64 {
        __Cr___invoke_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_88_1cf95(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_45e38(
        __args: *mut FloatOperationTyper_64_Multiply_Lambda,
        __args_2: f64,
        __args_3: f64,
    ) -> f64 {
        __Cr___invoke_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_88_482a0(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_86b3a(
        __args: *mut FloatOperationTyper_64_Divide_Lambda,
        __args_2: f64,
        __args_3: f64,
    ) -> f64 {
        __Cr___invoke_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_88_72048(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_55d9d(
        __args: *mut FloatOperationTyper_64_Min_Lambda,
        __args_2: f64,
        __args_3: f64,
    ) -> f64 {
        __Cr___invoke_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_88_cfa71(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_4d253(
        __args: *mut FloatOperationTyper_64_Max_Lambda,
        __args_2: f64,
        __args_3: f64,
    ) -> f64 {
        __Cr___invoke_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_88_cfbae(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_bf284(
        __args: *mut FloatOperationTyper_64_Power_Lambda,
        __args_2: f64,
        __args_3: f64,
    ) -> f64 {
        __Cr___invoke_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_88_dcbff(__args, __args_2, __args_3)
    }
}

impl __invoke_void_return_wrapper_f32_0 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_341_a08b4(
        __args: *mut FloatOperationTyper_32_Add_Lambda,
        __args_2: f32,
        __args_3: f32,
    ) -> f32 {
        __Cr___invoke_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_88_d7a09(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_341_d662c(
        __args: *mut FloatOperationTyper_32_Subtract_Lambda,
        __args_2: f32,
        __args_3: f32,
    ) -> f32 {
        __Cr___invoke_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_88_932de(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_341_c9964(
        __args: *mut FloatOperationTyper_32_Multiply_Lambda,
        __args_2: f32,
        __args_3: f32,
    ) -> f32 {
        __Cr___invoke_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_88_005c3(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_341_c3046(
        __args: *mut FloatOperationTyper_32_Divide_Lambda,
        __args_2: f32,
        __args_3: f32,
    ) -> f32 {
        __Cr___invoke_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_88_40e5c(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_341_7c0c1(
        __args: *mut FloatOperationTyper_32_Min_Lambda,
        __args_2: f32,
        __args_3: f32,
    ) -> f32 {
        __Cr___invoke_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_88_eef05(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_341_e8916(
        __args: *mut FloatOperationTyper_32_Max_Lambda,
        __args_2: f32,
        __args_3: f32,
    ) -> f32 {
        __Cr___invoke_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_88_f9f19(__args, __args_2, __args_3)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_341_d0fca(
        __args: *mut FloatOperationTyper_32_Power_Lambda,
        __args_2: f32,
        __args_3: f32,
    ) -> f32 {
        __Cr___invoke_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_88_e3057(__args, __args_2, __args_3)
    }
}

impl __invoke_void_return_wrapper_string_0 {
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

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_341_29cb7(
        ret: *mut string,
        __args: *mut GetKeywordValuesFromLocale_Collator_Lambda,
        __args_2: *const i8,
    ) {
        __Cr___invoke_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_88_8ed3b(ret, __args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_341_d0617(
        ret: *mut string,
        __args: *mut GetKeywordValuesFromLocale_Calendar_Lambda,
        __args_2: *const i8,
    ) {
        __Cr___invoke_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_88_31af7(ret, __args, __args_2);
    }
}

impl __invoke_void_return_wrapper_8360 {
    #[inline]
    pub unsafe fn __call_Lambda_ref_string_view(
        ret: *mut result_c981,
        __args: *mut ToTemporalDurationRust_Lambda_2305,
        __args_2: string_view,
    ) {
        __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_08536(ret, __args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_u16string_view(
        ret: *mut result_c981,
        __args: *mut ToTemporalDurationRust_Lambda_2309,
        __args_2: u16string_view,
    ) {
        __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_1cb50(ret, __args, __args_2);
    }
}

impl __invoke_void_return_wrapper_6dfc {
    #[inline]
    pub unsafe fn __call_Lambda_ref_string_view(
        ret: *mut result_unique_ptr_Instant_TemporalError,
        __args: *mut ToTemporalInstant_Lambda_2402,
        __args_2: string_view,
    ) {
        __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_a8293(ret, __args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_u16string_view(
        ret: *mut result_unique_ptr_Instant_TemporalError,
        __args: *mut ToTemporalInstant_Lambda_2406,
        __args_2: u16string_view,
    ) {
        __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_644c9(ret, __args, __args_2);
    }
}

impl __invoke_void_return_wrapper_b309 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_string_view_Lambda_ref_string_view_ref_341_03296(
        ret: *mut result_d01c,
        __args: *mut ToTemporalDate_Lambda_2640,
        __args_2: string_view,
    ) {
        __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_fca50(ret, __args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_341_2b1a4(
        ret: *mut result_d01c,
        __args: *mut ToTemporalDate_Lambda_2644,
        __args_2: u16string_view,
    ) {
        __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_d934c(ret, __args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_string_view_Lambda_ref_string_view_ref_341_9c43c(
        ret: *mut result_d01c,
        __args: *mut ToTemporalYearMonth_Lambda_2861,
        __args_2: string_view,
    ) {
        __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_5a984(ret, __args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_341_48980(
        ret: *mut result_d01c,
        __args: *mut ToTemporalYearMonth_Lambda_2865,
        __args_2: u16string_view,
    ) {
        __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_e9c58(ret, __args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_string_view_Lambda_ref_string_view_ref_341_7bbab(
        ret: *mut result_d01c,
        __args: *mut ToTemporalMonthDay_Lambda_3138,
        __args_2: string_view,
    ) {
        __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_78f1f(ret, __args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_341_682e5(
        ret: *mut result_d01c,
        __args: *mut ToTemporalMonthDay_Lambda_3142,
        __args_2: u16string_view,
    ) {
        __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_d6e45(ret, __args, __args_2);
    }
}

impl __invoke_void_return_wrapper_ca8b {
    #[inline]
    pub unsafe fn __call_Lambda_ref_string_view(
        ret: *mut result_a482,
        __args: *mut ToTemporalDateTime_Lambda_2760,
        __args_2: string_view,
    ) {
        __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_2064f(ret, __args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_u16string_view(
        ret: *mut result_a482,
        __args: *mut ToTemporalDateTime_Lambda_2764,
        __args_2: u16string_view,
    ) {
        __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_e3f23(ret, __args, __args_2);
    }
}

impl __invoke_void_return_wrapper_db5c {
    #[inline]
    pub unsafe fn __call_Lambda_ref_string_view(
        ret: *mut result_03af,
        __args: *mut ToTemporalZonedDateTime_Lambda_3024,
        __args_2: string_view,
    ) {
        __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_47e64(ret, __args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_u16string_view(
        ret: *mut result_03af,
        __args: *mut ToTemporalZonedDateTime_Lambda_3029,
        __args_2: u16string_view,
    ) {
        __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_bac2b(ret, __args, __args_2);
    }
}

impl __invoke_void_return_wrapper_2ce7 {
    #[inline]
    pub unsafe fn __call_Lambda_ref_string_view(
        ret: *mut result_a136,
        __args: *mut ToTemporalTime_Lambda_2508,
        __args_2: string_view,
    ) {
        __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_a5803(ret, __args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_u16string_view(
        ret: *mut result_a136,
        __args: *mut ToTemporalTime_Lambda_2512,
        __args_2: u16string_view,
    ) {
        __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_7f9f5(ret, __args, __args_2);
    }
}

impl __invoke_void_return_wrapper_852d {
    #[inline]
    pub unsafe fn __call_Lambda_ref_string_view(
        ret: *mut result_OwnedRelativeTo_TemporalError,
        __args: *mut GetTemporalRelativeToOptionHandleUndefined_Lambda_3399,
        __args_2: string_view,
    ) {
        __Cr___invoke_Lambda_ref_string_view_Lambda_ref_string_view_ref_88_c0154(ret, __args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_u16string_view(
        ret: *mut result_OwnedRelativeTo_TemporalError,
        __args: *mut GetTemporalRelativeToOptionHandleUndefined_Lambda_3404,
        __args_2: u16string_view,
    ) {
        __Cr___invoke_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_88_a85fc(ret, __args, __args_2);
    }
}

impl __invoke_void_return_wrapper_Handle_Object_0 {
    #[inline]
    pub unsafe fn __call_Lambda_ref(
        __args: *mut AccessInfoFactory_ComputeAccessorDescriptorAccessInfo_Lambda,
    ) -> Handle_Object {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_f5ecb(__args)
    }
}

impl __invoke_void_return_wrapper_MaybeDirectHandle_JSArray_0 {
    #[inline]
    pub unsafe fn __call_fn_ref_0aba(
        __args: Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle_JSArray>,
        __args_2: *mut Isolate,
        __args_3: *const FormattedValue,
    ) -> MaybeDirectHandle_JSArray {
        __invoke_fn_ref_1eb0(__args, __args_2, __args_3)
    }
}

impl __invoke_void_return_wrapper_MaybeDirectHandle_String__0 {
    #[inline]
    pub unsafe fn __call_fn_ref_c75f(
        __args: Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle_String_>,
        __args_2: *mut Isolate,
        __args_3: *const FormattedValue,
    ) -> MaybeDirectHandle_String_ {
        __invoke_fn_ref_6696(__args, __args_2, __args_3)
    }
}

impl __invoke_void_return_wrapper_MaybeHandle_Map_0 {
    #[inline]
    pub unsafe fn __call_Lambda_ref_Handle_Map(
        __args: *mut KeyedStoreIC_UpdateStoreElement_Lambda,
        __args_2: Handle_Map,
    ) -> MaybeHandle_Map {
        __invoke_Lambda_ref_Handle_Map(__args, __args_2)
    }
}

impl __invoke_void_return_wrapper_TNode_Boolean_0 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_e6d55(
        __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2120,
        __args_2: TNode_Number,
    ) -> TNode_Boolean {
        __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_71249(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_93b89(
        __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2124,
        __args_2: TNode_Number,
    ) -> TNode_Boolean {
        __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_3b1ef(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_9eb59(
        __args: *mut JSCallReducerAssembler_ForZeroUntil_Lambda_305,
        __args_2: TNode_Number,
    ) -> TNode_Boolean {
        __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_a15a5(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_dc1e0(
        __args: *mut JSCallReducerAssembler_Forever_Lambda,
        __args_2: TNode_Number,
    ) -> TNode_Boolean {
        __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_fea99(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_dbbce(
        __args: *mut JSCallReducerAssembler_For1ZeroUntil_Lambda_389,
        __args_2: TNode_Number,
    ) -> TNode_Boolean {
        __Cr___invoke_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_88_33397(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_3095d(
        __args: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4339,
    ) -> TNode_Boolean {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_9246a(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_ac22c(
        __args: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4340,
    ) -> TNode_Boolean {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_69745(__args)
    }
}

impl __invoke_void_return_wrapper_TNode_Object_0 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_783d1(
        __args: *mut JSGraphAssembler_JSCallRuntime1_Lambda,
    ) -> TNode_Object {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_52c8c(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_74fc0(
        __args: *mut JSGraphAssembler_JSCallRuntime2_Lambda,
    ) -> TNode_Object {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_e680a(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_6e237(
        __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1497,
    ) -> TNode_Object {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_cbecf(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_b6214(
        __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_2011,
    ) -> TNode_Object {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_92731(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_3885b(
        __args: *mut JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5892,
    ) -> TNode_Object {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_c1ab7(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_49737(
        __args: *mut JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5901,
    ) -> TNode_Object {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_1ed53(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_3ba9b(
        __args: *mut PromiseBuiltinReducerAssembler_CallPromiseExecutor_Lambda,
    ) -> TNode_Object {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_2bd3b(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_b7276(
        __args: *mut PromiseBuiltinReducerAssembler_CallPromiseReject_Lambda,
    ) -> TNode_Object {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_94eb4(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_eeaf3(
        __args: *mut JSCallReducerAssembler_JSCall2_Lambda,
    ) -> TNode_Object {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_d46fd(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_eb770(
        __args: *mut JSCallReducerAssembler_JSCall3_Lambda,
    ) -> TNode_Object {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_dbbfb(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_433ee(
        __args: *mut JSCallReducerAssembler_JSCall4_Lambda,
    ) -> TNode_Object {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_623f9(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_e76c6(
        __args: *mut JSCallReducerAssembler_CopyNode_Lambda,
    ) -> TNode_Object {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_3ca06(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_a08d7(
        __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_1665,
    ) -> TNode_Object {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_515fe(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_175df(
        __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_1666,
    ) -> TNode_Object {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_ebab9(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_2ada4(
        __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1670,
    ) -> TNode_Object {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_e858d(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_bd4a0(
        __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1680,
    ) -> TNode_Object {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_52d76(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_43d12(
        __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1685,
    ) -> TNode_Object {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_4ec1e(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_42256(
        __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1689,
    ) -> TNode_Object {
        TNode_Object::new_Number(__Cr___invoke_Lambda_ref_Lambda_ref_88_a344e(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_7827c(
        __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1694,
    ) -> TNode_Object {
        TNode_Object::new_Number(__Cr___invoke_Lambda_ref_Lambda_ref_88_5f3b7(__args))
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_860f8(
        __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1703,
    ) -> TNode_Object {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_e19dd(__args)
    }
}

impl __invoke_void_return_wrapper_TNode_String__0 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_84593(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1252,
    ) -> TNode_String_ {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_a84a2(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_69bf9(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1253,
    ) -> TNode_String_ {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_8f8c0(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_bcc22(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1255,
    ) -> TNode_String_ {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_ebc4a(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_e7066(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1261,
    ) -> TNode_String_ {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_6d877(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_85218(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1326,
    ) -> TNode_String_ {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_f623f(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_7f2e4(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1327,
    ) -> TNode_String_ {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_ffca1(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_4f15a(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1368,
    ) -> TNode_String_ {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_98ffa(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_a21c0(
        __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1369,
    ) -> TNode_String_ {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_db856(__args)
    }
}

impl __invoke_void_return_wrapper_TNode_UintPtrT_0 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_8c61f(
        __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_629,
    ) -> TNode_UintPtrT {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_79e64(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_3da38(
        __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_678,
    ) -> TNode_UintPtrT {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_b49aa(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_32d72(
        __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_693,
    ) -> TNode_UintPtrT {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_e5a78(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_39a17(
        __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_694,
    ) -> TNode_UintPtrT {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_287ac(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_65957(
        __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_700,
    ) -> TNode_UintPtrT {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_7e0eb(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_0e66a(
        __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_713,
    ) -> TNode_UintPtrT {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_19824(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_23489(
        __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_718,
    ) -> TNode_UintPtrT {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_393ba(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_c95b5(
        __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_724,
    ) -> TNode_UintPtrT {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_ea66f(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_2b91b(
        __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_741,
    ) -> TNode_UintPtrT {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_b7264(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_7898d(
        __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_746,
    ) -> TNode_UintPtrT {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_e25b7(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_bc707(
        __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_752,
    ) -> TNode_UintPtrT {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_94997(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_6a6ec(
        __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_758,
    ) -> TNode_UintPtrT {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_f172a(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_54436(
        __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_773,
    ) -> TNode_UintPtrT {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_ab2ce(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_de03b(
        __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_800,
    ) -> TNode_UintPtrT {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_11559(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_45f8c(
        __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_814,
    ) -> TNode_UintPtrT {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_02849(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_c2d5c(
        __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_815,
    ) -> TNode_UintPtrT {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_0a9fe(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_6ff5d(
        __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_837,
    ) -> TNode_UintPtrT {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_68039(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_5968d(
        __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_850,
    ) -> TNode_UintPtrT {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_b6fdd(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_4bed1(
        __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_854,
    ) -> TNode_UintPtrT {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_274e2(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_a22da(
        __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_860,
    ) -> TNode_UintPtrT {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_87939(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_5f09b(
        __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_877,
    ) -> TNode_UintPtrT {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_ba8db(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_adab2(
        __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_881,
    ) -> TNode_UintPtrT {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_c4211(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_c9f4b(
        __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_887,
    ) -> TNode_UintPtrT {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_c64a0(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_65a35(
        __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_893,
    ) -> TNode_UintPtrT {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_232f7(__args)
    }
}

impl __invoke_void_return_wrapper_TNode_Number_0 {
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
        TNode_Number::new_Smi(__Cr___invoke_Lambda_ref_Lambda_ref_88_316dd(__args))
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
        TNode_Number::new_Smi(__Cr___invoke_Lambda_ref_Lambda_ref_88_a6e09(__args))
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
        TNode_Number::new_Smi(__Cr___invoke_Lambda_ref_Lambda_ref_88_e9a66(__args))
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

impl __invoke_void_return_wrapper_TNode_Word32T_0 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_c2197(
        __args: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_927,
    ) -> TNode_Word32T {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_e3770(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_ef6f2(
        __args: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_939,
    ) -> TNode_Word32T {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_98938(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_ff000(
        __args: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_958,
    ) -> TNode_Word32T {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_0a22c(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_3e1fb(
        __args: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_964,
    ) -> TNode_Word32T {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_ad69c(__args)
    }
}

impl __invoke_void_return_wrapper_Tagged_Smi_0 {
    #[inline]
    pub unsafe fn __call_Lambda_ref_i32(
        __args: *mut DeoptimizationLiteral_Read_Lambda_142,
        __args_2: i32,
    ) -> Tagged_Smi {
        __Cr___invoke_Lambda_ref_i32_Lambda_ref_i32_ref_88_91b11(__args, __args_2)
    }
}

impl __invoke_void_return_wrapper_CallDescriptor_ptr_0 {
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

impl __invoke_void_return_wrapper_Type_0 {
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
        __args: *mut TypeInferenceReducer_5838_RefineTypesAfterBranch_Lambda_245,
        __args_2: OpIndex,
    ) -> Type {
        __Cr___invoke_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_88_2df91(__args, __args_2)
    }
}

impl __invoke_void_return_wrapper_V_Word32_0 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_a0186(
        __args: *mut MachineLoweringReducer_d739_ReduceNewArray_Lambda,
    ) -> V_Word32 {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_b7d6c(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_c4128(
        __args: *mut MachineLoweringReducer_d739_ReduceDoubleArrayMinMax_Lambda,
    ) -> V_Word32 {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_992ef(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_052ce(
        __args: *mut MachineLoweringReducer_d739_CreateSubstring_Lambda_2904,
    ) -> V_Word32 {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_d3596(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_cdcbb(
        __args: *mut MachineLoweringReducer_d739_CreateSubstring_Lambda_2915,
    ) -> V_Word32 {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_eccac(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_4d3d3(
        __args: *mut MachineLoweringReducer_d739_ReduceStringLocaleCompareIntl_Lambda_3259,
    ) -> V_Word32 {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_77d46(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_1c3a5(
        __args: *mut TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5818,
    ) -> V_Word32 {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_174d5(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_447c8(
        __args: *mut TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5837,
    ) -> V_Word32 {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_683f7(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_73e04(
        __args: *mut TurboshaftGraphBuildingInterface_ArrayFillImpl_Lambda,
    ) -> V_Word32 {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_f0a7f(__args)
    }
}

impl __invoke_void_return_wrapper_BasicBlock_ptr_0 {
    #[inline]
    pub unsafe fn __call_Lambda_ref(__args: *mut MaglevGraphBuilder_VisitJumpLoop_Lambda) -> *mut BasicBlock {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_c07b4(__args)
    }
}

impl __invoke_void_return_wrapper_void_ptr_0 {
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
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_f0292(__args: *mut CallOnce_StartupData_ptr_Lambda) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_23a81(__args);
    }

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
    pub unsafe fn __Cr___call_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_349_1c176(
        __args: *mut BaselineCompiler_TryEmitInlineSmiCompare_16_642_636_Lambda,
        __args_2: *mut Label,
        __args_3: Label_Distance,
    ) {
        __Cr___invoke_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_88_1e482(
            __args, __args_2, __args_3,
        );
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_349_37030(
        __args: *mut BaselineCompiler_TryEmitInlineSmiCompare_19_668_657_Lambda,
        __args_2: *mut Label,
        __args_3: Label_Distance,
    ) {
        __Cr___invoke_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_88_7eb9f(
            __args, __args_2, __args_3,
        );
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_349_28b6d(
        __args: *mut BaselineCompiler_TryEmitInlineSmiCompare_18_660_655_Lambda,
        __args_2: *mut Label,
        __args_3: Label_Distance,
    ) {
        __Cr___invoke_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_88_65baa(
            __args, __args_2, __args_3,
        );
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_349_97a0e(
        __args: *mut BaselineCompiler_TryEmitInlineSmiCompare_21_672_658_Lambda,
        __args_2: *mut Label,
        __args_3: Label_Distance,
    ) {
        __Cr___invoke_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_88_696fd(
            __args, __args_2, __args_3,
        );
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_349_85a12(
        __args: *mut BaselineCompiler_TryEmitInlineSmiCompare_17_652_645_Lambda,
        __args_2: *mut Label,
        __args_3: Label_Distance,
    ) {
        __Cr___invoke_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_88_5a080(
            __args, __args_2, __args_3,
        );
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_349_0d819(
        __args: *mut BaselineCompiler_TryEmitInlineSmiCompare_20_664_656_Lambda,
        __args_2: *mut Label,
        __args_3: Label_Distance,
    ) {
        __Cr___invoke_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_88_116ae(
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
        __args_2: Tagged_Map,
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
        __args_3: *mut TNode_Object,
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
        __args_3: *mut TNode_Object,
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
        __args_2: TNode_Object,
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
    pub unsafe fn __Cr___call_Lambda_ref_OpIndex_Type_ref_Lambda_ref_OpIndex_ref_Type_ref_349_b537a(
        __args: *mut TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_415,
        __args_2: OpIndex,
        __args_3: *const Type,
    ) {
        __Cr___invoke_Lambda_ref_OpIndex_Type_ref_Lambda_ref_OpIndex_ref_Type_ref_88_6e890(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_OpIndex_Type_ref_Lambda_ref_OpIndex_ref_Type_ref_349_89e95(
        __args: *mut TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_246,
        __args_2: OpIndex,
        __args_3: *const Type,
    ) {
        __Cr___invoke_Lambda_ref_OpIndex_Type_ref_Lambda_ref_OpIndex_ref_Type_ref_88_9d30d(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_OpIndex_Type_ref_Lambda_ref_OpIndex_ref_Type_ref_349_a1941(
        __args: *mut TypeInferenceReducer_5838_RefineTypesAfterBranch_Lambda_246,
        __args_2: OpIndex,
        __args_3: *const Type,
    ) {
        __Cr___invoke_Lambda_ref_OpIndex_Type_ref_Lambda_ref_OpIndex_ref_Type_ref_88_ba058(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_4ba6(
        __args: *mut GetPrivateMembers_Lambda_314,
        __args_2: VariableMode,
        __args_3: Handle_String_,
        __args_4: Handle_Object,
    ) {
        __invoke_Lambda_ref_ec36(__args, __args_2, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_34d5(
        __args: *mut GetPrivateMembers_Lambda_359,
        __args_2: VariableMode,
        __args_3: Handle_String_,
        __args_4: Handle_Object,
    ) {
        __invoke_Lambda_ref_28fe(__args, __args_2, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_349_a7cda(
        __args: *mut Debug_ClearAllBreakPoints_Lambda,
        __args_2: Handle_DebugInfo,
    ) {
        __Cr___invoke_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_88_b8337(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_349_40464(
        __args: *mut Debug_RemoveAllCoverageInfos_Lambda,
        __args_2: Handle_DebugInfo,
    ) {
        __Cr___invoke_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_88_f3a21(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_349_f1d9d(
        __args: *mut Debug_ClearAllDebuggerHints_Lambda,
        __args_2: Handle_DebugInfo,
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
        __args_2: Tagged_Map,
    ) {
        __Cr___invoke_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_88_0ce69(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_349_788e1(
        __args: *mut MapUpdater_CompleteInobjectSlackTracking_Lambda_493,
        __args_2: Tagged_Map,
    ) {
        __Cr___invoke_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_88_6f78a(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_349_6eb01(
        __args: *mut Map_ComputeMinObjectSlack_Lambda,
        __args_2: Tagged_Map,
    ) {
        __Cr___invoke_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_88_8bfee(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_Handle_NativeContext(
        __args: *mut V8HeapExplorer_CollectTemporaryNativeContextTags_Lambda,
        __args_2: Handle_NativeContext,
    ) {
        __invoke_Lambda_ref_Handle_NativeContext(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_da01(
        __args: *mut WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda,
        __args_2: shared_ptr_NativeModule,
    ) {
        __invoke_Lambda_ref_8bfa(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_acb5(
        __args: *mut WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda,
        __args_2: shared_ptr_NativeModule,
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
        __invoke_fn_ref_Heap_ptr_usize_usize_bool(__args, __args_2, __args_3, __args_4, __args_5);
    }
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_654d(
    __args: *mut LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3366,
    __args_2: *mut TopLevelLiveRange,
) -> bool {
    __invoke_void_return_wrapper_bool_0::__Cr___call_Lambda_ref_TopLevelLiveRange_ptr_Lambda_ref_TopLevelLiveRange_ptr_ref_341_f44d6(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_5cc4(
    __args: *mut LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3369,
    __args_2: *mut TopLevelLiveRange,
) -> bool {
    __invoke_void_return_wrapper_bool_0::__Cr___call_Lambda_ref_TopLevelLiveRange_ptr_Lambda_ref_TopLevelLiveRange_ptr_ref_341_50889(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_InstanceType_Lambda_ref_InstanceType_ref_355_859e6(
    __args: *mut MapInference_AllOfInstanceTypesAre_Lambda,
    __args_2: InstanceType,
) -> bool {
    __invoke_void_return_wrapper_bool_0::__Cr___call_Lambda_ref_InstanceType_Lambda_ref_InstanceType_ref_341_c3c47(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_InstanceType_Lambda_ref_InstanceType_ref_355_b3541(
    __args: *mut MapInference_AnyOfInstanceTypesAre_Lambda,
    __args_2: InstanceType,
) -> bool {
    __invoke_void_return_wrapper_bool_0::__Cr___call_Lambda_ref_InstanceType_Lambda_ref_InstanceType_ref_341_527e7(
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
    __invoke_void_return_wrapper_bool_0::__call_Lambda_ref_f0c4(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_cd75(
    __args: *mut PrintTurboshaftGraphForTurbolizer_Lambda_74,
    __args_2: *mut ostream,
    __args_3: *const Graph,
    __args_4: OpIndex,
) -> bool {
    __invoke_void_return_wrapper_bool_0::__call_Lambda_ref_7779(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_1786(
    __args: *mut PrintTurboshaftGraphForTurbolizer_Lambda_82,
    __args_2: *mut ostream,
    __args_3: *const Graph,
    __args_4: OpIndex,
) -> bool {
    __invoke_void_return_wrapper_bool_0::__call_Lambda_ref_ce7e(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_0dfe(
    __args: *mut PrintTurboshaftGraphForTurbolizer_Lambda_93,
    __args_2: *mut ostream,
    __args_3: *const Graph,
    __args_4: OpIndex,
) -> bool {
    __invoke_void_return_wrapper_bool_0::__call_Lambda_ref_f56c(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_6b10(
    __args: *mut TypeInferenceReducer_5838_Analyze_Lambda,
    __args_2: *mut ostream,
    __args_3: *const Graph,
    __args_4: OpIndex,
) -> bool {
    __invoke_void_return_wrapper_bool_0::__call_Lambda_ref_397b(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_af60(
    __args: *mut TypeInferenceReducer_7c92_Analyze_Lambda,
    __args_2: *mut ostream,
    __args_3: *const Graph,
    __args_4: OpIndex,
) -> bool {
    __invoke_void_return_wrapper_bool_0::__call_Lambda_ref_4424(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_IsStaticFlag_Lambda_ref_IsStaticFlag_ref_355_1d6d5(
    __args: *mut GetPrivateMembers_Lambda_292,
    __args_2: IsStaticFlag,
) -> bool {
    __invoke_void_return_wrapper_bool_0::__Cr___call_Lambda_ref_IsStaticFlag_Lambda_ref_IsStaticFlag_ref_341_72e79(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_IsStaticFlag_Lambda_ref_IsStaticFlag_ref_355_70e84(
    __args: *mut GetPrivateMembers_Lambda_295,
    __args_2: IsStaticFlag,
) -> bool {
    __invoke_void_return_wrapper_bool_0::__Cr___call_Lambda_ref_IsStaticFlag_Lambda_ref_IsStaticFlag_ref_341_6cfcf(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_54dd(
    __args: *mut ScopeIterator_DeclaresLocals_Lambda,
    __args_2: DirectHandle_String_,
    __args_3: DirectHandle_Object,
    __args_4: ScopeIterator_ScopeType,
) -> bool {
    __invoke_void_return_wrapper_bool_0::__call_Lambda_ref_dbef(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_b8f4(
    __args: *mut ScopeIterator_GetVariableInfo_Lambda,
    __args_2: DirectHandle_String_,
    __args_3: DirectHandle_Object,
    __args_4: ScopeIterator_ScopeType,
) -> bool {
    __invoke_void_return_wrapper_bool_0::__call_Lambda_ref_3f79(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_8513(
    __args: *mut ScopeIterator_ScopeObject_Lambda,
    __args_2: DirectHandle_String_,
    __args_3: DirectHandle_Object,
    __args_4: ScopeIterator_ScopeType,
) -> bool {
    __invoke_void_return_wrapper_bool_0::__call_Lambda_ref_e6c6(__args, __args_2, __args_3, __args_4)
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_55bf(
    __args: *mut ScavengerCollector_CollectGarbage_Lambda_1873,
    __args_2: Tagged_HeapObject,
) -> bool {
    __invoke_void_return_wrapper_bool_0::__call_Lambda_ref_Tagged_HeapObject(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_InstanceType_Lambda_ref_InstanceType_ref_355_a5aed(
    __args: *mut AllOfInstanceTypesAre_Lambda,
    __args_2: InstanceType,
) -> bool {
    __invoke_void_return_wrapper_bool_0::__Cr___call_Lambda_ref_InstanceType_Lambda_ref_InstanceType_ref_341_2d5ca(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_r_bool_Lambda_ref_const_i8_ptr(
    __args: *mut AvailableNumberingSystems_Lambda_2349,
    __args_2: *const i8,
) -> bool {
    __invoke_void_return_wrapper_bool_0::__call_Lambda_ref_const_i8_ptr(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_bool_fn_ref_const_i8_ptr(
    __args: Option<unsafe fn(*const i8) -> bool>,
    __args_2: *const i8,
) -> bool {
    __invoke_void_return_wrapper_bool_0::__call_fn_ref_const_i8_ptr(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_bool_fn_ref_InstanceType(
    __args: Option<unsafe fn(InstanceType) -> bool>,
    __args_2: InstanceType,
) -> bool {
    __invoke_void_return_wrapper_bool_0::__call_fn_ref_InstanceType(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_bool_fn_ref_VariableMode(
    __args: Option<unsafe fn(VariableMode) -> bool>,
    __args_2: VariableMode,
) -> bool {
    __invoke_void_return_wrapper_bool_0::__call_fn_ref_VariableMode(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_f64_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_355_207f1(
    __args: *mut FloatOperationTyper_64_Add_Lambda,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    __invoke_void_return_wrapper_f64_0::__Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_eee41(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_f64_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_355_0cf22(
    __args: *mut FloatOperationTyper_64_Subtract_Lambda,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    __invoke_void_return_wrapper_f64_0::__Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_23c09(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_f64_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_355_bec4c(
    __args: *mut FloatOperationTyper_64_Multiply_Lambda,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    __invoke_void_return_wrapper_f64_0::__Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_45e38(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_f64_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_355_494a3(
    __args: *mut FloatOperationTyper_64_Divide_Lambda,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    __invoke_void_return_wrapper_f64_0::__Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_86b3a(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_f64_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_355_43874(
    __args: *mut FloatOperationTyper_64_Min_Lambda,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    __invoke_void_return_wrapper_f64_0::__Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_55d9d(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_f64_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_355_75e49(
    __args: *mut FloatOperationTyper_64_Max_Lambda,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    __invoke_void_return_wrapper_f64_0::__Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_4d253(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_f64_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_355_52bf7(
    __args: *mut FloatOperationTyper_64_Power_Lambda,
    __args_2: f64,
    __args_3: f64,
) -> f64 {
    __invoke_void_return_wrapper_f64_0::__Cr___call_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_341_bf284(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_f32_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_355_2604a(
    __args: *mut FloatOperationTyper_32_Add_Lambda,
    __args_2: f32,
    __args_3: f32,
) -> f32 {
    __invoke_void_return_wrapper_f32_0::__Cr___call_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_341_a08b4(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_f32_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_355_d1cb3(
    __args: *mut FloatOperationTyper_32_Subtract_Lambda,
    __args_2: f32,
    __args_3: f32,
) -> f32 {
    __invoke_void_return_wrapper_f32_0::__Cr___call_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_341_d662c(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_f32_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_355_a579e(
    __args: *mut FloatOperationTyper_32_Multiply_Lambda,
    __args_2: f32,
    __args_3: f32,
) -> f32 {
    __invoke_void_return_wrapper_f32_0::__Cr___call_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_341_c9964(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_f32_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_355_c6f19(
    __args: *mut FloatOperationTyper_32_Divide_Lambda,
    __args_2: f32,
    __args_3: f32,
) -> f32 {
    __invoke_void_return_wrapper_f32_0::__Cr___call_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_341_c3046(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_f32_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_355_309af(
    __args: *mut FloatOperationTyper_32_Min_Lambda,
    __args_2: f32,
    __args_3: f32,
) -> f32 {
    __invoke_void_return_wrapper_f32_0::__Cr___call_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_341_7c0c1(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_f32_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_355_950c2(
    __args: *mut FloatOperationTyper_32_Max_Lambda,
    __args_2: f32,
    __args_3: f32,
) -> f32 {
    __invoke_void_return_wrapper_f32_0::__Cr___call_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_341_e8916(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_f32_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_355_2dbfc(
    __args: *mut FloatOperationTyper_32_Power_Lambda,
    __args_2: f32,
    __args_3: f32,
) -> f32 {
    __invoke_void_return_wrapper_f32_0::__Cr___call_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_341_d0fca(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_string_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_355_37977(
    ret: *mut string,
    __args: *mut AvailableCollations_Lambda,
    __args_2: *const i8,
) {
    __invoke_void_return_wrapper_string_0::__Cr___call_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_341_73d84(
        ret, __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_string_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_355_67a7d(
    ret: *mut string,
    __args: *mut AvailableNumberingSystems_Lambda_2345,
    __args_2: *const i8,
) {
    __invoke_void_return_wrapper_string_0::__Cr___call_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_341_58a58(
        ret, __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_string_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_355_592c0(
    ret: *mut string,
    __args: *mut GetKeywordValuesFromLocale_Collator_Lambda,
    __args_2: *const i8,
) {
    __invoke_void_return_wrapper_string_0::__Cr___call_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_341_29cb7(
        ret, __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_string_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_355_e314e(
    ret: *mut string,
    __args: *mut GetKeywordValuesFromLocale_Calendar_Lambda,
    __args_2: *const i8,
) {
    __invoke_void_return_wrapper_string_0::__Cr___call_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_341_d0617(
        ret, __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_a58b(
    ret: *mut result_c981,
    __args: *mut ToTemporalDurationRust_Lambda_2305,
    __args_2: string_view,
) {
    __invoke_void_return_wrapper_8360::__call_Lambda_ref_string_view(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_4c38(
    ret: *mut result_c981,
    __args: *mut ToTemporalDurationRust_Lambda_2309,
    __args_2: u16string_view,
) {
    __invoke_void_return_wrapper_8360::__call_Lambda_ref_u16string_view(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_de13(
    ret: *mut result_unique_ptr_Instant_TemporalError,
    __args: *mut ToTemporalInstant_Lambda_2402,
    __args_2: string_view,
) {
    __invoke_void_return_wrapper_6dfc::__call_Lambda_ref_string_view(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_ef74(
    ret: *mut result_unique_ptr_Instant_TemporalError,
    __args: *mut ToTemporalInstant_Lambda_2406,
    __args_2: u16string_view,
) {
    __invoke_void_return_wrapper_6dfc::__call_Lambda_ref_u16string_view(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_1dfd(ret: *mut result_d01c, __args: *mut ToTemporalDate_Lambda_2640, __args_2: string_view) {
    __invoke_void_return_wrapper_b309::__Cr___call_Lambda_ref_string_view_Lambda_ref_string_view_ref_341_03296(
        ret, __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_7483(
    ret: *mut result_d01c,
    __args: *mut ToTemporalDate_Lambda_2644,
    __args_2: u16string_view,
) {
    __invoke_void_return_wrapper_b309::__Cr___call_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_341_2b1a4(
        ret, __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_4f51(
    ret: *mut result_d01c,
    __args: *mut ToTemporalYearMonth_Lambda_2861,
    __args_2: string_view,
) {
    __invoke_void_return_wrapper_b309::__Cr___call_Lambda_ref_string_view_Lambda_ref_string_view_ref_341_9c43c(
        ret, __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_1ead(
    ret: *mut result_d01c,
    __args: *mut ToTemporalYearMonth_Lambda_2865,
    __args_2: u16string_view,
) {
    __invoke_void_return_wrapper_b309::__Cr___call_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_341_48980(
        ret, __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_867f(
    ret: *mut result_d01c,
    __args: *mut ToTemporalMonthDay_Lambda_3138,
    __args_2: string_view,
) {
    __invoke_void_return_wrapper_b309::__Cr___call_Lambda_ref_string_view_Lambda_ref_string_view_ref_341_7bbab(
        ret, __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_9799(
    ret: *mut result_d01c,
    __args: *mut ToTemporalMonthDay_Lambda_3142,
    __args_2: u16string_view,
) {
    __invoke_void_return_wrapper_b309::__Cr___call_Lambda_ref_u16string_view_Lambda_ref_u16string_view_ref_341_682e5(
        ret, __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_fcb3(
    ret: *mut result_a482,
    __args: *mut ToTemporalDateTime_Lambda_2760,
    __args_2: string_view,
) {
    __invoke_void_return_wrapper_ca8b::__call_Lambda_ref_string_view(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_bd50(
    ret: *mut result_a482,
    __args: *mut ToTemporalDateTime_Lambda_2764,
    __args_2: u16string_view,
) {
    __invoke_void_return_wrapper_ca8b::__call_Lambda_ref_u16string_view(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_73a0(
    ret: *mut result_03af,
    __args: *mut ToTemporalZonedDateTime_Lambda_3024,
    __args_2: string_view,
) {
    __invoke_void_return_wrapper_db5c::__call_Lambda_ref_string_view(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_daf5(
    ret: *mut result_03af,
    __args: *mut ToTemporalZonedDateTime_Lambda_3029,
    __args_2: u16string_view,
) {
    __invoke_void_return_wrapper_db5c::__call_Lambda_ref_u16string_view(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_9c39(ret: *mut result_a136, __args: *mut ToTemporalTime_Lambda_2508, __args_2: string_view) {
    __invoke_void_return_wrapper_2ce7::__call_Lambda_ref_string_view(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_b51f(
    ret: *mut result_a136,
    __args: *mut ToTemporalTime_Lambda_2512,
    __args_2: u16string_view,
) {
    __invoke_void_return_wrapper_2ce7::__call_Lambda_ref_u16string_view(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_ec08(
    ret: *mut result_OwnedRelativeTo_TemporalError,
    __args: *mut GetTemporalRelativeToOptionHandleUndefined_Lambda_3399,
    __args_2: string_view,
) {
    __invoke_void_return_wrapper_852d::__call_Lambda_ref_string_view(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_0e8a(
    ret: *mut result_OwnedRelativeTo_TemporalError,
    __args: *mut GetTemporalRelativeToOptionHandleUndefined_Lambda_3404,
    __args_2: u16string_view,
) {
    __invoke_void_return_wrapper_852d::__call_Lambda_ref_u16string_view(ret, __args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_Handle_Object_Lambda_ref(
    __args: *mut AccessInfoFactory_ComputeAccessorDescriptorAccessInfo_Lambda,
) -> Handle_Object {
    __invoke_void_return_wrapper_Handle_Object_0::__call_Lambda_ref(__args)
}

#[inline]
pub unsafe fn __invoke_r_a15f(
    __args: Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle_JSArray>,
    __args_2: *mut Isolate,
    __args_3: *const FormattedValue,
) -> MaybeDirectHandle_JSArray {
    __invoke_void_return_wrapper_MaybeDirectHandle_JSArray_0::__call_fn_ref_0aba(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_4563(
    __args: Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle_String_>,
    __args_2: *mut Isolate,
    __args_3: *const FormattedValue,
) -> MaybeDirectHandle_String_ {
    __invoke_void_return_wrapper_MaybeDirectHandle_String__0::__call_fn_ref_c75f(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_MaybeHandle_Map_a003(
    __args: *mut KeyedStoreIC_UpdateStoreElement_Lambda,
    __args_2: Handle_Map,
) -> MaybeHandle_Map {
    __invoke_void_return_wrapper_MaybeHandle_Map_0::__call_Lambda_ref_Handle_Map(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Boolean_f95b(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2120,
    __args_2: TNode_Number,
) -> TNode_Boolean {
    __invoke_void_return_wrapper_TNode_Boolean_0::__Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_e6d55(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Boolean_5cd4(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2124,
    __args_2: TNode_Number,
) -> TNode_Boolean {
    __invoke_void_return_wrapper_TNode_Boolean_0::__Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_93b89(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Boolean_576b(
    __args: *mut JSCallReducerAssembler_ForZeroUntil_Lambda_305,
    __args_2: TNode_Number,
) -> TNode_Boolean {
    __invoke_void_return_wrapper_TNode_Boolean_0::__Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_9eb59(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Boolean_2e09(
    __args: *mut JSCallReducerAssembler_Forever_Lambda,
    __args_2: TNode_Number,
) -> TNode_Boolean {
    __invoke_void_return_wrapper_TNode_Boolean_0::__Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_dc1e0(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Boolean_aed7(
    __args: *mut JSCallReducerAssembler_For1ZeroUntil_Lambda_389,
    __args_2: TNode_Number,
) -> TNode_Boolean {
    __invoke_void_return_wrapper_TNode_Boolean_0::__Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_dbbce(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Boolean_Lambda_ref_Lambda_ref_355_587d4(
    __args: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4339,
) -> TNode_Boolean {
    __invoke_void_return_wrapper_TNode_Boolean_0::__Cr___call_Lambda_ref_Lambda_ref_341_3095d(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Boolean_Lambda_ref_Lambda_ref_355_bf530(
    __args: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4340,
) -> TNode_Boolean {
    __invoke_void_return_wrapper_TNode_Boolean_0::__Cr___call_Lambda_ref_Lambda_ref_341_ac22c(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_407a4(
    __args: *mut JSGraphAssembler_JSCallRuntime1_Lambda,
) -> TNode_Object {
    __invoke_void_return_wrapper_TNode_Object_0::__Cr___call_Lambda_ref_Lambda_ref_341_783d1(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_50af4(
    __args: *mut JSGraphAssembler_JSCallRuntime2_Lambda,
) -> TNode_Object {
    __invoke_void_return_wrapper_TNode_Object_0::__Cr___call_Lambda_ref_Lambda_ref_341_74fc0(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_92d52(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1497,
) -> TNode_Object {
    __invoke_void_return_wrapper_TNode_Object_0::__Cr___call_Lambda_ref_Lambda_ref_341_6e237(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_f6a69(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_2011,
) -> TNode_Object {
    __invoke_void_return_wrapper_TNode_Object_0::__Cr___call_Lambda_ref_Lambda_ref_341_b6214(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_ed59e(
    __args: *mut JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5892,
) -> TNode_Object {
    __invoke_void_return_wrapper_TNode_Object_0::__Cr___call_Lambda_ref_Lambda_ref_341_3885b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_f5497(
    __args: *mut JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5901,
) -> TNode_Object {
    __invoke_void_return_wrapper_TNode_Object_0::__Cr___call_Lambda_ref_Lambda_ref_341_49737(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_71cba(
    __args: *mut PromiseBuiltinReducerAssembler_CallPromiseExecutor_Lambda,
) -> TNode_Object {
    __invoke_void_return_wrapper_TNode_Object_0::__Cr___call_Lambda_ref_Lambda_ref_341_3ba9b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_78867(
    __args: *mut PromiseBuiltinReducerAssembler_CallPromiseReject_Lambda,
) -> TNode_Object {
    __invoke_void_return_wrapper_TNode_Object_0::__Cr___call_Lambda_ref_Lambda_ref_341_b7276(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_4c680(
    __args: *mut JSCallReducerAssembler_JSCall2_Lambda,
) -> TNode_Object {
    __invoke_void_return_wrapper_TNode_Object_0::__Cr___call_Lambda_ref_Lambda_ref_341_eeaf3(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_cd914(
    __args: *mut JSCallReducerAssembler_JSCall3_Lambda,
) -> TNode_Object {
    __invoke_void_return_wrapper_TNode_Object_0::__Cr___call_Lambda_ref_Lambda_ref_341_eb770(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_11642(
    __args: *mut JSCallReducerAssembler_JSCall4_Lambda,
) -> TNode_Object {
    __invoke_void_return_wrapper_TNode_Object_0::__Cr___call_Lambda_ref_Lambda_ref_341_433ee(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_0e412(
    __args: *mut JSCallReducerAssembler_CopyNode_Lambda,
) -> TNode_Object {
    __invoke_void_return_wrapper_TNode_Object_0::__Cr___call_Lambda_ref_Lambda_ref_341_e76c6(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_3ad58(
    __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_1665,
) -> TNode_Object {
    __invoke_void_return_wrapper_TNode_Object_0::__Cr___call_Lambda_ref_Lambda_ref_341_a08d7(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_7aa9d(
    __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_1666,
) -> TNode_Object {
    __invoke_void_return_wrapper_TNode_Object_0::__Cr___call_Lambda_ref_Lambda_ref_341_175df(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_79ad1(
    __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1670,
) -> TNode_Object {
    __invoke_void_return_wrapper_TNode_Object_0::__Cr___call_Lambda_ref_Lambda_ref_341_2ada4(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_09da4(
    __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1680,
) -> TNode_Object {
    __invoke_void_return_wrapper_TNode_Object_0::__Cr___call_Lambda_ref_Lambda_ref_341_bd4a0(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_207fe(
    __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1685,
) -> TNode_Object {
    __invoke_void_return_wrapper_TNode_Object_0::__Cr___call_Lambda_ref_Lambda_ref_341_43d12(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_404a2(
    __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1689,
) -> TNode_Object {
    __invoke_void_return_wrapper_TNode_Object_0::__Cr___call_Lambda_ref_Lambda_ref_341_42256(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_1c240(
    __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1694,
) -> TNode_Object {
    __invoke_void_return_wrapper_TNode_Object_0::__Cr___call_Lambda_ref_Lambda_ref_341_7827c(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_0d88c(
    __args: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1703,
) -> TNode_Object {
    __invoke_void_return_wrapper_TNode_Object_0::__Cr___call_Lambda_ref_Lambda_ref_341_860f8(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_c6488(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1252,
) -> TNode_String_ {
    __invoke_void_return_wrapper_TNode_String__0::__Cr___call_Lambda_ref_Lambda_ref_341_84593(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_b1e02(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1253,
) -> TNode_String_ {
    __invoke_void_return_wrapper_TNode_String__0::__Cr___call_Lambda_ref_Lambda_ref_341_69bf9(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_4d0a3(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1255,
) -> TNode_String_ {
    __invoke_void_return_wrapper_TNode_String__0::__Cr___call_Lambda_ref_Lambda_ref_341_bcc22(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_b29ab(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1261,
) -> TNode_String_ {
    __invoke_void_return_wrapper_TNode_String__0::__Cr___call_Lambda_ref_Lambda_ref_341_e7066(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_e4287(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1326,
) -> TNode_String_ {
    __invoke_void_return_wrapper_TNode_String__0::__Cr___call_Lambda_ref_Lambda_ref_341_85218(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_9c4a1(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1327,
) -> TNode_String_ {
    __invoke_void_return_wrapper_TNode_String__0::__Cr___call_Lambda_ref_Lambda_ref_341_7f2e4(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_1c02a(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1368,
) -> TNode_String_ {
    __invoke_void_return_wrapper_TNode_String__0::__Cr___call_Lambda_ref_Lambda_ref_341_4f15a(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_0f834(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1369,
) -> TNode_String_ {
    __invoke_void_return_wrapper_TNode_String__0::__Cr___call_Lambda_ref_Lambda_ref_341_a21c0(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_3861a(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_629,
) -> TNode_UintPtrT {
    __invoke_void_return_wrapper_TNode_UintPtrT_0::__Cr___call_Lambda_ref_Lambda_ref_341_8c61f(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_ce7b4(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_678,
) -> TNode_UintPtrT {
    __invoke_void_return_wrapper_TNode_UintPtrT_0::__Cr___call_Lambda_ref_Lambda_ref_341_3da38(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_06f3d(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_693,
) -> TNode_UintPtrT {
    __invoke_void_return_wrapper_TNode_UintPtrT_0::__Cr___call_Lambda_ref_Lambda_ref_341_32d72(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_69ff5(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_694,
) -> TNode_UintPtrT {
    __invoke_void_return_wrapper_TNode_UintPtrT_0::__Cr___call_Lambda_ref_Lambda_ref_341_39a17(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_ac338(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_700,
) -> TNode_UintPtrT {
    __invoke_void_return_wrapper_TNode_UintPtrT_0::__Cr___call_Lambda_ref_Lambda_ref_341_65957(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_adb04(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_713,
) -> TNode_UintPtrT {
    __invoke_void_return_wrapper_TNode_UintPtrT_0::__Cr___call_Lambda_ref_Lambda_ref_341_0e66a(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_1c723(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_718,
) -> TNode_UintPtrT {
    __invoke_void_return_wrapper_TNode_UintPtrT_0::__Cr___call_Lambda_ref_Lambda_ref_341_23489(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_1a3c7(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_724,
) -> TNode_UintPtrT {
    __invoke_void_return_wrapper_TNode_UintPtrT_0::__Cr___call_Lambda_ref_Lambda_ref_341_c95b5(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_59ed0(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_741,
) -> TNode_UintPtrT {
    __invoke_void_return_wrapper_TNode_UintPtrT_0::__Cr___call_Lambda_ref_Lambda_ref_341_2b91b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_4e53a(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_746,
) -> TNode_UintPtrT {
    __invoke_void_return_wrapper_TNode_UintPtrT_0::__Cr___call_Lambda_ref_Lambda_ref_341_7898d(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_816a3(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_752,
) -> TNode_UintPtrT {
    __invoke_void_return_wrapper_TNode_UintPtrT_0::__Cr___call_Lambda_ref_Lambda_ref_341_bc707(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_82ce8(
    __args: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_758,
) -> TNode_UintPtrT {
    __invoke_void_return_wrapper_TNode_UintPtrT_0::__Cr___call_Lambda_ref_Lambda_ref_341_6a6ec(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_e24c9(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_773,
) -> TNode_UintPtrT {
    __invoke_void_return_wrapper_TNode_UintPtrT_0::__Cr___call_Lambda_ref_Lambda_ref_341_54436(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_4f6bd(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_800,
) -> TNode_UintPtrT {
    __invoke_void_return_wrapper_TNode_UintPtrT_0::__Cr___call_Lambda_ref_Lambda_ref_341_de03b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_86d42(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_814,
) -> TNode_UintPtrT {
    __invoke_void_return_wrapper_TNode_UintPtrT_0::__Cr___call_Lambda_ref_Lambda_ref_341_45f8c(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_a0355(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_815,
) -> TNode_UintPtrT {
    __invoke_void_return_wrapper_TNode_UintPtrT_0::__Cr___call_Lambda_ref_Lambda_ref_341_c2d5c(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_14e7d(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_837,
) -> TNode_UintPtrT {
    __invoke_void_return_wrapper_TNode_UintPtrT_0::__Cr___call_Lambda_ref_Lambda_ref_341_6ff5d(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_9c121(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_850,
) -> TNode_UintPtrT {
    __invoke_void_return_wrapper_TNode_UintPtrT_0::__Cr___call_Lambda_ref_Lambda_ref_341_5968d(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_24e67(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_854,
) -> TNode_UintPtrT {
    __invoke_void_return_wrapper_TNode_UintPtrT_0::__Cr___call_Lambda_ref_Lambda_ref_341_4bed1(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_fcbe5(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_860,
) -> TNode_UintPtrT {
    __invoke_void_return_wrapper_TNode_UintPtrT_0::__Cr___call_Lambda_ref_Lambda_ref_341_a22da(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_f0a30(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_877,
) -> TNode_UintPtrT {
    __invoke_void_return_wrapper_TNode_UintPtrT_0::__Cr___call_Lambda_ref_Lambda_ref_341_5f09b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_50e6a(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_881,
) -> TNode_UintPtrT {
    __invoke_void_return_wrapper_TNode_UintPtrT_0::__Cr___call_Lambda_ref_Lambda_ref_341_adab2(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_417a0(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_887,
) -> TNode_UintPtrT {
    __invoke_void_return_wrapper_TNode_UintPtrT_0::__Cr___call_Lambda_ref_Lambda_ref_341_c9f4b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_65391(
    __args: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_893,
) -> TNode_UintPtrT {
    __invoke_void_return_wrapper_TNode_UintPtrT_0::__Cr___call_Lambda_ref_Lambda_ref_341_65a35(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_a34c9(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1008,
) -> TNode_Number {
    __invoke_void_return_wrapper_TNode_Number_0::__Cr___call_Lambda_ref_Lambda_ref_341_1ab64(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_22bee(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1009,
) -> TNode_Number {
    __invoke_void_return_wrapper_TNode_Number_0::__Cr___call_Lambda_ref_Lambda_ref_341_81c67(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_8e2d9(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1129,
) -> TNode_Number {
    __invoke_void_return_wrapper_TNode_Number_0::__Cr___call_Lambda_ref_Lambda_ref_341_f06b6(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_dab33(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1130,
) -> TNode_Number {
    __invoke_void_return_wrapper_TNode_Number_0::__Cr___call_Lambda_ref_Lambda_ref_341_664fa(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_2c808(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1176,
) -> TNode_Number {
    __invoke_void_return_wrapper_TNode_Number_0::__Cr___call_Lambda_ref_Lambda_ref_341_8cf28(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_458b3(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1177,
) -> TNode_Number {
    __invoke_void_return_wrapper_TNode_Number_0::__Cr___call_Lambda_ref_Lambda_ref_341_e4d46(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_dc734(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1286,
) -> TNode_Number {
    __invoke_void_return_wrapper_TNode_Number_0::__Cr___call_Lambda_ref_Lambda_ref_341_9fa4d(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_b22dc(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1287,
) -> TNode_Number {
    __invoke_void_return_wrapper_TNode_Number_0::__Cr___call_Lambda_ref_Lambda_ref_341_eb6eb(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_d4d66(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1289,
) -> TNode_Number {
    __invoke_void_return_wrapper_TNode_Number_0::__Cr___call_Lambda_ref_Lambda_ref_341_9a6de(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_8bda6(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1293,
) -> TNode_Number {
    __invoke_void_return_wrapper_TNode_Number_0::__Cr___call_Lambda_ref_Lambda_ref_341_d17ee(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_60b8c(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1341,
) -> TNode_Number {
    __invoke_void_return_wrapper_TNode_Number_0::__Cr___call_Lambda_ref_Lambda_ref_341_6d7d1(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_e2bcd(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1342,
) -> TNode_Number {
    __invoke_void_return_wrapper_TNode_Number_0::__Cr___call_Lambda_ref_Lambda_ref_341_02f54(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_bef5f(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1349,
) -> TNode_Number {
    __invoke_void_return_wrapper_TNode_Number_0::__Cr___call_Lambda_ref_Lambda_ref_341_3c719(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_0cbb1(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1350,
) -> TNode_Number {
    __invoke_void_return_wrapper_TNode_Number_0::__Cr___call_Lambda_ref_Lambda_ref_341_05f0f(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_adf0b(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1359,
) -> TNode_Number {
    __invoke_void_return_wrapper_TNode_Number_0::__Cr___call_Lambda_ref_Lambda_ref_341_08c23(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_36fa2(
    __args: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1360,
) -> TNode_Number {
    __invoke_void_return_wrapper_TNode_Number_0::__Cr___call_Lambda_ref_Lambda_ref_341_94a2f(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_a6d33(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1451,
) -> TNode_Number {
    __invoke_void_return_wrapper_TNode_Number_0::__Cr___call_Lambda_ref_Lambda_ref_341_d8393(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_22697(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1452,
) -> TNode_Number {
    __invoke_void_return_wrapper_TNode_Number_0::__Cr___call_Lambda_ref_Lambda_ref_341_25e5c(__args)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Number_7964(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2119,
    __args_2: TNode_Number,
) -> TNode_Number {
    __invoke_void_return_wrapper_TNode_Number_0::__Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_7819b(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Number_796d(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2123,
    __args_2: TNode_Number,
) -> TNode_Number {
    __invoke_void_return_wrapper_TNode_Number_0::__Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_844b7(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_3c5b0(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2762,
) -> TNode_Number {
    __invoke_void_return_wrapper_TNode_Number_0::__Cr___call_Lambda_ref_Lambda_ref_341_255ae(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_5ef6a(
    __args: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2766,
) -> TNode_Number {
    __invoke_void_return_wrapper_TNode_Number_0::__Cr___call_Lambda_ref_Lambda_ref_341_9dc02(__args)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Number_3967(
    __args: *mut JSCallReducerAssembler_ForZeroUntil_Lambda_308,
    __args_2: TNode_Number,
) -> TNode_Number {
    __invoke_void_return_wrapper_TNode_Number_0::__Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_79ef9(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Number_ec15(
    __args: *mut JSCallReducerAssembler_For1ZeroUntil_Lambda_392,
    __args_2: TNode_Number,
) -> TNode_Number {
    __invoke_void_return_wrapper_TNode_Number_0::__Cr___call_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_341_3a5d8(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_26df1(
    __args: *mut JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8729,
) -> TNode_Number {
    __invoke_void_return_wrapper_TNode_Number_0::__Cr___call_Lambda_ref_Lambda_ref_341_1ace5(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_1e8f4(
    __args: *mut JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8730,
) -> TNode_Number {
    __invoke_void_return_wrapper_TNode_Number_0::__Cr___call_Lambda_ref_Lambda_ref_341_4f68d(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_3147b(
    __args: *mut JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8819,
) -> TNode_Number {
    __invoke_void_return_wrapper_TNode_Number_0::__Cr___call_Lambda_ref_Lambda_ref_341_4bfa8(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_4fdb0(
    __args: *mut JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8820,
) -> TNode_Number {
    __invoke_void_return_wrapper_TNode_Number_0::__Cr___call_Lambda_ref_Lambda_ref_341_ca359(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Word32T_Lambda_ref_Lambda_ref_355_85eb4(
    __args: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_927,
) -> TNode_Word32T {
    __invoke_void_return_wrapper_TNode_Word32T_0::__Cr___call_Lambda_ref_Lambda_ref_341_c2197(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Word32T_Lambda_ref_Lambda_ref_355_50de4(
    __args: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_939,
) -> TNode_Word32T {
    __invoke_void_return_wrapper_TNode_Word32T_0::__Cr___call_Lambda_ref_Lambda_ref_341_ef6f2(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Word32T_Lambda_ref_Lambda_ref_355_05258(
    __args: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_958,
) -> TNode_Word32T {
    __invoke_void_return_wrapper_TNode_Word32T_0::__Cr___call_Lambda_ref_Lambda_ref_341_ff000(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_TNode_Word32T_Lambda_ref_Lambda_ref_355_eb9af(
    __args: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_964,
) -> TNode_Word32T {
    __invoke_void_return_wrapper_TNode_Word32T_0::__Cr___call_Lambda_ref_Lambda_ref_341_3e1fb(__args)
}

#[inline]
pub unsafe fn __invoke_r_Tagged_Smi_Lambda_ref_i32(
    __args: *mut DeoptimizationLiteral_Read_Lambda_142,
    __args_2: i32,
) -> Tagged_Smi {
    __invoke_void_return_wrapper_Tagged_Smi_0::__call_Lambda_ref_i32(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_dcad(
    __args: *mut Pipeline_NewCSLinkageCodeStubBuiltinCompilationJob_Lambda,
    __args_2: *mut Zone,
) -> *mut CallDescriptor {
    __invoke_void_return_wrapper_CallDescriptor_ptr_0::__Cr___call_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_341_ff16b(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_r_4fc9(
    __args: *mut Pipeline_NewJSLinkageCodeStubBuiltinCompilationJob_Lambda,
    __args_2: *mut Zone,
) -> *mut CallDescriptor {
    __invoke_void_return_wrapper_CallDescriptor_ptr_0::__Cr___call_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_341_c1787(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_r_b056(
    __args: *mut Pipeline_NewBytecodeHandlerCompilationJob_Lambda,
    __args_2: *mut Zone,
) -> *mut CallDescriptor {
    __invoke_void_return_wrapper_CallDescriptor_ptr_0::__Cr___call_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_341_499e5(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __invoke_r_e4b4(
    __args: *mut Pipeline_NewBytecodeHandlerCompilationJobTSA_Lambda,
    __args_2: *mut Zone,
) -> *mut CallDescriptor {
    __invoke_void_return_wrapper_CallDescriptor_ptr_0::__Cr___call_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_341_6b3cb(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_355_43d40(
    __args: *mut TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_414,
    __args_2: OpIndex,
) -> Type {
    __invoke_void_return_wrapper_Type_0::__Cr___call_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_341_e0535(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_355_f0dcf(
    __args: *mut TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_245,
    __args_2: OpIndex,
) -> Type {
    __invoke_void_return_wrapper_Type_0::__Cr___call_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_341_cd3d3(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_Type_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_355_66704(
    __args: *mut TypeInferenceReducer_5838_RefineTypesAfterBranch_Lambda_245,
    __args_2: OpIndex,
) -> Type {
    __invoke_void_return_wrapper_Type_0::__Cr___call_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_341_0527f(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_d1601(
    __args: *mut MachineLoweringReducer_d739_ReduceNewArray_Lambda,
) -> V_Word32 {
    __invoke_void_return_wrapper_V_Word32_0::__Cr___call_Lambda_ref_Lambda_ref_341_a0186(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_60afc(
    __args: *mut MachineLoweringReducer_d739_ReduceDoubleArrayMinMax_Lambda,
) -> V_Word32 {
    __invoke_void_return_wrapper_V_Word32_0::__Cr___call_Lambda_ref_Lambda_ref_341_c4128(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_b56f8(
    __args: *mut MachineLoweringReducer_d739_CreateSubstring_Lambda_2904,
) -> V_Word32 {
    __invoke_void_return_wrapper_V_Word32_0::__Cr___call_Lambda_ref_Lambda_ref_341_052ce(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_184f9(
    __args: *mut MachineLoweringReducer_d739_CreateSubstring_Lambda_2915,
) -> V_Word32 {
    __invoke_void_return_wrapper_V_Word32_0::__Cr___call_Lambda_ref_Lambda_ref_341_cdcbb(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_d687e(
    __args: *mut MachineLoweringReducer_d739_ReduceStringLocaleCompareIntl_Lambda_3259,
) -> V_Word32 {
    __invoke_void_return_wrapper_V_Word32_0::__Cr___call_Lambda_ref_Lambda_ref_341_4d3d3(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_c755c(
    __args: *mut TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5818,
) -> V_Word32 {
    __invoke_void_return_wrapper_V_Word32_0::__Cr___call_Lambda_ref_Lambda_ref_341_1c3a5(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_9f3a3(
    __args: *mut TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5837,
) -> V_Word32 {
    __invoke_void_return_wrapper_V_Word32_0::__Cr___call_Lambda_ref_Lambda_ref_341_447c8(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_47f29(
    __args: *mut TurboshaftGraphBuildingInterface_ArrayFillImpl_Lambda,
) -> V_Word32 {
    __invoke_void_return_wrapper_V_Word32_0::__Cr___call_Lambda_ref_Lambda_ref_341_73e04(__args)
}

#[inline]
pub unsafe fn __invoke_r_BasicBlock_ptr_Lambda_ref(
    __args: *mut MaglevGraphBuilder_VisitJumpLoop_Lambda,
) -> *mut BasicBlock {
    __invoke_void_return_wrapper_BasicBlock_ptr_0::__call_Lambda_ref(__args)
}

#[inline]
pub unsafe fn __invoke_r_void_ptr_Lambda_ref_usize(
    __args: *mut BackingStore_Allocate_Lambda,
    __args_2: usize,
) -> *mut rt::c_void {
    __invoke_void_return_wrapper_void_ptr_0::__Cr___call_Lambda_ref_usize_Lambda_ref_usize_ref_341_f24c7(
        __args, __args_2,
    )
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_75921(__args: *mut CallOnce_StartupData_ptr_Lambda) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_f0292(__args);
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
pub unsafe fn __invoke_r_void_Lambda_ref_ad16(
    __args: *mut BaselineCompiler_TryEmitInlineSmiCompare_16_642_636_Lambda,
    __args_2: *mut Label,
    __args_3: Label_Distance,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_349_1c176(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_4fe4(
    __args: *mut BaselineCompiler_TryEmitInlineSmiCompare_19_668_657_Lambda,
    __args_2: *mut Label,
    __args_3: Label_Distance,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_349_37030(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_e3b4(
    __args: *mut BaselineCompiler_TryEmitInlineSmiCompare_18_660_655_Lambda,
    __args_2: *mut Label,
    __args_3: Label_Distance,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_349_28b6d(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_121b(
    __args: *mut BaselineCompiler_TryEmitInlineSmiCompare_21_672_658_Lambda,
    __args_2: *mut Label,
    __args_3: Label_Distance,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_349_97a0e(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_9af0(
    __args: *mut BaselineCompiler_TryEmitInlineSmiCompare_17_652_645_Lambda,
    __args_2: *mut Label,
    __args_3: Label_Distance,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_349_85a12(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_4266(
    __args: *mut BaselineCompiler_TryEmitInlineSmiCompare_20_664_656_Lambda,
    __args_2: *mut Label,
    __args_3: Label_Distance,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Label_ptr_Distance_Lambda_ref_Label_ptr_ref_Distance_ref_349_0d819(__args, __args_2, __args_3);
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
    __args_2: Tagged_Map,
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
    __args_3: *mut TNode_Object,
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
    __args_3: *mut TNode_Object,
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
    __args_2: TNode_Object,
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
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_OpIndex_Type_ref_Lambda_ref_OpIndex_ref_Type_ref_355_31291(
    __args: *mut TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_415,
    __args_2: OpIndex,
    __args_3: *const Type,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_OpIndex_Type_ref_Lambda_ref_OpIndex_ref_Type_ref_349_b537a(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_OpIndex_Type_ref_Lambda_ref_OpIndex_ref_Type_ref_355_1f7b8(
    __args: *mut TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_246,
    __args_2: OpIndex,
    __args_3: *const Type,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_OpIndex_Type_ref_Lambda_ref_OpIndex_ref_Type_ref_349_89e95(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_OpIndex_Type_ref_Lambda_ref_OpIndex_ref_Type_ref_355_57ffb(
    __args: *mut TypeInferenceReducer_5838_RefineTypesAfterBranch_Lambda_246,
    __args_2: OpIndex,
    __args_3: *const Type,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_OpIndex_Type_ref_Lambda_ref_OpIndex_ref_Type_ref_349_a1941(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_0e9e(
    __args: *mut GetPrivateMembers_Lambda_314,
    __args_2: VariableMode,
    __args_3: Handle_String_,
    __args_4: Handle_Object,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_4ba6(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_3098(
    __args: *mut GetPrivateMembers_Lambda_359,
    __args_2: VariableMode,
    __args_3: Handle_String_,
    __args_4: Handle_Object,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_34d5(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_355_f2934(
    __args: *mut Debug_ClearAllBreakPoints_Lambda,
    __args_2: Handle_DebugInfo,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_349_a7cda(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_355_32437(
    __args: *mut Debug_RemoveAllCoverageInfos_Lambda,
    __args_2: Handle_DebugInfo,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_349_40464(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_355_d110f(
    __args: *mut Debug_ClearAllDebuggerHints_Lambda,
    __args_2: Handle_DebugInfo,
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
    __args_2: Tagged_Map,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_349_89404(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_355_5ef46(
    __args: *mut MapUpdater_CompleteInobjectSlackTracking_Lambda_493,
    __args_2: Tagged_Map,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_349_788e1(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_355_9f5e2(
    __args: *mut Map_ComputeMinObjectSlack_Lambda,
    __args_2: Tagged_Map,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_349_6eb01(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_c0b1(
    __args: *mut V8HeapExplorer_CollectTemporaryNativeContextTags_Lambda,
    __args_2: Handle_NativeContext,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_Handle_NativeContext(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_14bb(
    __args: *mut WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda,
    __args_2: shared_ptr_NativeModule,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_da01(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_1dec(
    __args: *mut WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda,
    __args_2: shared_ptr_NativeModule,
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
