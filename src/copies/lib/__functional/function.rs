// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/function.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::include::v8_callbacks::CrashKeySize;
use crate::include::v8_platform::JobDelegate;
use crate::include::v8_snapshot::StartupData;
use crate::include::v8_wasm::{CompiledWasmModule, WasmStreaming_ModuleCachingInterface};
use crate::lib::__functional::function::{
    __Cr___throw_bad_function_call_d0da3, __Cr_function_703b7, __Cr_function_7c2b3, __Cr_function_8eaa9,
    __Cr_function_fn_06830, __Cr_function_fn_0a004, __Cr_function_fn_101aa, __Cr_function_fn_15083,
    __Cr_function_fn_1f131, __Cr_function_fn_1fac5, __Cr_function_fn_2711a, __Cr_function_fn_2cd9a,
    __Cr_function_fn_4630d, __Cr_function_fn_52fc4, __Cr_function_fn_56624, __Cr_function_fn_6139c,
    __Cr_function_fn_667a0, __Cr_function_fn_667c0, __Cr_function_fn_6c840, __Cr_function_fn_775db,
    __Cr_function_fn_7a52a, __Cr_function_fn_8287d, __Cr_function_fn_86e41, __Cr_function_fn_8e027,
    __Cr_function_fn_90cbb, __Cr_function_fn_99a6c, __Cr_function_fn_a0937, __Cr_function_fn_a4b11,
    __Cr_function_fn_a4d7b, __Cr_function_fn_a6b8c, __Cr_function_fn_a7b04, __Cr_function_fn_ab8d8,
    __Cr_function_fn_b016a, __Cr_function_fn_b4b16, __Cr_function_fn_be4d5, __Cr_function_fn_beb4f,
    __Cr_function_fn_c0bde, __Cr_function_fn_c0c0a, __Cr_function_fn_d0930, __Cr_function_fn_d40d8,
    __Cr_function_fn_d6905, __Cr_function_fn_d9d6f, __Cr_function_fn_e5c12, __Cr_function_fn_ecf85,
    __Cr_function_fn_edfd8, __Cr_function_fn_f0760, __Cr_function_fn_f9fd1, __function___is_null_fn_105_2f88f,
    __function___is_null_fn_105_9d831, __function___policy_func_fn_01cd6, __function___policy_func_fn_02537,
    __function___policy_func_fn_03cca, __function___policy_func_fn_046b9, __function___policy_func_fn_04e56,
    __function___policy_func_fn_09280, __function___policy_func_fn_0a8ea, __function___policy_func_fn_1e86d,
    __function___policy_func_fn_29f0b, __function___policy_func_fn_3882b, __function___policy_func_fn_41bc2,
    __function___policy_func_fn_434d7, __function___policy_func_fn_500a3, __function___policy_func_fn_519ec,
    __function___policy_func_fn_52510, __function___policy_func_fn_59ac6, __function___policy_func_fn_5a0dd,
    __function___policy_func_fn_5ab61, __function___policy_func_fn_5e0b1, __function___policy_func_fn_681f1,
    __function___policy_func_fn_77619, __function___policy_func_fn_7b132, __function___policy_func_fn_7cd81,
    __function___policy_func_fn_7f598, __function___policy_func_fn_814d0, __function___policy_func_fn_829fd,
    __function___policy_func_fn_85a1a, __function___policy_func_fn_88bf0, __function___policy_func_fn_8f017,
    __function___policy_func_fn_906ab, __function___policy_func_fn_925ff, __function___policy_func_fn_9687a,
    __function___policy_func_fn_9704c, __function___policy_func_fn_97b6c, __function___policy_func_fn_9d0bc,
    __function___policy_func_fn_9d27a, __function___policy_func_fn_9ed30, __function___policy_func_fn_aa9b1,
    __function___policy_func_fn_ad77b, __function___policy_func_fn_adad2, __function___policy_func_fn_af10c,
    __function___policy_func_fn_b275c, __function___policy_func_fn_b87aa, __function___policy_func_fn_b9279,
    __function___policy_func_fn_c08a7, __function___policy_func_fn_c5277, __function___policy_func_fn_c5b02,
    __function___policy_func_fn_c8253, __function___policy_func_fn_c8f54, __function___policy_func_fn_caa37,
    __function___policy_func_fn_cb8db, __function___policy_func_fn_cf594, __function___policy_func_fn_d21a3,
    __function___policy_func_fn_d789a, __function___policy_func_fn_d878b, __function___policy_func_fn_de4e7,
    __function___policy_func_fn_e11aa, __function___policy_func_fn_eca2b, __function___policy_func_fn_ed099,
    __function___policy_func_fn_ed4a0, __function___policy_func_fn_ee7a8, __function___policy_func_fn_f4a37,
    __function___policy_func_fn_f5b18, __function___policy_func_fn_f8c19, __function___policy_func_fn_ff567, __is_null,
    __maybe_derive_from_unary_function, __policy, __policy_func, __policy_storage,
};
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    unique_ptr_Duration, unique_ptr_Instant, unique_ptr_ParsedDate, unique_ptr_ParsedDateTime,
    unique_ptr_ParsedZonedDateTime, unique_ptr_PlainTime,
};
use crate::lib::__string::char_traits::{char_traits_i8, char_traits_u16};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__type_traits::invoke::{
    __Cr___invoke_r_Lambda_ref_355_e4007, __Cr___invoke_r_Lambda_ref_Label_ptr_ref_Distance_ref_355_57bcb,
    __Cr___invoke_r_Lambda_ref_Label_ptr_ref_Distance_ref_355_83dbd,
    __Cr___invoke_r_Lambda_ref_Label_ptr_ref_Distance_ref_355_8d729, __invoke_r_fn_ref_T_355,
    __invoke_r_fn_ref_T_T_355, __invoke_r_i8_ptr_ref,
};
use crate::lib::__vector::vector::vector_string;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::icu::source::i18n::unicode::calendar::Calendar;
use crate::lib::third_party::icu::source::i18n::unicode::coll::Collator;
use crate::lib::third_party::icu::source::i18n::unicode::formattedvalue::FormattedValue;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OwnedRelativeTo::temporal_rs_OwnedRelativeTo;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::temporal_rs_TemporalError;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::result;
use crate::lib::typeinfo::type_info;
use crate::lib::variant::variant_5f3a;
use crate::src::base::once::CallOnce_Lambda;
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
use crate::src::codegen::label::{Label, Label_Distance};
use crate::src::codegen::tnode::{TNode, TNode_Number, UintPtrT, Word32T};
use crate::src::codegen::x64::assembler_x64::{kLessThan, kLessThanEqual};
use crate::src::common::globals::{IsStaticFlag, VariableMode};
use crate::src::compiler::access_info::AccessInfoFactory_ComputeAccessorDescriptorAccessInfo_Lambda;
use crate::src::compiler::backend::register_allocator::{
    LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3366,
    LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3369,
    LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3439,
    LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3452, LiveRange, TopLevelLiveRange,
};
use crate::src::compiler::code_assembler::CodeAssemblerState;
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
    ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_746, JSGraphAssembler_JSCallRuntime1_Lambda,
    JSGraphAssembler_JSCallRuntime2_Lambda,
};
use crate::src::compiler::heap_refs::InstanceSizeWithMinSlack_Lambda;
use crate::src::compiler::js_call_reducer::{
    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1451,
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
};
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
    MapInference_AllOfInstanceTypesAre_Lambda, MapInference_AnyOfInstanceTypesAre_Lambda,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::pipeline::{
    Pipeline_NewBytecodeHandlerCompilationJobTSA_Lambda, Pipeline_NewBytecodeHandlerCompilationJob_Lambda,
    Pipeline_NewCSLinkageCodeStubBuiltinCompilationJob_Lambda,
    Pipeline_NewJSLinkageCodeStubBuiltinCompilationJob_Lambda,
};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, EmitProjectionReducer_511d, GraphEmitter_f757, ReducerBase,
};
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{OpIndex, V, WordWithBits};
use crate::src::compiler::turboshaft::machine_lowering_reducer::{
    MachineLoweringReducer_d739_CreateSubstring_Lambda_2904, MachineLoweringReducer_d739_CreateSubstring_Lambda_2915,
    MachineLoweringReducer_d739_ReduceDoubleArrayMinMax_Lambda, MachineLoweringReducer_d739_ReduceNewArray_Lambda,
    MachineLoweringReducer_d739_ReduceStringLocaleCompareIntl_Lambda_3259,
};
use crate::src::compiler::turboshaft::phase::{
    PrintTurboshaftGraphForTurbolizer_Lambda_101, PrintTurboshaftGraphForTurbolizer_Lambda_74,
    PrintTurboshaftGraphForTurbolizer_Lambda_82, PrintTurboshaftGraphForTurbolizer_Lambda_93,
};
use crate::src::compiler::turboshaft::type_inference_analysis::{
    TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_414, TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_415,
};
use crate::src::compiler::turboshaft::type_inference_reducer::{
    TypeInferenceReducer_7c92_Analyze_Lambda, TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_245,
    TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_246, TypeInferenceReducer_Analyze_Lambda,
    TypeInferenceReducer_RefineTypesAfterBranch_Lambda_245, TypeInferenceReducer_RefineTypesAfterBranch_Lambda_246,
};
use crate::src::compiler::turboshaft::typer::{
    FloatOperationTyper_Add_Lambda, FloatOperationTyper_Divide_Lambda, FloatOperationTyper_Max_Lambda,
    FloatOperationTyper_Min_Lambda, FloatOperationTyper_Multiply_Lambda, FloatOperationTyper_Power_Lambda,
    FloatOperationTyper_Subtract_Lambda,
};
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler_dispatcher::lazy_compile_dispatcher::LazyCompileDispatcher_ScheduleIdleTaskFromAnyThread_Lambda;
use crate::src::copies::base::once::CallOnce_1bec_Lambda;
use crate::src::copies::lib::__type_traits::invoke::{
    __Cr___invoke_r_TNode_Boolean_Lambda_ref_Lambda_ref_355_587d4,
    __Cr___invoke_r_TNode_Boolean_Lambda_ref_Lambda_ref_355_bf530,
    __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_0cbb1,
    __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_1e8f4,
    __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_22697,
    __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_22bee,
    __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_26df1,
    __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_2c808,
    __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_3147b,
    __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_36fa2,
    __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_3c5b0,
    __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_458b3,
    __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_4fdb0,
    __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_5ef6a,
    __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_60b8c,
    __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_8bda6,
    __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_8e2d9,
    __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_a34c9,
    __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_a6d33,
    __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_adf0b,
    __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_b22dc,
    __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_bef5f,
    __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_d4d66,
    __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_dab33,
    __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_dc734,
    __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_e2bcd,
    __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_09da4,
    __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_0d88c,
    __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_0e412,
    __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_11642,
    __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_1c240,
    __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_207fe,
    __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_3ad58,
    __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_404a2,
    __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_407a4,
    __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_4c680,
    __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_50af4,
    __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_71cba,
    __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_78867,
    __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_79ad1,
    __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_7aa9d,
    __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_92d52,
    __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_cd914,
    __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_ed59e,
    __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_f5497,
    __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_f6a69,
    __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_0f834,
    __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_1c02a,
    __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_4d0a3,
    __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_9c4a1,
    __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_b1e02,
    __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_b29ab,
    __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_c6488,
    __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_e4287,
    __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_06f3d,
    __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_14e7d,
    __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_1a3c7,
    __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_1c723,
    __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_24e67,
    __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_3861a,
    __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_417a0,
    __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_4e53a,
    __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_4f6bd,
    __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_50e6a,
    __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_59ed0,
    __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_65391,
    __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_69ff5,
    __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_816a3,
    __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_82ce8,
    __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_86d42,
    __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_9c121,
    __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_a0355,
    __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_ac338,
    __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_adb04,
    __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_ce7b4,
    __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_e24c9,
    __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_f0a30,
    __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_fcbe5,
    __Cr___invoke_r_TNode_Word32T_Lambda_ref_Lambda_ref_355_05258,
    __Cr___invoke_r_TNode_Word32T_Lambda_ref_Lambda_ref_355_50de4,
    __Cr___invoke_r_TNode_Word32T_Lambda_ref_Lambda_ref_355_85eb4,
    __Cr___invoke_r_TNode_Word32T_Lambda_ref_Lambda_ref_355_eb9af,
    __Cr___invoke_r_Type_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_355_43d40,
    __Cr___invoke_r_Type_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_355_66704,
    __Cr___invoke_r_Type_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_355_f0dcf,
    __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_184f9, __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_47f29,
    __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_60afc, __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_9f3a3,
    __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_b56f8, __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_c755c,
    __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_d1601, __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_d687e,
    __Cr___invoke_r_bool_Lambda_ref_InstanceType_Lambda_ref_InstanceType_ref_355_859e6,
    __Cr___invoke_r_bool_Lambda_ref_InstanceType_Lambda_ref_InstanceType_ref_355_a5aed,
    __Cr___invoke_r_bool_Lambda_ref_InstanceType_Lambda_ref_InstanceType_ref_355_b3541,
    __Cr___invoke_r_bool_Lambda_ref_IsStaticFlag_Lambda_ref_IsStaticFlag_ref_355_1d6d5,
    __Cr___invoke_r_bool_Lambda_ref_IsStaticFlag_Lambda_ref_IsStaticFlag_ref_355_70e84,
    __Cr___invoke_r_f32_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_355_2604a,
    __Cr___invoke_r_f32_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_355_2dbfc,
    __Cr___invoke_r_f32_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_355_309af,
    __Cr___invoke_r_f32_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_355_950c2,
    __Cr___invoke_r_f32_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_355_a579e,
    __Cr___invoke_r_f32_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_355_c6f19,
    __Cr___invoke_r_f32_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_355_d1cb3,
    __Cr___invoke_r_f64_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_355_0cf22,
    __Cr___invoke_r_f64_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_355_207f1,
    __Cr___invoke_r_f64_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_355_43874,
    __Cr___invoke_r_f64_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_355_494a3,
    __Cr___invoke_r_f64_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_355_52bf7,
    __Cr___invoke_r_f64_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_355_75e49,
    __Cr___invoke_r_f64_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_355_bec4c,
    __Cr___invoke_r_string_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_355_37977,
    __Cr___invoke_r_string_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_355_67a7d,
    __Cr___invoke_r_void_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_355_32437,
    __Cr___invoke_r_void_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_355_d110f,
    __Cr___invoke_r_void_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_355_f2934,
    __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_02cdb, __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_0f42a,
    __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_14172, __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_20dc4,
    __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_5a14e, __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_6d3ec,
    __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_70dd9, __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_aef65,
    __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_b24ac, __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_eae51,
    __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_f7f83, __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_fd7e0,
    __Cr___invoke_r_void_Lambda_ref_LiveRange_ptr_Lambda_ref_LiveRange_ptr_ref_355_3c62d,
    __Cr___invoke_r_void_Lambda_ref_LiveRange_ptr_Lambda_ref_LiveRange_ptr_ref_355_42725,
    __Cr___invoke_r_void_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_0d62a,
    __Cr___invoke_r_void_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_58885,
    __Cr___invoke_r_void_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_6953c,
    __Cr___invoke_r_void_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_9e99a,
    __Cr___invoke_r_void_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_fed6e,
    __Cr___invoke_r_void_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_355_3937a,
    __Cr___invoke_r_void_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_355_4fb9c,
    __Cr___invoke_r_void_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_355_99fad,
    __Cr___invoke_r_void_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_355_a2d31,
    __Cr___invoke_r_void_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_355_c6327,
    __Cr___invoke_r_void_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_355_e7dc8,
    __Cr___invoke_r_void_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_355_e948a,
    __Cr___invoke_r_void_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_355_ec4cd,
    __Cr___invoke_r_void_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_355_fa80f,
    __Cr___invoke_r_void_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_355_19669,
    __Cr___invoke_r_void_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_355_5ef46,
    __Cr___invoke_r_void_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_355_9243c,
    __Cr___invoke_r_void_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_355_9f5e2, __invoke_r_0e8a, __invoke_r_1dfd,
    __invoke_r_1ead, __invoke_r_4c38, __invoke_r_4f51, __invoke_r_4fc9, __invoke_r_73a0, __invoke_r_7483,
    __invoke_r_867f, __invoke_r_9799, __invoke_r_9c39, __invoke_r_BasicBlock_ptr_Lambda_ref,
    __invoke_r_Handle_Object_Lambda_ref, __invoke_r_MaybeHandle_Map_a003, __invoke_r_TNode_Boolean_2e09,
    __invoke_r_TNode_Boolean_576b, __invoke_r_TNode_Boolean_5cd4, __invoke_r_TNode_Boolean_aed7,
    __invoke_r_TNode_Boolean_f95b, __invoke_r_TNode_Number_3967, __invoke_r_TNode_Number_7964,
    __invoke_r_TNode_Number_796d, __invoke_r_TNode_Number_ec15, __invoke_r_Tagged_Smi_Lambda_ref_i32, __invoke_r_a58b,
    __invoke_r_b056, __invoke_r_b51f, __invoke_r_bd50, __invoke_r_bool_Lambda_ref_02f1,
    __invoke_r_bool_Lambda_ref_0dfe, __invoke_r_bool_Lambda_ref_1786, __invoke_r_bool_Lambda_ref_54dd,
    __invoke_r_bool_Lambda_ref_55bf, __invoke_r_bool_Lambda_ref_5cc4, __invoke_r_bool_Lambda_ref_654d,
    __invoke_r_bool_Lambda_ref_8513, __invoke_r_bool_Lambda_ref_b8f4, __invoke_r_bool_Lambda_ref_cd75,
    __invoke_r_bool_Lambda_ref_const_i8_ptr, __invoke_r_daf5, __invoke_r_dcad, __invoke_r_de13, __invoke_r_e4b4,
    __invoke_r_ec08, __invoke_r_ef74, __invoke_r_fcb3, __invoke_r_void_Lambda_ref_00ab,
    __invoke_r_void_Lambda_ref_03fa, __invoke_r_void_Lambda_ref_05ac, __invoke_r_void_Lambda_ref_0a7e,
    __invoke_r_void_Lambda_ref_0b86, __invoke_r_void_Lambda_ref_0c15, __invoke_r_void_Lambda_ref_0e9e,
    __invoke_r_void_Lambda_ref_147e, __invoke_r_void_Lambda_ref_14bb, __invoke_r_void_Lambda_ref_1dec,
    __invoke_r_void_Lambda_ref_2b62, __invoke_r_void_Lambda_ref_2cc9, __invoke_r_void_Lambda_ref_2f0d,
    __invoke_r_void_Lambda_ref_2f1a, __invoke_r_void_Lambda_ref_2fc1, __invoke_r_void_Lambda_ref_3098,
    __invoke_r_void_Lambda_ref_34ce, __invoke_r_void_Lambda_ref_3570, __invoke_r_void_Lambda_ref_40b6,
    __invoke_r_void_Lambda_ref_4826, __invoke_r_void_Lambda_ref_4c57, __invoke_r_void_Lambda_ref_503a,
    __invoke_r_void_Lambda_ref_534d, __invoke_r_void_Lambda_ref_5751, __invoke_r_void_Lambda_ref_5f9d,
    __invoke_r_void_Lambda_ref_62aa, __invoke_r_void_Lambda_ref_6890, __invoke_r_void_Lambda_ref_6a97,
    __invoke_r_void_Lambda_ref_6e7a, __invoke_r_void_Lambda_ref_774c, __invoke_r_void_Lambda_ref_7e11,
    __invoke_r_void_Lambda_ref_8193, __invoke_r_void_Lambda_ref_8381, __invoke_r_void_Lambda_ref_8abb,
    __invoke_r_void_Lambda_ref_8c03, __invoke_r_void_Lambda_ref_90ff, __invoke_r_void_Lambda_ref_9180,
    __invoke_r_void_Lambda_ref_96de, __invoke_r_void_Lambda_ref_996c, __invoke_r_void_Lambda_ref_OpIndex_Type_ref,
    __invoke_r_void_Lambda_ref_PromiseHandler, __invoke_r_void_Lambda_ref_TNode_Object,
    __invoke_r_void_Lambda_ref_a006, __invoke_r_void_Lambda_ref_a04d, __invoke_r_void_Lambda_ref_a08d,
    __invoke_r_void_Lambda_ref_a2ef, __invoke_r_void_Lambda_ref_a56c, __invoke_r_void_Lambda_ref_ac54,
    __invoke_r_void_Lambda_ref_b6a8, __invoke_r_void_Lambda_ref_bc24, __invoke_r_void_Lambda_ref_c04d,
    __invoke_r_void_Lambda_ref_c0b1, __invoke_r_void_Lambda_ref_c0b8, __invoke_r_void_Lambda_ref_c31d,
    __invoke_r_void_Lambda_ref_cfe9, __invoke_r_void_Lambda_ref_d470, __invoke_r_void_Lambda_ref_d67f,
    __invoke_r_void_Lambda_ref_d7f0, __invoke_r_void_Lambda_ref_dcdc, __invoke_r_void_Lambda_ref_dd4a,
    __invoke_r_void_Lambda_ref_e61f, __invoke_r_void_Lambda_ref_e704, __invoke_r_void_Lambda_ref_e706,
    __invoke_r_void_Lambda_ref_eb06, __invoke_r_void_Lambda_ref_ebd0, __invoke_r_void_Lambda_ref_f64,
    __invoke_r_void_Lambda_ref_fa14, __invoke_r_void_Lambda_ref_fcc4, __invoke_r_void_Lambda_ref_fdc0,
    __invoke_r_void_Lambda_ref_fed9, __invoke_r_void_fn_ref_35f4, __invoke_r_void_ptr_Lambda_ref_usize,
};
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
use crate::src::execution::isolate::{Isolate, Isolate_PromiseHandler};
use crate::src::handles::global_handles::GlobalHandles_PostGarbageCollectionProcessing_Lambda;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::finalization_registry_cleanup_task::FinalizationRegistryCleanupTask_RunInternal_Lambda;
use crate::src::heap::heap::Heap;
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
    MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3301, MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3372,
    MarkCompactCollector_FlushSFI_Lambda, MarkCompactCollector_ProcessJSWeakRefs_Lambda, ParallelItem,
};
use crate::src::heap::memory_measurement::{
    MemoryMeasurement_ScheduleGCTask_Lambda, MemoryMeasurement_ScheduleReportingTask_Lambda,
};
use crate::src::heap::scavenger::{
    ScavengerCollector_CollectGarbage_Lambda_1873, ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222,
};
use crate::src::ic::ic::KeyedStoreIC_UpdateStoreElement_Lambda;
use crate::src::inspector::inspected_context::InspectedContext;
use crate::src::inspector::v8_console::{V8Console_ProfileEnd_Lambda, V8Console_Profile_Lambda};
use crate::src::inspector::v8_console_message::{
    V8ConsoleMessageStorage_addMessage_Lambda, V8ConsoleMessageStorage_clear_Lambda,
};
use crate::src::inspector::v8_debugger::{
    V8Debugger_BreakOnInstrumentation_Lambda_670, V8Debugger_BreakOnInstrumentation_Lambda_680,
    V8Debugger_BreakOnInstrumentation_Lambda_699, V8Debugger_IsFunctionBlackboxed_Lambda,
    V8Debugger_ScriptCompiled_Lambda, V8Debugger_ShouldBeSkipped_Lambda, V8Debugger_ShouldEnterFunction_Lambda,
    V8Debugger_captureStackTrace_Lambda, V8Debugger_disable_Lambda, V8Debugger_handleProgramBreak_Lambda_528,
    V8Debugger_handleProgramBreak_Lambda_552, V8Debugger_handleProgramBreak_Lambda_564,
    V8Debugger_handleProgramBreak_Lambda_574, V8Debugger_quitMessageLoopIfAgentsFinishedInstrumentation_Lambda,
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
use crate::src::interpreter::bytecode_operands::OperandScale;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::interpreter::interpreter::Interpreter_Initialize_Lambda;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_graph_builder::{AllOfInstanceTypesAre_Lambda, MaglevGraphBuilder_VisitJumpLoop_Lambda};
use crate::src::objects::backing_store::BackingStore_Allocate_Lambda;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::debug_objects::DebugInfo;
use crate::src::objects::deoptimization_data::DeoptimizationLiteral_Read_Lambda_142;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::intl_objects::{
    AvailableCollations_Lambda, AvailableNumberingSystems_Lambda_2345, AvailableNumberingSystems_Lambda_2349,
};
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_locale::GetKeywordValuesFromLocale_Lambda;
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
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Boolean;
use crate::src::objects::shared_function_info::SharedFunctionInfo_Lambda;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Smi, internal_Tagged_c3d49};
use crate::src::profiler::heap_snapshot_generator::V8HeapExplorer_CollectTemporaryNativeContextTags_Lambda;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::wasm::turboshaft_graph_interface::{
    TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5818, TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5837,
    TurboshaftGraphBuildingInterface_ArrayFillImpl_Lambda,
};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_js::{
    WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda,
    WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda,
};
use crate::src::zone::zone::Zone;

pub unsafe fn __is_null_fn(__ptr: Option<unsafe fn(*mut Heap, usize, usize, bool)>) -> bool { !__ptr.is_some() }

impl __policy {
    /// Returns a pointer to a static policy object suitable for the functor
    /// type.
    #[inline]
    pub unsafe fn __function___create_Lambda_367_2aa15() -> *const Self {
        __function___policy___create_Lambda___policy_381_8ff86.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_dbfc6() -> *const Self {
        __function___policy___create_Lambda___policy_381_cca8c.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_bd215() -> *const Self {
        __function___policy___create_Lambda___policy_381_fefea.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_f0976() -> *const Self {
        __function___policy___create_Lambda___policy_381_563d0.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_2ee08() -> *const Self {
        __function___policy___create_Lambda___policy_381_1ee6c.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_8f4dd() -> *const Self {
        __function___policy___create_Lambda___policy_381_149a6.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_28c3d() -> *const Self {
        __function___policy___create_Lambda___policy_381_21ea6.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_3c38a() -> *const Self {
        __function___policy___create_Lambda___policy_381_9cd05.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_244c2() -> *const Self {
        __function___policy___create_Lambda___policy_381_4e35a.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_8e3ec() -> *const Self {
        __function___policy___create_Lambda___policy_381_f9e3c.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_ce19b() -> *const Self {
        __function___policy___create_Lambda___policy_381_73190.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_57b58() -> *const Self {
        __function___policy___create_Lambda___policy_381_dc1a7.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_1bfa1() -> *const Self {
        __function___policy___create_Lambda___policy_381_38df3.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_5a277() -> *const Self {
        __function___policy___create_Lambda___policy_381_d139f.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_ec5ce() -> *const Self {
        __function___policy___create_Lambda___policy_381_7bf41.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_2f2f4() -> *const Self {
        __function___policy___create_Lambda___policy_381_e09aa.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_6f3f0() -> *const Self {
        __function___policy___create_Lambda___policy_381_d5e98.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_0f805() -> *const Self {
        __function___policy___create_Lambda___policy_381_a2a7d.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_063c3() -> *const Self {
        __function___policy___create_Lambda___policy_381_8cc7d.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_8984e() -> *const Self {
        __function___policy___create_Lambda___policy_381_db02d.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_2eeae() -> *const Self {
        __function___policy___create_Lambda___policy_381_9718b.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_1b606() -> *const Self {
        __function___policy___create_Lambda___policy_381_ad7bd.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_95041() -> *const Self {
        __function___policy___create_Lambda___policy_381_7dcd2.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_d6d5f() -> *const Self {
        __function___policy___create_Lambda___policy_381_22ecd.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_37913() -> *const Self {
        __function___policy___create_Lambda___policy_381_a76f0.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_71e34() -> *const Self {
        __function___policy___create_Lambda___policy_381_61b93.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_e35a0() -> *const Self {
        __function___policy___create_Lambda___policy_381_4b70c.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_7da38() -> *const Self {
        __function___policy___create_Lambda___policy_381_61332.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_b13b6() -> *const Self {
        __function___policy___create_Lambda___policy_381_0bf9b.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_c1011() -> *const Self {
        __function___policy___create_Lambda___policy_381_0acef.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_85a95() -> *const Self {
        __function___policy___create_Lambda___policy_381_41a21.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_a2fb9() -> *const Self {
        __function___policy___create_Lambda___policy_381_f9fe4.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_a15a4() -> *const Self {
        __function___policy___create_Lambda___policy_381_d1508.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_5ac2f() -> *const Self {
        __function___policy___create_Lambda___policy_381_6c1f1.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_721b2() -> *const Self {
        __function___policy___create_Lambda___policy_381_17300.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_5d00e() -> *const Self {
        __function___policy___create_Lambda___policy_381_27bdf.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_e9c24() -> *const Self {
        __function___policy___create_Lambda___policy_381_7e77e.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_b53ea() -> *const Self {
        __function___policy___create_Lambda___policy_381_90eb6.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_19b04() -> *const Self {
        __function___policy___create_Lambda___policy_381_0e6d0.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_6f16b() -> *const Self {
        __function___policy___create_Lambda___policy_381_31e44.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_c2f5a() -> *const Self {
        __function___policy___create_Lambda___policy_381_d570c.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_795f7() -> *const Self {
        __function___policy___create_Lambda___policy_381_a358f.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_49133() -> *const Self {
        __function___policy___create_Lambda___policy_381_3fcf0.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_3f58b() -> *const Self {
        __function___policy___create_Lambda___policy_381_dd5dc.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_6e582() -> *const Self {
        __function___policy___create_Lambda___policy_381_ffab8.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_bd8f1() -> *const Self {
        __function___policy___create_Lambda___policy_381_17e0c.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_d66fa() -> *const Self {
        __function___policy___create_Lambda___policy_381_70665.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_c2baf() -> *const Self {
        __function___policy___create_Lambda___policy_381_1401b.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_8c2ba() -> *const Self {
        __function___policy___create_Lambda___policy_381_61a1d.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_93c84() -> *const Self {
        __function___policy___create_Lambda___policy_381_85f3d.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_cd82e() -> *const Self {
        __function___policy___create_Lambda___policy_381_6d656.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_78591() -> *const Self {
        __function___policy___create_Lambda___policy_381_c13a7.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_edbd8() -> *const Self {
        __function___policy___create_Lambda___policy_381_f048d.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_c1de9() -> *const Self {
        __function___policy___create_Lambda___policy_381_cb020.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_17187() -> *const Self {
        __function___policy___create_Lambda___policy_381_fa7d4.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_cc3a1() -> *const Self {
        __function___policy___create_Lambda___policy_381_53c9d.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_16d5e() -> *const Self {
        __function___policy___create_Lambda___policy_381_c7f64.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_8cddc() -> *const Self {
        __function___policy___create_Lambda___policy_381_633f4.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_4ac89() -> *const Self {
        __function___policy___create_Lambda___policy_381_f271a.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_30cbf() -> *const Self {
        __function___policy___create_Lambda___policy_381_965ad.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_a48c0() -> *const Self {
        __function___policy___create_Lambda___policy_381_bb9f2.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_03af6() -> *const Self {
        __function___policy___create_Lambda___policy_381_abea7.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_adb2e() -> *const Self {
        __function___policy___create_Lambda___policy_381_a7330.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_9e1c1() -> *const Self {
        __function___policy___create_Lambda___policy_381_ee340.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_b1f68() -> *const Self {
        __function___policy___create_Lambda___policy_381_f3017.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_3d26f() -> *const Self {
        __function___policy___create_Lambda___policy_381_5236c.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_cb85a() -> *const Self {
        __function___policy___create_Lambda___policy_381_fc3ca.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_6d700() -> *const Self {
        __function___policy___create_Lambda___policy_381_1189d.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_bed03() -> *const Self {
        __function___policy___create_Lambda___policy_381_8adfb.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_711dc() -> *const Self {
        __function___policy___create_Lambda___policy_381_7bda0.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_fb4ba() -> *const Self {
        __function___policy___create_Lambda___policy_381_853bb.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_b3d5f() -> *const Self {
        __function___policy___create_Lambda___policy_381_fffb0.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_e9e3b() -> *const Self {
        __function___policy___create_Lambda___policy_381_5ca6c.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_cc924() -> *const Self {
        __function___policy___create_Lambda___policy_381_5c910.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_7b435() -> *const Self {
        __function___policy___create_Lambda___policy_381_a7e05.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_89a84() -> *const Self {
        __function___policy___create_Lambda___policy_381_0fa06.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_d6308() -> *const Self {
        __function___policy___create_Lambda___policy_381_eb9c1.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_8846f() -> *const Self {
        __function___policy___create_Lambda___policy_381_b2ad6.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_58fbc() -> *const Self {
        __function___policy___create_Lambda___policy_381_a3b6d.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_b8805() -> *const Self {
        __function___policy___create_Lambda___policy_381_0e889.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_ede99() -> *const Self {
        __function___policy___create_Lambda___policy_381_14e0d.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_e56f7() -> *const Self {
        __function___policy___create_Lambda___policy_381_5b617.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_f224f() -> *const Self {
        __function___policy___create_Lambda___policy_381_9a216.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_cc747() -> *const Self {
        __function___policy___create_Lambda___policy_381_51fe2.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_62fdf() -> *const Self {
        __function___policy___create_Lambda___policy_381_6623f.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_69617() -> *const Self {
        __function___policy___create_Lambda___policy_381_a3bb0.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_3049f() -> *const Self {
        __function___policy___create_Lambda___policy_381_eb16f.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_0c5ee() -> *const Self {
        __function___policy___create_Lambda___policy_381_f01f5.p()
    }
}

pub static __function___policy___create_Lambda___policy_381_7bda0: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_34d7d),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_2dacb),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_a7e05: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_877ec),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_5f75d),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_965ad: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_bfa98),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_95c77),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_f271a: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_e1e46),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_1b518),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_fc3ca: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_0dc14),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_a3497),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_1401b: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_18ad5),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_ba61b),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_1189d: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_1aeee),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_f8f82),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_c7f64: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_3243d),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_1ae52),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_51fe2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_c2da2),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_7cb34),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_85f3d: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_3dba5),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_54e73),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_6623f: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_721f3),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_259c8),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_5236c: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_e2946),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_c6021),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_7dcd2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_45875),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_7c8ef),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_eb9c1: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_9cb04),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_0b0ae),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_27bdf: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_0d05e),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_baab8),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_5b617: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_ae701),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_24052),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_b2ad6: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_d8268),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_0aa15),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_cb020: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_acd83),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_d7fe7),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_0bf9b: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_1c970),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_21113),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_38df3: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_984ef),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_e0ee3),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_f048d: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_24bbb),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_56a8a),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_17300: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_d5b35),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_878bf),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_f9e3c: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_14030),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_4f053),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_61b93: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_c90e7),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_e0421),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_0e889: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_433e7),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_64e50),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_f9fe4: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_2a240),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_918df),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_9718b: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_805c9),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_7d65f),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_f01f5: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_a5a8d),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_28385),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_9cd05: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_5fd0a),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_154e2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_6c1f1: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_8b2bf),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_003c5),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_fa7d4: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_fc419),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_65ca6),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_a76f0: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_8ef43),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_6d7d5),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_4b70c: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_080cf),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_d94e9),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_8adfb: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_d8955),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_65ce2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_d1508: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_92d5c),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_5448f),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_70665: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_b0623),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_3e430),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_563d0: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_6fdf7),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_e7197),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_a7330: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_d45ee),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_10668),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_4e35a: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_07c80),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_f8616),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_ffab8: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_9ddab),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_f532f),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_3fcf0: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_0af77),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_78369),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_149a6: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_f9d97),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_56179),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_9a216: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_7bcc6),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_a0ccd),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_90eb6: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_9df88),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_8e80c),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_a2a7d: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_5d82b),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_273d2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_dc1a7: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_d39f9),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_995a4),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_0fa06: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_322aa),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_8152f),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_d5e98: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_3a05e),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_8b725),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_eb16f: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_2ebfb),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_55ff9),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_61332: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_4a891),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_3376c),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_21ea6: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_3af18),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_9bba1),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_ee340: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_2f85a),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_3ed44),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_ad7bd: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_af3fb),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_43c53),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_41a21: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_f4953),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_d987a),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_fffb0: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_31cc1),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_ff648),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_53c9d: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_ff50b),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_3572d),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_17e0c: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_65a56),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_75b4e),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_0e6d0: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_27498),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_ecc81),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_e09aa: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_08418),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_74ae4),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_fefea: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_aada5),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_fc43e),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_bb9f2: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_df5cf),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_e517b),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_6d656: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_16d81),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_8264b),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_a358f: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_584de),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_86fdb),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_73190: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_8db39),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_9447d),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_61a1d: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_87f6e),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_a48dc),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_7bf41: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_aa67f),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_3b444),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_5c910: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_b446c),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_27908),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_d570c: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_98abd),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_b2e34),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_14e0d: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_7a78b),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_0a3c5),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_a3bb0: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_e8677),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_6a524),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_633f4: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_81905),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_673f2),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_cca8c: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_fb1fb),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_b4919),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_0acef: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_ac7cc),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_397ce),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_a3b6d: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_11271),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_11cdc),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_c13a7: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_149b0),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_f637d),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_1ee6c: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_7883a),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_32af1),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_8cc7d: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_69783),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_059ef),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_22ecd: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_a9227),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_f5839),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_dd5dc: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_9f85f),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_82d3b),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_7e77e: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_77057),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_09f82),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_abea7: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_18758),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_ad7ee),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_853bb: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_cc1c9),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_4e847),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_8ff86: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_fd40b),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_2af8f),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_31e44: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_e6953),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_3ec30),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_f3017: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_9908f),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_c644b),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_db02d: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_5e5df),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_1b140),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_5ca6c: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_8f16a),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_ad5f0),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

pub static __function___policy___create_Lambda___policy_381_d139f: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_d23a7),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_87642),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

impl __policy {
    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_fd40b(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<CallOnce_1bec_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_aada5(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<BaselineCompiler_TryEmitInlineSmiCompare_17_652_645_Lambda>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_fb1fb(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<BaselineCompiler_TryEmitInlineSmiCompare_16_642_636_Lambda>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_6fdf7(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<AccessInfoFactory_ComputeAccessorDescriptorAccessInfo_Lambda>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_7883a(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<JSGraphAssembler_JSCallRuntime1_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_f9d97(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<JSGraphAssembler_JSCallRuntime2_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_3af18(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<ArrayBufferViewAccessBuilder_BuildLength_Lambda_629>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_5fd0a(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<ArrayBufferViewAccessBuilder_BuildLength_Lambda_678>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_07c80(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<ArrayBufferViewAccessBuilder_BuildLength_Lambda_700>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_14030(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_713,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_8db39(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<ArrayBufferViewAccessBuilder_BuildLength_Lambda_724>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_d39f9(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_741,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_984ef(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<ArrayBufferViewAccessBuilder_BuildLength_Lambda_752>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_d23a7(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<ArrayBufferViewAccessBuilder_BuildLength_Lambda_758>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_aa67f(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_800>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_08418(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_837>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_3a05e(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_850,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_5d82b(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_860>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_69783(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_877,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_5e5df(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_887>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_805c9(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_893>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_af3fb(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_927,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_45875(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_939,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_a9227(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_958,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_8ef43(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<JSCallReducerAssembler_ReduceStringPrototypeStartsWith_Lambda>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_c90e7(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1130,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_080cf(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1177,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_4a891(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1190,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_1c970(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1253,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_ac7cc(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1255,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_f4953(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1287,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_2a240(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1289,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_92d5c(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1327>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_8b2bf(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1349>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_d5b35(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1350>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_0d05e(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1359>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_77057(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1360>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_9df88(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1368>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_27498(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1451,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_e6953(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1497,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_98abd(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeForEach_Lambda,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_584de(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1842,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_0af77(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1982,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_9f85f(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_2011,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_9ddab(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2143,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_65a56(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2168,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_b0623(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeMap_Lambda,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_18ad5(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFilter_Lambda,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_87f6e(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFind_Lambda,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_3dba5(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeEverySome_Lambda,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_16d81(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2762,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_149b0(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2887,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_24bbb(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2932,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_acd83(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2934,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_fc419(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<JSCallReducerAssembler_ThrowIfNotCallable_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_ff50b(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5892,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_3243d(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<PromiseBuiltinReducerAssembler_CallPromiseExecutor_Lambda>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_81905(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<PromiseBuiltinReducerAssembler_CallPromiseReject_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_e1e46(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<JSCallReducerAssembler_JSCall2_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_bfa98(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<JSCallReducerAssembler_JSCall3_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_df5cf(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<JSCallReducerAssembler_JSCall4_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_18758(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1685,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_d45ee(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<JSTypedLowering_ReduceJSStoreContext_Lambda_1759>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_2f85a(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<JSTypedLowering_ReduceJSStoreContext_Lambda_1763>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_9908f(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1767>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_e2946(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1772>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_0dc14(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<MachineLoweringReducer_d739_ReduceNewArray_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_1aeee(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<MachineLoweringReducer_d739_ReduceDoubleArrayMinMax_Lambda>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_d8955(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<MachineLoweringReducer_d739_CreateSubstring_Lambda_2904>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_34d7d(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<MachineLoweringReducer_d739_CreateSubstring_Lambda_2915>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_cc1c9(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            MachineLoweringReducer_d739_ReduceStringLocaleCompareIntl_Lambda_3259,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_31cc1(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_415>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_8f16a(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<
            TypeInferenceReducer_RefineTypesAfterBranch_Lambda_246<EmitProjectionReducer_511d>,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_b446c(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_246>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_877ec(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<Debug_OnException_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_322aa(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<MarkCompactCollector_ClearNonLiveReferences_Lambda_2835>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_9cb04(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<V8Debugger_handleProgramBreak_Lambda_552>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_d8268(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<V8Debugger_ScriptCompiled_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_11271(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<V8Debugger_IsFunctionBlackboxed_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_433e7(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<V8Debugger_ShouldBeSkipped_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_7a78b(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<V8Debugger_ShouldEnterFunction_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_ae701(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<V8InspectorImpl_contextCreated_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_7bcc6(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<V8RuntimeAgentImpl_addBinding_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_c2da2(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<V8RuntimeAgentImpl_bindingCallback_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_721f3(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<V8HeapExplorer_CollectTemporaryNativeContextTags_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_e8677(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_void_ptr_411_3ddb3::<TurboshaftGraphBuildingInterface_ArrayFillImpl_Lambda>(p0)
    }

    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_320d6(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda;
        rt::new_at(
            rt::operator_new(size_of::<WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda>())
                as *mut WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda,
            WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda::v8_new_Lambda_ref_c9d32(f),
        ) as *mut rt::c_void
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_2ebfb(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_320d6(p0)
    }

    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_1d917(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda;
        rt::new_at(
            rt::operator_new(size_of::<WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda>())
                as *mut WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda,
            WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda::v8_new_Lambda_ref_52bb0(f),
        ) as *mut rt::c_void
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_a5a8d(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_1d917(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_2af8f(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<CallOnce_1bec_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_b4919(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<BaselineCompiler_TryEmitInlineSmiCompare_16_642_636_Lambda>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_fc43e(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<BaselineCompiler_TryEmitInlineSmiCompare_17_652_645_Lambda>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_e7197(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            AccessInfoFactory_ComputeAccessorDescriptorAccessInfo_Lambda,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_32af1(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<JSGraphAssembler_JSCallRuntime1_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_56179(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<JSGraphAssembler_JSCallRuntime2_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_9bba1(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<ArrayBufferViewAccessBuilder_BuildLength_Lambda_629>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_154e2(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<ArrayBufferViewAccessBuilder_BuildLength_Lambda_678>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_f8616(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<ArrayBufferViewAccessBuilder_BuildLength_Lambda_700>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_4f053(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_713,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_9447d(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<ArrayBufferViewAccessBuilder_BuildLength_Lambda_724>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_995a4(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_741,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_e0ee3(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<ArrayBufferViewAccessBuilder_BuildLength_Lambda_752>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_87642(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<ArrayBufferViewAccessBuilder_BuildLength_Lambda_758>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_3b444(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_800>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_74ae4(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_837>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_8b725(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_850,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_273d2(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_860>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_059ef(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_877,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_1b140(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_887>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_7d65f(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_893>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_43c53(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_927,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_7c8ef(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_939,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_f5839(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_958,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_6d7d5(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            JSCallReducerAssembler_ReduceStringPrototypeStartsWith_Lambda,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_e0421(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1130,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_d94e9(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1177,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_3376c(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1190,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_21113(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1253,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_397ce(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1255,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_d987a(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1287,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_918df(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1289,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_5448f(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1327,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_003c5(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1349,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_878bf(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1350,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_baab8(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1359,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_09f82(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1360,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_8e80c(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1368,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_ecc81(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1451,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_3ec30(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1497,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_b2e34(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeForEach_Lambda,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_86fdb(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1842,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_78369(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1982,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_82d3b(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_2011,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_f532f(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2143,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_75b4e(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2168,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_3e430(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeMap_Lambda,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_ba61b(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFilter_Lambda,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_a48dc(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFind_Lambda,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_54e73(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeEverySome_Lambda,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_8264b(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2762,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_f637d(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2887,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_56a8a(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2932,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_d7fe7(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2934,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_65ca6(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<JSCallReducerAssembler_ThrowIfNotCallable_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_3572d(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5892,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_1ae52(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<PromiseBuiltinReducerAssembler_CallPromiseExecutor_Lambda>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_673f2(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<PromiseBuiltinReducerAssembler_CallPromiseReject_Lambda>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_1b518(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<JSCallReducerAssembler_JSCall2_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_95c77(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<JSCallReducerAssembler_JSCall3_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_e517b(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<JSCallReducerAssembler_JSCall4_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_ad7ee(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1685,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_10668(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<JSTypedLowering_ReduceJSStoreContext_Lambda_1759>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_3ed44(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<JSTypedLowering_ReduceJSStoreContext_Lambda_1763>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_c644b(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1767,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_c6021(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1772,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_a3497(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<MachineLoweringReducer_d739_ReduceNewArray_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_f8f82(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<MachineLoweringReducer_d739_ReduceDoubleArrayMinMax_Lambda>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_65ce2(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<MachineLoweringReducer_d739_CreateSubstring_Lambda_2904>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_2dacb(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<MachineLoweringReducer_d739_CreateSubstring_Lambda_2915>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_4e847(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            MachineLoweringReducer_d739_ReduceStringLocaleCompareIntl_Lambda_3259,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_ff648(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_415>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_ad5f0(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<
            TypeInferenceReducer_RefineTypesAfterBranch_Lambda_246<EmitProjectionReducer_511d>,
        >(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_27908(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_246>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_5f75d(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<Debug_OnException_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_8152f(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<MarkCompactCollector_ClearNonLiveReferences_Lambda_2835>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_0b0ae(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<V8Debugger_handleProgramBreak_Lambda_552>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_0aa15(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<V8Debugger_ScriptCompiled_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_11cdc(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<V8Debugger_IsFunctionBlackboxed_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_64e50(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<V8Debugger_ShouldBeSkipped_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_0a3c5(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<V8Debugger_ShouldEnterFunction_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_24052(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<V8InspectorImpl_contextCreated_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_a0ccd(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<V8RuntimeAgentImpl_addBinding_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_7cb34(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<V8RuntimeAgentImpl_bindingCallback_Lambda>(p0)
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_259c8(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<V8HeapExplorer_CollectTemporaryNativeContextTags_Lambda>(
            p0,
        )
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_6a524(p0: *mut rt::c_void) {
        Self::__function___large_destroy_void_ptr_417_d559d::<TurboshaftGraphBuildingInterface_ArrayFillImpl_Lambda>(p0)
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_bfc8b(__s: *mut rt::c_void) {
        if !(__s as *mut WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda).is_null() {
            WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda::dtor(
                __s as *mut WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda,
            );
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_55ff9(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_bfc8b(p0)
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_a904f(__s: *mut rt::c_void) {
        if !(__s as *mut WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda).is_null() {
            WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda::dtor(
                __s as *mut WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda,
            );
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_28385(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_a904f(p0)
    }
}

impl __function___policy_func_fn_7cd81 {
    #[inline]
    pub unsafe fn __function___empty_func___policy_storage_ptr_i8_ptr_f276a(
        p1: *const __policy_storage,
        p2: *const i8,
    ) -> bool {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_i8_ptr_450_611b1(
        __buf: *const __policy_storage,
        __args: *const i8,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AvailableNumberingSystems_Lambda_2349;
        __invoke_r_bool_Lambda_ref_const_i8_ptr(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_fn_i8_ptr(__buf: *const __policy_storage, __args: *const i8) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Option<unsafe fn(*const i8) -> bool>;
        __invoke_r_fn_ref_T_355::<*const i8>(*func, __args)
    }

    #[inline]
    pub unsafe fn __function_new_6f33c() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__function___empty_func___policy_storage_ptr_i8_ptr_f276a),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_540e3(
        this: *mut Self,
        __f: *mut AvailableNumberingSystems_Lambda_2349,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const AvailableNumberingSystems_Lambda_2349>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_i8_ptr_450_611b1);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut AvailableNumberingSystems_Lambda_2349;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<AvailableNumberingSystems_Lambda_2349>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_fn_0_fn_ref_460_22107(this: *mut Self, __f: Option<unsafe fn(*const i8) -> bool>) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_fn_105_2f88f::<*const i8>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__call_func_fn_i8_ptr);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Option<unsafe fn(*const i8) -> bool>, __f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Option<unsafe fn(*const i8) -> bool>>())
                    as *mut Option<unsafe fn(*const i8) -> bool>,
                __f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_d4e56(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_c8253 {
    #[inline]
    pub unsafe fn __function___empty_func___policy_storage_ptr_i32_b580a(p1: *const __policy_storage, p2: i32) -> bool {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function_new_92cd6() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__function___empty_func___policy_storage_ptr_i32_b580a),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_0f64b(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_500a3 {
    #[inline]
    pub unsafe fn __function___empty_func___policy_storage_ptr_i32_241f7(p1: *const __policy_storage, p2: i32) -> i32 {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function_new_7407d() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__function___empty_func___policy_storage_ptr_i32_241f7),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_ab652(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_1e86d {
    #[inline]
    pub unsafe fn __empty_func_isize(p1: *const __policy_storage, p2: isize) -> isize {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function_new_e5f39() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__empty_func_isize),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_83a32(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_97b6c {
    #[inline]
    pub unsafe fn __function___empty_func___policy_storage_ptr_i8_ptr_fb157(
        ret: *mut basic_string<i8>,
        p1: *const __policy_storage,
        p2: *const i8,
    ) {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_i8_ptr_450_245cc(
        ret: *mut basic_string<i8>,
        __buf: *const __policy_storage,
        __args: *const i8,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AvailableCollations_Lambda;
        __Cr___invoke_r_string_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_355_37977(ret, func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_i8_ptr_450_27423(
        ret: *mut basic_string<i8>,
        __buf: *const __policy_storage,
        __args: *const i8,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AvailableNumberingSystems_Lambda_2345;
        __Cr___invoke_r_string_Lambda_ref_const_i8_ptr_Lambda_ref_i8_ptr_ref_355_67a7d(ret, func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_i8_ptr_450_415ae(
        ret: *mut basic_string<i8>,
        __buf: *const __policy_storage,
        __args: *const i8,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GetKeywordValuesFromLocale_Lambda<Collator>;
        __invoke_r_i8_ptr_ref::<Collator>(ret, func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_i8_ptr_450_442b4(
        ret: *mut basic_string<i8>,
        __buf: *const __policy_storage,
        __args: *const i8,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GetKeywordValuesFromLocale_Lambda<Calendar>;
        __invoke_r_i8_ptr_ref::<Calendar>(ret, func, __args);
    }

    #[inline]
    pub unsafe fn __function_new_9ba9f() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__function___empty_func___policy_storage_ptr_i8_ptr_fb157),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_d3384(this: *mut Self, __f: *mut AvailableCollations_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const AvailableCollations_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_i8_ptr_450_245cc);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut AvailableCollations_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<AvailableCollations_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_79d45(
        this: *mut Self,
        __f: *mut AvailableNumberingSystems_Lambda_2345,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const AvailableNumberingSystems_Lambda_2345>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_i8_ptr_450_27423);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut AvailableNumberingSystems_Lambda_2345;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<AvailableNumberingSystems_Lambda_2345>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_f17a2(
        this: *mut Self,
        __f: *mut GetKeywordValuesFromLocale_Lambda<Collator>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const GetKeywordValuesFromLocale_Lambda<Collator>>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_i8_ptr_450_415ae);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut GetKeywordValuesFromLocale_Lambda<Collator>, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<GetKeywordValuesFromLocale_Lambda<Collator>>())
                    as *mut GetKeywordValuesFromLocale_Lambda<Collator>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b3498(
        this: *mut Self,
        __f: *mut GetKeywordValuesFromLocale_Lambda<Calendar>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const GetKeywordValuesFromLocale_Lambda<Calendar>>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_i8_ptr_450_442b4);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut GetKeywordValuesFromLocale_Lambda<Calendar>, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<GetKeywordValuesFromLocale_Lambda<Calendar>>())
                    as *mut GetKeywordValuesFromLocale_Lambda<Calendar>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_d7d0d(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __policy_func<unsafe fn(*mut vector_string, *const __policy_storage)> {
    #[inline]
    pub unsafe fn __function___empty_func___policy_storage_ptr_8ac0d(
        ret: *mut vector_string,
        p1: *const __policy_storage,
    ) {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function_new_64606() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__function___empty_func___policy_storage_ptr_8ac0d),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_0ba55(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_5a7a5(__f: *mut Self) -> Self {
        let this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__destroy.is_some() {
            (*__f).__policy_ = __policy::__function___create_empty_0c0a7();
            (*__f).__func_ = None;
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_ecec4(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }

    #[inline]
    pub unsafe fn __function_op_assign_mutrtcvoid_a724a(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy_;
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        (*this).__func_ = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf_.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> usize> {
    #[inline]
    pub unsafe fn __function___empty_func___policy_storage_ptr_844f2(p1: *const __policy_storage) -> usize {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function_new_5568c() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__function___empty_func___policy_storage_ptr_844f2),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_97faf(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_7f598 {
    #[inline]
    pub unsafe fn __function___empty_func___policy_storage_ptr_usize_da7e7(
        p1: *const __policy_storage,
        p2: usize,
    ) -> usize {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function_new_864c7() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__function___empty_func___policy_storage_ptr_usize_da7e7),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_4fcd5(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_04e56 {
    #[inline]
    pub unsafe fn __empty_func_Float32_ref(p1: *const __policy_storage, p2: *mut Float32) -> Float32 {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function_new_01142() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__empty_func_Float32_ref),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_d6844(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_f5b18 {
    #[inline]
    pub unsafe fn __empty_func_Float64_ref(p1: *const __policy_storage, p2: *mut Float64) -> Float64 {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function_new_25b42() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__empty_func_Float64_ref),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_a5d7e(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_f4a37 {
    #[inline]
    pub unsafe fn __empty_func_Handle_Map_ref(p1: *const __policy_storage, p2: *mut Handle<Map>) -> MaybeHandle<Map> {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __call_func_Lambda_Handle_Map_ref(
        __buf: *const __policy_storage,
        __args: Handle<Map>,
    ) -> MaybeHandle<Map> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut KeyedStoreIC_UpdateStoreElement_Lambda;
        __invoke_r_MaybeHandle_Map_a003(func, __args)
    }

    pub unsafe fn __call_func_Lambda_plain_Handle_Map_ref(
        p0: *const __policy_storage,
        p1: *mut Handle<Map>,
    ) -> MaybeHandle<Map> {
        Self::__call_func_Lambda_Handle_Map_ref(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function_new_ce2b9() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__empty_func_Handle_Map_ref),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_37e85(
        this: *mut Self,
        __f: *mut KeyedStoreIC_UpdateStoreElement_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const KeyedStoreIC_UpdateStoreElement_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__call_func_Lambda_plain_Handle_Map_ref);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut KeyedStoreIC_UpdateStoreElement_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<KeyedStoreIC_UpdateStoreElement_Lambda>())
                    as *mut KeyedStoreIC_UpdateStoreElement_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_4b748(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_85a1a {
    #[inline]
    pub unsafe fn __function___empty_func___policy_storage_ptr_c8e62(p1: *const __policy_storage) -> TNode<Boolean> {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_01058(
        __buf: *const __policy_storage,
    ) -> TNode<Boolean> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4339;
        __Cr___invoke_r_TNode_Boolean_Lambda_ref_Lambda_ref_355_587d4(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_e5873(
        __buf: *const __policy_storage,
    ) -> TNode<Boolean> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4340;
        __Cr___invoke_r_TNode_Boolean_Lambda_ref_Lambda_ref_355_bf530(func)
    }

    #[inline]
    pub unsafe fn __function_new_89b29() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__function___empty_func___policy_storage_ptr_c8e62),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_6b7ba(
        this: *mut Self,
        __f: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4339,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<
            *const JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4339,
        >(__f)
        {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_01058);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4339, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(rt::operator_new(size_of::<JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4339>()) as *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4339, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_cf2fa(
        this: *mut Self,
        __f: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4340,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<
            *const JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4340,
        >(__f)
        {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_e5873);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4340, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(rt::operator_new(size_of::<JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4340>()) as *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4340, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_64b25(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_8f6cd(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_52510 {
    #[inline]
    pub unsafe fn __function___empty_func___policy_storage_ptr_TNode_Number_ref_1b3ec(
        p1: *const __policy_storage,
        p2: *mut TNode_Number,
    ) -> TNode<Boolean> {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_58107(
        __buf: *const __policy_storage,
        __args: TNode_Number,
    ) -> TNode<Boolean> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2120;
        __invoke_r_TNode_Boolean_f95b(func, __args)
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_0c230(
        p0: *const __policy_storage,
        p1: *mut TNode_Number,
    ) -> TNode<Boolean> {
        Self::__function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_58107(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_e3d31(
        __buf: *const __policy_storage,
        __args: TNode_Number,
    ) -> TNode<Boolean> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2124;
        __invoke_r_TNode_Boolean_5cd4(func, __args)
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_94831(
        p0: *const __policy_storage,
        p1: *mut TNode_Number,
    ) -> TNode<Boolean> {
        Self::__function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_e3d31(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_7e2ce(
        __buf: *const __policy_storage,
        __args: TNode_Number,
    ) -> TNode<Boolean> {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut JSCallReducerAssembler_ForZeroUntil_Lambda_305;
        __invoke_r_TNode_Boolean_576b(func, __args)
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_d49a7(
        p0: *const __policy_storage,
        p1: *mut TNode_Number,
    ) -> TNode<Boolean> {
        Self::__function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_7e2ce(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_6f91c(
        __buf: *const __policy_storage,
        __args: TNode_Number,
    ) -> TNode<Boolean> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut JSCallReducerAssembler_Forever_Lambda;
        __invoke_r_TNode_Boolean_2e09(func, __args)
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_e6607(
        p0: *const __policy_storage,
        p1: *mut TNode_Number,
    ) -> TNode<Boolean> {
        Self::__function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_6f91c(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_f9208(
        __buf: *const __policy_storage,
        __args: TNode_Number,
    ) -> TNode<Boolean> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerAssembler_For1ZeroUntil_Lambda_389;
        __invoke_r_TNode_Boolean_aed7(func, __args)
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_8a277(
        p0: *const __policy_storage,
        p1: *mut TNode_Number,
    ) -> TNode<Boolean> {
        Self::__function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_f9208(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function_new_9d452() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__function___empty_func___policy_storage_ptr_TNode_Number_ref_1b3ec),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_11d1a(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2120,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2120>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_0c230);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2120,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2120>(),
                ) as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2120,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_86bd7(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2124,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2124>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_94831);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2124,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2124>(),
                ) as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2124,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_0cbad(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ForZeroUntil_Lambda_305,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ForZeroUntil_Lambda_305>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_d49a7);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut JSCallReducerAssembler_ForZeroUntil_Lambda_305, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_ForZeroUntil_Lambda_305>())
                    as *mut JSCallReducerAssembler_ForZeroUntil_Lambda_305,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_c81da(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_Forever_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_Forever_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_e6607);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut JSCallReducerAssembler_Forever_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_Forever_Lambda>())
                    as *mut JSCallReducerAssembler_Forever_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_95cab(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_For1ZeroUntil_Lambda_389,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_For1ZeroUntil_Lambda_389>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_8a277);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut JSCallReducerAssembler_For1ZeroUntil_Lambda_389, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_For1ZeroUntil_Lambda_389>())
                    as *mut JSCallReducerAssembler_For1ZeroUntil_Lambda_389,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_6f7f7(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_53d92(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_d21a3 {
    #[inline]
    pub unsafe fn __function___empty_func___policy_storage_ptr_ed3bb(p1: *const __policy_storage) -> TNode<Object> {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_561b6(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = *(*__buf).__large() as *mut JSGraphAssembler_JSCallRuntime1_Lambda;
        __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_407a4(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_0627f(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = *(*__buf).__large() as *mut JSGraphAssembler_JSCallRuntime2_Lambda;
        __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_50af4(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_315ae(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = *(*__buf).__large() as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1497;
        __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_92d52(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_ce141(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func =
            *(*__buf).__large() as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_2011;
        __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_f6a69(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_858c7(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func =
            *(*__buf).__large() as *mut JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5892;
        __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_ed59e(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_a5544(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5901;
        __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_f5497(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_e48fb(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = *(*__buf).__large() as *mut PromiseBuiltinReducerAssembler_CallPromiseExecutor_Lambda;
        __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_71cba(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_05e43(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = *(*__buf).__large() as *mut PromiseBuiltinReducerAssembler_CallPromiseReject_Lambda;
        __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_78867(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_c886e(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = *(*__buf).__large() as *mut JSCallReducerAssembler_JSCall2_Lambda;
        __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_4c680(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_528e0(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = *(*__buf).__large() as *mut JSCallReducerAssembler_JSCall3_Lambda;
        __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_cd914(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_b60c4(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = *(*__buf).__large() as *mut JSCallReducerAssembler_JSCall4_Lambda;
        __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_11642(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_00599(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut JSCallReducerAssembler_CopyNode_Lambda;
        __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_0e412(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_e8b40(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSTypedLowering_ReduceJSLoadContext_Lambda_1665;
        __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_3ad58(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_1a66a(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSTypedLowering_ReduceJSLoadContext_Lambda_1666;
        __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_7aa9d(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_0cdff(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1670;
        __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_79ad1(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_56a64(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1680;
        __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_09da4(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_ab6f9(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = *(*__buf).__large() as *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1685;
        __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_207fe(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_7772e(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1689;
        __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_404a2(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_7cc6f(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1694;
        __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_1c240(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_4a16a(
        __buf: *const __policy_storage,
    ) -> TNode<Object> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1703;
        __Cr___invoke_r_TNode_Object_Lambda_ref_Lambda_ref_355_0d88c(func)
    }

    #[inline]
    pub unsafe fn __function_new_475d4() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__function___empty_func___policy_storage_ptr_ed3bb),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_0d714(
        this: *mut Self,
        __f: *mut JSGraphAssembler_JSCallRuntime1_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSGraphAssembler_JSCallRuntime1_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_561b6);
        (*this).__policy_ = __policy::__function___create_Lambda_367_2ee08();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut JSGraphAssembler_JSCallRuntime1_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSGraphAssembler_JSCallRuntime1_Lambda>())
                    as *mut JSGraphAssembler_JSCallRuntime1_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_025a8(
        this: *mut Self,
        __f: *mut JSGraphAssembler_JSCallRuntime2_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSGraphAssembler_JSCallRuntime2_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_0627f);
        (*this).__policy_ = __policy::__function___create_Lambda_367_8f4dd();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut JSGraphAssembler_JSCallRuntime2_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSGraphAssembler_JSCallRuntime2_Lambda>())
                    as *mut JSGraphAssembler_JSCallRuntime2_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b9a13(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1497,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1497>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_315ae);
        (*this).__policy_ = __policy::__function___create_Lambda_367_6f16b();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1497,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1497>())
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1497,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_2e138(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_2011,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_2011>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_ce141);
        (*this).__policy_ = __policy::__function___create_Lambda_367_3f58b();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_2011,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_2011>())
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_2011,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_979d3(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5892,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5892>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_858c7);
        (*this).__policy_ = __policy::__function___create_Lambda_367_cc3a1();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5892,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5892>(),
                ) as *mut JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5892,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_747c2(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5901,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5901>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_a5544);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5901,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5901>(),
                ) as *mut JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5901,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_6dcec(
        this: *mut Self,
        __f: *mut PromiseBuiltinReducerAssembler_CallPromiseExecutor_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const PromiseBuiltinReducerAssembler_CallPromiseExecutor_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_e48fb);
        (*this).__policy_ = __policy::__function___create_Lambda_367_16d5e();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut PromiseBuiltinReducerAssembler_CallPromiseExecutor_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<PromiseBuiltinReducerAssembler_CallPromiseExecutor_Lambda>())
                    as *mut PromiseBuiltinReducerAssembler_CallPromiseExecutor_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_559c0(
        this: *mut Self,
        __f: *mut PromiseBuiltinReducerAssembler_CallPromiseReject_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const PromiseBuiltinReducerAssembler_CallPromiseReject_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_05e43);
        (*this).__policy_ = __policy::__function___create_Lambda_367_8cddc();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut PromiseBuiltinReducerAssembler_CallPromiseReject_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<PromiseBuiltinReducerAssembler_CallPromiseReject_Lambda>())
                    as *mut PromiseBuiltinReducerAssembler_CallPromiseReject_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_ec02f(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_JSCall2_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_JSCall2_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_c886e);
        (*this).__policy_ = __policy::__function___create_Lambda_367_4ac89();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut JSCallReducerAssembler_JSCall2_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_JSCall2_Lambda>())
                    as *mut JSCallReducerAssembler_JSCall2_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b719b(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_JSCall3_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_JSCall3_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_528e0);
        (*this).__policy_ = __policy::__function___create_Lambda_367_30cbf();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut JSCallReducerAssembler_JSCall3_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_JSCall3_Lambda>())
                    as *mut JSCallReducerAssembler_JSCall3_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_97754(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_JSCall4_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_JSCall4_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_b60c4);
        (*this).__policy_ = __policy::__function___create_Lambda_367_a48c0();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut JSCallReducerAssembler_JSCall4_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_JSCall4_Lambda>())
                    as *mut JSCallReducerAssembler_JSCall4_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_624c3(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_CopyNode_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_CopyNode_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_00599);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut JSCallReducerAssembler_CopyNode_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_CopyNode_Lambda>())
                    as *mut JSCallReducerAssembler_CopyNode_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_89e4b(
        this: *mut Self,
        __f: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_1665,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSTypedLowering_ReduceJSLoadContext_Lambda_1665>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_e8b40);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut JSTypedLowering_ReduceJSLoadContext_Lambda_1665, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSTypedLowering_ReduceJSLoadContext_Lambda_1665>())
                    as *mut JSTypedLowering_ReduceJSLoadContext_Lambda_1665,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_25a4d(
        this: *mut Self,
        __f: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_1666,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSTypedLowering_ReduceJSLoadContext_Lambda_1666>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_1a66a);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut JSTypedLowering_ReduceJSLoadContext_Lambda_1666, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSTypedLowering_ReduceJSLoadContext_Lambda_1666>())
                    as *mut JSTypedLowering_ReduceJSLoadContext_Lambda_1666,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b27a2(
        this: *mut Self,
        __f: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1670,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1670>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_0cdff);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1670,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1670>())
                    as *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1670,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_1ee52(
        this: *mut Self,
        __f: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1680,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1680>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_56a64);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1680,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1680>())
                    as *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1680,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_96b46(
        this: *mut Self,
        __f: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1685,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1685>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_ab6f9);
        (*this).__policy_ = __policy::__function___create_Lambda_367_03af6();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1685,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1685>())
                    as *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1685,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_a23e3(
        this: *mut Self,
        __f: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1689,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1689>(__f)
        {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_7772e);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1689,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1689,
                >())
                    as *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1689,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_e6740(
        this: *mut Self,
        __f: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1694,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1694>(__f)
        {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_7cc6f);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1694,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1694,
                >())
                    as *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1694,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_bff20(
        this: *mut Self,
        __f: *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1703,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1703>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_4a16a);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1703,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1703>())
                    as *mut JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1703,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_f6023(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_ebf2c(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_09280 {
    #[inline]
    pub unsafe fn __function___empty_func___policy_storage_ptr_9cd93(p1: *const __policy_storage) -> TNode<String_> {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_1ee91(
        __buf: *const __policy_storage,
    ) -> TNode<String_> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1252;
        __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_c6488(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_9b132(
        __buf: *const __policy_storage,
    ) -> TNode<String_> {
        let func = *(*__buf).__large() as *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1253;
        __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_b1e02(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_29d7b(
        __buf: *const __policy_storage,
    ) -> TNode<String_> {
        let func =
            *(*__buf).__large() as *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1255;
        __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_4d0a3(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_31787(
        __buf: *const __policy_storage,
    ) -> TNode<String_> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1261;
        __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_b29ab(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_48cec(
        __buf: *const __policy_storage,
    ) -> TNode<String_> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1326;
        __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_e4287(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_a0541(
        __buf: *const __policy_storage,
    ) -> TNode<String_> {
        let func = *(*__buf).__large() as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1327;
        __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_9c4a1(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_55651(
        __buf: *const __policy_storage,
    ) -> TNode<String_> {
        let func = *(*__buf).__large() as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1368;
        __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_1c02a(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_3ab3e(
        __buf: *const __policy_storage,
    ) -> TNode<String_> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1369;
        __Cr___invoke_r_TNode_String__Lambda_ref_Lambda_ref_355_0f834(func)
    }

    #[inline]
    pub unsafe fn __function_new_4fd9f() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__function___empty_func___policy_storage_ptr_9cd93),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_539a5(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1252,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1252>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_1ee91);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1252,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1252>())
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1252,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_5f363(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1253,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1253>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_9b132);
        (*this).__policy_ = __policy::__function___create_Lambda_367_b13b6();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1253,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1253>())
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1253,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_76aec(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1255,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1255>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_29d7b);
        (*this).__policy_ = __policy::__function___create_Lambda_367_c1011();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1255,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1255>())
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1255,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_35ac7(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1261,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1261>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_31787);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1261,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1261>())
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1261,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_12e6f(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1326,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1326>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_48cec);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1326,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1326>())
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1326,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_0588a(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1327,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1327>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_a0541);
        (*this).__policy_ = __policy::__function___create_Lambda_367_a15a4();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1327,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1327>())
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1327,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_55a8e(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1368,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1368>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_55651);
        (*this).__policy_ = __policy::__function___create_Lambda_367_b53ea();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1368,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1368>())
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1368,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_19222(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1369,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1369>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_3ab3e);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1369,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1369>())
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1369,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_49b9d(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_0a6d3(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_ff567 {
    #[inline]
    pub unsafe fn __function___empty_func___policy_storage_ptr_6add1(p1: *const __policy_storage) -> TNode<UintPtrT> {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_3115c(
        __buf: *const __policy_storage,
    ) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_629;
        __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_3861a(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_23b6e(
        __buf: *const __policy_storage,
    ) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_678;
        __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_ce7b4(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_3e615(
        __buf: *const __policy_storage,
    ) -> TNode<UintPtrT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_693;
        __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_06f3d(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_6aa17(
        __buf: *const __policy_storage,
    ) -> TNode<UintPtrT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_694;
        __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_69ff5(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_ace30(
        __buf: *const __policy_storage,
    ) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_700;
        __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_ac338(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_d70c2(
        __buf: *const __policy_storage,
    ) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_713;
        __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_adb04(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_49279(
        __buf: *const __policy_storage,
    ) -> TNode<UintPtrT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_718;
        __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_1c723(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_12713(
        __buf: *const __policy_storage,
    ) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_724;
        __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_1a3c7(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_09695(
        __buf: *const __policy_storage,
    ) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_741;
        __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_59ed0(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_38366(
        __buf: *const __policy_storage,
    ) -> TNode<UintPtrT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_746;
        __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_4e53a(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_8f6a6(
        __buf: *const __policy_storage,
    ) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_752;
        __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_816a3(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_0e7db(
        __buf: *const __policy_storage,
    ) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_758;
        __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_82ce8(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_5cdc6(
        __buf: *const __policy_storage,
    ) -> TNode<UintPtrT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_773;
        __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_e24c9(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_71e94(
        __buf: *const __policy_storage,
    ) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_800;
        __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_4f6bd(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_aa46a(
        __buf: *const __policy_storage,
    ) -> TNode<UintPtrT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_814;
        __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_86d42(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_06699(
        __buf: *const __policy_storage,
    ) -> TNode<UintPtrT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_815;
        __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_a0355(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_25039(
        __buf: *const __policy_storage,
    ) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_837;
        __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_14e7d(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_e7006(
        __buf: *const __policy_storage,
    ) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_850;
        __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_9c121(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_4af9b(
        __buf: *const __policy_storage,
    ) -> TNode<UintPtrT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_854;
        __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_24e67(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_70f6a(
        __buf: *const __policy_storage,
    ) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_860;
        __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_fcbe5(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_9f39e(
        __buf: *const __policy_storage,
    ) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_877;
        __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_f0a30(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_d6bf6(
        __buf: *const __policy_storage,
    ) -> TNode<UintPtrT> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_881;
        __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_50e6a(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_c0be4(
        __buf: *const __policy_storage,
    ) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_887;
        __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_417a0(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_7df4b(
        __buf: *const __policy_storage,
    ) -> TNode<UintPtrT> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_893;
        __Cr___invoke_r_TNode_UintPtrT_Lambda_ref_Lambda_ref_355_65391(func)
    }

    #[inline]
    pub unsafe fn __function_new_41a2a() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__function___empty_func___policy_storage_ptr_6add1),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_54a43(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_629,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ArrayBufferViewAccessBuilder_BuildLength_Lambda_629>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_3115c);
        (*this).__policy_ = __policy::__function___create_Lambda_367_28c3d();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_629,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilder_BuildLength_Lambda_629>())
                    as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_629,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_7e624(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_678,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ArrayBufferViewAccessBuilder_BuildLength_Lambda_678>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_23b6e);
        (*this).__policy_ = __policy::__function___create_Lambda_367_3c38a();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_678,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilder_BuildLength_Lambda_678>())
                    as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_678,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_06065(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_693,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_693>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_3e615);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_693,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_693>())
                    as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_693,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_2027b(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_694,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_694>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_6aa17);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_694,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_694>())
                    as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_694,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_e12ec(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_700,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ArrayBufferViewAccessBuilder_BuildLength_Lambda_700>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_ace30);
        (*this).__policy_ = __policy::__function___create_Lambda_367_244c2();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_700,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilder_BuildLength_Lambda_700>())
                    as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_700,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_c9799(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_713,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_713>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_d70c2);
        (*this).__policy_ = __policy::__function___create_Lambda_367_8e3ec();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_713,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_713>())
                    as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_713,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_770fb(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_718,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_718>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_49279);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_718,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_718>())
                    as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_718,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_53abf(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_724,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ArrayBufferViewAccessBuilder_BuildLength_Lambda_724>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_12713);
        (*this).__policy_ = __policy::__function___create_Lambda_367_ce19b();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_724,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilder_BuildLength_Lambda_724>())
                    as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_724,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_389f7(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_741,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_741>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_09695);
        (*this).__policy_ = __policy::__function___create_Lambda_367_57b58();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_741,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_741>())
                    as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_741,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_8dfc4(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_746,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_746>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_38366);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_746,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_746>())
                    as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_746,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_a85dd(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_752,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ArrayBufferViewAccessBuilder_BuildLength_Lambda_752>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_8f6a6);
        (*this).__policy_ = __policy::__function___create_Lambda_367_1bfa1();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_752,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilder_BuildLength_Lambda_752>())
                    as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_752,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_fea63(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_758,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ArrayBufferViewAccessBuilder_BuildLength_Lambda_758>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_0e7db);
        (*this).__policy_ = __policy::__function___create_Lambda_367_5a277();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_758,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilder_BuildLength_Lambda_758>())
                    as *mut ArrayBufferViewAccessBuilder_BuildLength_Lambda_758,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_ad9ab(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_773,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_773>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_5cdc6);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_773,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_773>())
                    as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_773,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_a047f(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_800,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_800>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_71e94);
        (*this).__policy_ = __policy::__function___create_Lambda_367_ec5ce();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_800,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_800>())
                    as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_800,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_4be6a(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_814,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_814>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_aa46a);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_814,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_814>())
                    as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_814,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b7557(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_815,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_815>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_06699);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_815,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_815>())
                    as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_815,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_00ebd(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_837,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_837>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_25039);
        (*this).__policy_ = __policy::__function___create_Lambda_367_2f2f4();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_837,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_837>())
                    as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_837,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_2a044(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_850,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_850>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_e7006);
        (*this).__policy_ = __policy::__function___create_Lambda_367_6f3f0();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_850,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_850>())
                    as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_850,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_623fe(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_854,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_854>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_4af9b);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_854,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_854>())
                    as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_854,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_1481b(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_860,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_860>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_70f6a);
        (*this).__policy_ = __policy::__function___create_Lambda_367_0f805();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_860,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_860>())
                    as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_860,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_7b34a(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_877,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_877>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_9f39e);
        (*this).__policy_ = __policy::__function___create_Lambda_367_063c3();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_877,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_877>())
                    as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_877,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_d8829(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_881,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_881>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_d6bf6);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_881,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_881>())
                    as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_881,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_f3f5c(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_887,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_887>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_c0be4);
        (*this).__policy_ = __policy::__function___create_Lambda_367_8984e();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_887,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_887>())
                    as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_887,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_c2757(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_893,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_893>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_7df4b);
        (*this).__policy_ = __policy::__function___create_Lambda_367_2eeae();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_893,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_893>())
                    as *mut ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_893,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_47208(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_c156f(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> TNode_Number> {
    #[inline]
    pub unsafe fn __function___empty_func___policy_storage_ptr_23680(p1: *const __policy_storage) -> TNode_Number {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_17588(
        __buf: *const __policy_storage,
    ) -> TNode_Number {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1008;
        __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_a34c9(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_3f2f9(
        __buf: *const __policy_storage,
    ) -> TNode_Number {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1009;
        __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_22bee(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_3144d(
        __buf: *const __policy_storage,
    ) -> TNode_Number {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1129;
        __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_8e2d9(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_53c45(
        __buf: *const __policy_storage,
    ) -> TNode_Number {
        let func = *(*__buf).__large() as *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1130;
        __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_dab33(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_22e23(
        __buf: *const __policy_storage,
    ) -> TNode_Number {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1176;
        __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_2c808(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_fdc19(
        __buf: *const __policy_storage,
    ) -> TNode_Number {
        let func = *(*__buf).__large() as *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1177;
        __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_458b3(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_6107b(
        __buf: *const __policy_storage,
    ) -> TNode_Number {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1286;
        __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_dc734(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_5f7cd(
        __buf: *const __policy_storage,
    ) -> TNode_Number {
        let func = *(*__buf).__large() as *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1287;
        __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_b22dc(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_ea875(
        __buf: *const __policy_storage,
    ) -> TNode_Number {
        let func =
            *(*__buf).__large() as *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1289;
        __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_d4d66(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_3e419(
        __buf: *const __policy_storage,
    ) -> TNode_Number {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1293;
        __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_8bda6(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_7c670(
        __buf: *const __policy_storage,
    ) -> TNode_Number {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1341;
        __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_60b8c(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_46ffb(
        __buf: *const __policy_storage,
    ) -> TNode_Number {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1342;
        __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_e2bcd(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_ef5cf(
        __buf: *const __policy_storage,
    ) -> TNode_Number {
        let func = *(*__buf).__large() as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1349;
        __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_bef5f(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_1ea9a(
        __buf: *const __policy_storage,
    ) -> TNode_Number {
        let func = *(*__buf).__large() as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1350;
        __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_0cbb1(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_3b13c(
        __buf: *const __policy_storage,
    ) -> TNode_Number {
        let func = *(*__buf).__large() as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1359;
        __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_adf0b(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_4a007(
        __buf: *const __policy_storage,
    ) -> TNode_Number {
        let func = *(*__buf).__large() as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1360;
        __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_36fa2(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_35b27(
        __buf: *const __policy_storage,
    ) -> TNode_Number {
        let func = *(*__buf).__large() as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1451;
        __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_a6d33(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_d6649(
        __buf: *const __policy_storage,
    ) -> TNode_Number {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1452;
        __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_22697(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_3af5a(
        __buf: *const __policy_storage,
    ) -> TNode_Number {
        let func = *(*__buf).__large()
            as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2762;
        __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_3c5b0(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_823f9(
        __buf: *const __policy_storage,
    ) -> TNode_Number {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2766;
        __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_5ef6a(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_a73de(
        __buf: *const __policy_storage,
    ) -> TNode_Number {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8729;
        __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_26df1(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_d85fe(
        __buf: *const __policy_storage,
    ) -> TNode_Number {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8730;
        __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_1e8f4(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_33de6(
        __buf: *const __policy_storage,
    ) -> TNode_Number {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8819;
        __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_3147b(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_16df8(
        __buf: *const __policy_storage,
    ) -> TNode_Number {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8820;
        __Cr___invoke_r_TNode_Number_Lambda_ref_Lambda_ref_355_4fdb0(func)
    }

    #[inline]
    pub unsafe fn __function_new_8b2c7() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__function___empty_func___policy_storage_ptr_23680),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_97b52(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1008,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1008>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_17588);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1008,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1008>())
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1008,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_c5ffc(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1009,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1009>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_3f2f9);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1009,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1009>())
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1009,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_2b62b(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1129,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1129>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_3144d);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1129,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1129>())
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1129,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_26ecd(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1130,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1130>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_53c45);
        (*this).__policy_ = __policy::__function___create_Lambda_367_71e34();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1130,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1130>())
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1130,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_3e7c4(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1176,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1176>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_22e23);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1176,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1176>())
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1176,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_4f93b(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1177,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1177>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_fdc19);
        (*this).__policy_ = __policy::__function___create_Lambda_367_e35a0();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1177,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1177>())
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1177,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_21179(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1286,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1286>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_6107b);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1286,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1286>())
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1286,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_2d859(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1287,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1287>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_5f7cd);
        (*this).__policy_ = __policy::__function___create_Lambda_367_85a95();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1287,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1287>())
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1287,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_2ef41(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1289,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1289>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_ea875);
        (*this).__policy_ = __policy::__function___create_Lambda_367_a2fb9();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1289,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1289,
                >())
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1289,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_cf322(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1293,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1293>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_3e419);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1293,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1293,
                >())
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1293,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_a0198(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1341,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1341>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_7c670);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1341,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1341>())
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1341,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_e7997(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1342,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1342>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_46ffb);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1342,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1342>())
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1342,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_5f851(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1349,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1349>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_ef5cf);
        (*this).__policy_ = __policy::__function___create_Lambda_367_5ac2f();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1349,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1349>())
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1349,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_51d80(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1350,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1350>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_1ea9a);
        (*this).__policy_ = __policy::__function___create_Lambda_367_721b2();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1350,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1350>())
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1350,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_619af(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1359,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1359>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_3b13c);
        (*this).__policy_ = __policy::__function___create_Lambda_367_5d00e();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1359,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1359>())
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1359,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_07994(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1360,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1360>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_4a007);
        (*this).__policy_ = __policy::__function___create_Lambda_367_e9c24();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1360,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1360>())
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1360,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_4a924(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1451,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1451>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_35b27);
        (*this).__policy_ = __policy::__function___create_Lambda_367_19b04();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1451,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1451>())
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1451,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_dae46(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1452,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1452>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_d6649);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1452,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1452>())
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1452,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_03bed(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2762,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2762>(
            __f,
        ) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_3af5a);
        (*this).__policy_ = __policy::__function___create_Lambda_367_cd82e();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2762,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2762,
                >())
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2762,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_337be(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2766,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2766>(
            __f,
        ) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_823f9);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2766,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2766,
                >())
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2766,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_62918(
        this: *mut Self,
        __f: *mut JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8729,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8729>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_a73de);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8729,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8729>())
                    as *mut JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8729,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_e9206(
        this: *mut Self,
        __f: *mut JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8730,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8730>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_d85fe);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8730,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8730>())
                    as *mut JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8730,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_3650f(
        this: *mut Self,
        __f: *mut JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8819,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8819>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_33de6);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8819,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8819>())
                    as *mut JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8819,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_32b8a(
        this: *mut Self,
        __f: *mut JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8820,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8820>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_16df8);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8820,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8820>())
                    as *mut JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8820,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_b35bf(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_82b6b(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_de4e7 {
    #[inline]
    pub unsafe fn __function___empty_func___policy_storage_ptr_TNode_Number_ref_63878(
        p1: *const __policy_storage,
        p2: *mut TNode_Number,
    ) -> TNode_Number {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_54526(
        __buf: *const __policy_storage,
        __args: TNode_Number,
    ) -> TNode_Number {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2119;
        __invoke_r_TNode_Number_7964(func, __args)
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_5e690(
        p0: *const __policy_storage,
        p1: *mut TNode_Number,
    ) -> TNode_Number {
        Self::__function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_54526(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_22821(
        __buf: *const __policy_storage,
        __args: TNode_Number,
    ) -> TNode_Number {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2123;
        __invoke_r_TNode_Number_796d(func, __args)
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_779d5(
        p0: *const __policy_storage,
        p1: *mut TNode_Number,
    ) -> TNode_Number {
        Self::__function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_22821(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_01c54(
        __buf: *const __policy_storage,
        __args: TNode_Number,
    ) -> TNode_Number {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut JSCallReducerAssembler_ForZeroUntil_Lambda_308;
        __invoke_r_TNode_Number_3967(func, __args)
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_3173c(
        p0: *const __policy_storage,
        p1: *mut TNode_Number,
    ) -> TNode_Number {
        Self::__function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_01c54(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_2d9c5(
        __buf: *const __policy_storage,
        __args: TNode_Number,
    ) -> TNode_Number {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSCallReducerAssembler_For1ZeroUntil_Lambda_392;
        __invoke_r_TNode_Number_ec15(func, __args)
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_24171(
        p0: *const __policy_storage,
        p1: *mut TNode_Number,
    ) -> TNode_Number {
        Self::__function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_2d9c5(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function_new_2b2c0() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__function___empty_func___policy_storage_ptr_TNode_Number_ref_63878),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_6e2c4(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2119,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2119>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_5e690);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2119,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2119>(),
                ) as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2119,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_2e718(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2123,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2123>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_779d5);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2123,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2123>(),
                ) as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2123,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_cab60(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ForZeroUntil_Lambda_308,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ForZeroUntil_Lambda_308>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_3173c);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut JSCallReducerAssembler_ForZeroUntil_Lambda_308, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_ForZeroUntil_Lambda_308>())
                    as *mut JSCallReducerAssembler_ForZeroUntil_Lambda_308,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_d575d(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_For1ZeroUntil_Lambda_392,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_For1ZeroUntil_Lambda_392>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_24171);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut JSCallReducerAssembler_For1ZeroUntil_Lambda_392, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_For1ZeroUntil_Lambda_392>())
                    as *mut JSCallReducerAssembler_For1ZeroUntil_Lambda_392,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_8a513(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_9a99b(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_925ff {
    #[inline]
    pub unsafe fn __function___empty_func___policy_storage_ptr_9f0a0(p1: *const __policy_storage) -> TNode<Word32T> {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_26b9b(
        __buf: *const __policy_storage,
    ) -> TNode<Word32T> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_927;
        __Cr___invoke_r_TNode_Word32T_Lambda_ref_Lambda_ref_355_85eb4(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_26bae(
        __buf: *const __policy_storage,
    ) -> TNode<Word32T> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_939;
        __Cr___invoke_r_TNode_Word32T_Lambda_ref_Lambda_ref_355_50de4(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_83696(
        __buf: *const __policy_storage,
    ) -> TNode<Word32T> {
        let func = *(*__buf).__large() as *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_958;
        __Cr___invoke_r_TNode_Word32T_Lambda_ref_Lambda_ref_355_05258(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_33b35(
        __buf: *const __policy_storage,
    ) -> TNode<Word32T> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_964;
        __Cr___invoke_r_TNode_Word32T_Lambda_ref_Lambda_ref_355_eb9af(func)
    }

    #[inline]
    pub unsafe fn __function_new_03a3f() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__function___empty_func___policy_storage_ptr_9f0a0),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_5dd54(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_927,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_927>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_26b9b);
        (*this).__policy_ = __policy::__function___create_Lambda_367_1b606();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_927,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_927>())
                    as *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_927,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_7181f(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_939,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_939>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_26bae);
        (*this).__policy_ = __policy::__function___create_Lambda_367_95041();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_939,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_939>())
                    as *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_939,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_2e8c8(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_958,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_958>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_83696);
        (*this).__policy_ = __policy::__function___create_Lambda_367_d6d5f();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_958,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_958>())
                    as *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_958,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_619d9(
        this: *mut Self,
        __f: *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_964,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_964>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_33b35);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_964,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_964>())
                    as *mut ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_964,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_759f3(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_0cefe(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage)> {
    #[inline]
    pub unsafe fn __function___empty_func___policy_storage_ptr_c3a51(p1: *const __policy_storage) {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_23c79(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CallOnce_Lambda<*mut StartupData>;
        __Cr___invoke_r_Lambda_ref_355_e4007::<StartupData>(func);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_1e3a6(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut crate::src::copies::base::once::CallOnce_Lambda;
        __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_5a14e(func);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_36054(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut CallOnce_1bec_Lambda;
        __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_14172(func);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_f019f(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2887;
        __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_0f42a(func);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_72b19(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2932;
        __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_f7f83(func);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_1686e(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut JSCallReducerAssembler_ThrowIfNotCallable_Lambda;
        __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_20dc4(func);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_f8a16(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut JSTypedLowering_ReduceJSStoreContext_Lambda_1759;
        __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_02cdb(func);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_ec092(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut JSTypedLowering_ReduceJSStoreContext_Lambda_1763;
        __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_6d3ec(func);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_9d251(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1767;
        __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_b24ac(func);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_fbb10(__buf: *const __policy_storage) {
        let func = *(*__buf).__large() as *mut JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1772;
        __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_aef65(func);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_5e8d4(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GlobalHandles_PostGarbageCollectionProcessing_Lambda;
        __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_fd7e0(func);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_48842(__buf: *const __policy_storage) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut MemoryMeasurement_ScheduleReportingTask_Lambda;
        __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_eae51(func);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_4c18b(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut MemoryMeasurement_ScheduleGCTask_Lambda;
        __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_70dd9(func);
    }

    #[inline]
    pub unsafe fn __function_new_c4bc6() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__function___empty_func___policy_storage_ptr_c3a51),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_5d99b(
        this: *mut Self,
        __f: *mut CallOnce_Lambda<*mut StartupData>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const CallOnce_Lambda<*mut StartupData>>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_23c79);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut CallOnce_Lambda<*mut StartupData>, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<CallOnce_Lambda<*mut StartupData>>())
                    as *mut CallOnce_Lambda<*mut StartupData>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_c7c58(this: *mut Self, __f: *mut CallOnce_1bec_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const CallOnce_1bec_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_36054);
        (*this).__policy_ = __policy::__function___create_Lambda_367_2aa15();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut CallOnce_1bec_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() =
                rt::new_at(rt::operator_new(size_of::<CallOnce_1bec_Lambda>()) as *mut CallOnce_1bec_Lambda, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_33af5(
        this: *mut Self,
        __f: *mut crate::src::copies::base::once::CallOnce_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const crate::src::copies::base::once::CallOnce_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_1e3a6);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut crate::src::copies::base::once::CallOnce_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<crate::src::copies::base::once::CallOnce_Lambda>())
                    as *mut crate::src::copies::base::once::CallOnce_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_ed298(
        this: *mut Self,
        __f: *mut PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2887,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2887>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_f019f);
        (*this).__policy_ = __policy::__function___create_Lambda_367_78591();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2887,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2887>())
                    as *mut PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2887,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_15fae(
        this: *mut Self,
        __f: *mut PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2932,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2932>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_72b19);
        (*this).__policy_ = __policy::__function___create_Lambda_367_edbd8();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2932,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2932>())
                    as *mut PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2932,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_60871(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ThrowIfNotCallable_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ThrowIfNotCallable_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_1686e);
        (*this).__policy_ = __policy::__function___create_Lambda_367_17187();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut JSCallReducerAssembler_ThrowIfNotCallable_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_ThrowIfNotCallable_Lambda>())
                    as *mut JSCallReducerAssembler_ThrowIfNotCallable_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_86bdb(
        this: *mut Self,
        __f: *mut JSTypedLowering_ReduceJSStoreContext_Lambda_1759,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSTypedLowering_ReduceJSStoreContext_Lambda_1759>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_f8a16);
        (*this).__policy_ = __policy::__function___create_Lambda_367_adb2e();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut JSTypedLowering_ReduceJSStoreContext_Lambda_1759, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSTypedLowering_ReduceJSStoreContext_Lambda_1759>())
                    as *mut JSTypedLowering_ReduceJSStoreContext_Lambda_1759,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_45188(
        this: *mut Self,
        __f: *mut JSTypedLowering_ReduceJSStoreContext_Lambda_1763,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSTypedLowering_ReduceJSStoreContext_Lambda_1763>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_ec092);
        (*this).__policy_ = __policy::__function___create_Lambda_367_9e1c1();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut JSTypedLowering_ReduceJSStoreContext_Lambda_1763, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSTypedLowering_ReduceJSStoreContext_Lambda_1763>())
                    as *mut JSTypedLowering_ReduceJSStoreContext_Lambda_1763,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_37ad2(
        this: *mut Self,
        __f: *mut JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1767,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1767>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_9d251);
        (*this).__policy_ = __policy::__function___create_Lambda_367_b1f68();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1767,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1767>())
                    as *mut JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1767,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_902d0(
        this: *mut Self,
        __f: *mut JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1772,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1772>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_fbb10);
        (*this).__policy_ = __policy::__function___create_Lambda_367_3d26f();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1772,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1772>())
                    as *mut JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1772,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_28c35(
        this: *mut Self,
        __f: *mut GlobalHandles_PostGarbageCollectionProcessing_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const GlobalHandles_PostGarbageCollectionProcessing_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_5e8d4);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut GlobalHandles_PostGarbageCollectionProcessing_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<GlobalHandles_PostGarbageCollectionProcessing_Lambda>())
                    as *mut GlobalHandles_PostGarbageCollectionProcessing_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_727f6(
        this: *mut Self,
        __f: *mut MemoryMeasurement_ScheduleReportingTask_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MemoryMeasurement_ScheduleReportingTask_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_48842);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut MemoryMeasurement_ScheduleReportingTask_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<MemoryMeasurement_ScheduleReportingTask_Lambda>())
                    as *mut MemoryMeasurement_ScheduleReportingTask_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_6c1fc(
        this: *mut Self,
        __f: *mut MemoryMeasurement_ScheduleGCTask_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MemoryMeasurement_ScheduleGCTask_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_4c18b);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut MemoryMeasurement_ScheduleGCTask_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<MemoryMeasurement_ScheduleGCTask_Lambda>())
                    as *mut MemoryMeasurement_ScheduleGCTask_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_b3582(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_6ff1a(__f: *mut Self) -> Self {
        let this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__destroy.is_some() {
            (*__f).__policy_ = __policy::__function___create_empty_0c0a7();
            (*__f).__func_ = None;
        }
        this
    }

    #[inline]
    pub unsafe fn __function_op_assign_mutrtcvoid_7e5f0(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy_;
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        (*this).__func_ = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf_.__large());
        }
        this
    }
}

impl __function___policy_func_fn_03cca {
    #[inline]
    pub unsafe fn __empty_func_shared_ptr_NativeModule_ref(
        p1: *const __policy_storage,
        p2: *const shared_ptr<NativeModule>,
    ) {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_shared_ptr_NativeModule_re_c13a5(
        __buf: *const __policy_storage,
        __args: shared_ptr<NativeModule>,
    ) {
        let func =
            *(*__buf).__large() as *mut WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda;
        __invoke_r_void_Lambda_ref_14bb(func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_shared_ptr_NativeModule_re_c233c(
        p0: *const __policy_storage,
        p1: *const shared_ptr<NativeModule>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_shared_ptr_NativeModule_re_c13a5(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_shared_ptr_NativeModule_re_9e156(
        __buf: *const __policy_storage,
        __args: shared_ptr<NativeModule>,
    ) {
        let func =
            *(*__buf).__large() as *mut WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda;
        __invoke_r_void_Lambda_ref_1dec(func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_shared_ptr_NativeModule_re_fac3b(
        p0: *const __policy_storage,
        p1: *const shared_ptr<NativeModule>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_shared_ptr_NativeModule_re_9e156(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function_new_cff82() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__empty_func_shared_ptr_NativeModule_ref),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_04df7(
        this: *mut Self,
        __f: *mut WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_shared_ptr_NativeModule_re_c233c);
        (*this).__policy_ = __policy::__function___create_Lambda_367_3049f();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda,
                WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda::v8_new_Lambda_ref_3a835(__f),
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda>())
                    as *mut WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda,
                WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda::v8_new_Lambda_ref_3a835(__f),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_1ca6a(
        this: *mut Self,
        __f: *mut WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_shared_ptr_NativeModule_re_fac3b);
        (*this).__policy_ = __policy::__function___create_Lambda_367_0c5ee();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda,
                WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda::v8_new_Lambda_ref_6af67(
                    __f,
                ),
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda,
                >())
                    as *mut WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda,
                WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda::v8_new_Lambda_ref_6af67(
                    __f,
                ),
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_ccc2d(__f: *mut Self) -> Self {
        let this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__destroy.is_some() {
            (*__f).__policy_ = __policy::__function___create_empty_0c0a7();
            (*__f).__func_ = None;
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_1084d(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }

    #[inline]
    pub unsafe fn __function_op_assign___policy_func_fn_ref_0d20a(this: *mut Self, __f: *mut Self) -> *mut Self {
        Self::__function_op_assign_mutrtcvoid_1e7c0(this, std::ptr::null_mut::<rt::c_void>());
        (*this).__buf_ = (*__f).__buf_;
        (*this).__func_ = (*__f).__func_;
        (*this).__policy_ = (*__f).__policy_;
        (*__f).__policy_ = __policy::__function___create_empty_0c0a7();
        (*__f).__func_ = None;
        this
    }

    #[inline]
    pub unsafe fn __function_op_assign_mutrtcvoid_1e7c0(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy_;
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        (*this).__func_ = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf_.__large());
        }
        this
    }
}

impl __function___policy_func_fn_0a8ea {
    #[inline]
    pub unsafe fn __empty_func___policy_storage_ptr_i32_span_const_u8_ref_span(
        p1: *const __policy_storage,
        p2: i32,
        p3: *mut __Cr_span_af3c9<u8, *const u8>,
        p4: *mut __Cr_span_af3c9<u8, *const u8>,
        p5: *mut basic_string_view<i8, char_traits_i8>,
    ) {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function_new_ac031() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__empty_func___policy_storage_ptr_i32_span_const_u8_ref_span),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_6b570(__f: *mut Self) -> Self {
        let this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__destroy.is_some() {
            (*__f).__policy_ = __policy::__function___create_empty_0c0a7();
            (*__f).__func_ = None;
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_63be6(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }

    #[inline]
    pub unsafe fn __function_op_assign_mutrtcvoid_f20e6(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy_;
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        (*this).__func_ = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf_.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut variant_5f3a)> {
    #[inline]
    pub unsafe fn __empty_func_variant_5f3a_ref(p1: *const __policy_storage, p2: *mut variant_5f3a) {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function_new_1b85c() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__empty_func_variant_5f3a_ref),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_1febc(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_d52ae(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface)> {
    #[inline]
    pub unsafe fn __empty_func_ModuleCachingInterface_ref(
        p1: *const __policy_storage,
        p2: *mut WasmStreaming_ModuleCachingInterface,
    ) {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function_new_9b893() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__empty_func_ModuleCachingInterface_ref),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_640a6(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_af10c {
    #[inline]
    pub unsafe fn __empty_func___policy_storage_ptr_TNode_Number_ref_TNode_Obj(
        p1: *const __policy_storage,
        p2: *mut TNode_Number,
        p3: *mut TNode<Object>,
    ) {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_TNode_Obj_6554c(
        __buf: *const __policy_storage,
        __args: TNode_Number,
        __args_3: *mut TNode<Object>,
    ) {
        let func =
            *(*__buf).__large() as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2168;
        __invoke_r_void_Lambda_ref_0a7e(func, __args, __args_3);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_TNode_Obj_8d58b(
        p0: *const __policy_storage,
        p1: *mut TNode_Number,
        p2: *mut TNode<Object>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_TNode_Obj_6554c(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_TNode_Obj_78743(
        __buf: *const __policy_storage,
        __args: TNode_Number,
        __args_3: *mut TNode<Object>,
    ) {
        let func = *(*__buf).__large() as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFilter_Lambda;
        __invoke_r_void_Lambda_ref_9180(func, __args, __args_3);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_TNode_Obj_72f3e(
        p0: *const __policy_storage,
        p1: *mut TNode_Number,
        p2: *mut TNode<Object>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_TNode_Obj_78743(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn __function_new_01ff6() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__empty_func___policy_storage_ptr_TNode_Number_ref_TNode_Obj),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_97744(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2168,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2168>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_TNode_Obj_8d58b);
        (*this).__policy_ = __policy::__function___create_Lambda_367_bd8f1();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2168,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2168>(),
                ) as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2168,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_ce4b2(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFilter_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFilter_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_TNode_Obj_72f3e);
        (*this).__policy_ = __policy::__function___create_Lambda_367_c2baf();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFilter_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFilter_Lambda>())
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFilter_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_31b3a(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_c3064(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_f8c19 {
    #[inline]
    pub unsafe fn __empty_func_Tagged_Map_ref(p1: *const __policy_storage, p2: *mut internal_Tagged_c3d49<Map>) {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Tagged_Map_ref_450_71cc3(
        __buf: *const __policy_storage,
        __args: internal_Tagged_c3d49<Map>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut InstanceSizeWithMinSlack_Lambda;
        __Cr___invoke_r_void_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_355_9243c(func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Tagged_Map_ref_450_cb1f8(
        p0: *const __policy_storage,
        p1: *mut internal_Tagged_c3d49<Map>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Tagged_Map_ref_450_71cc3(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Tagged_Map_ref_450_871ec(
        __buf: *const __policy_storage,
        __args: internal_Tagged_c3d49<Map>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MapUpdater_CompleteInobjectSlackTracking_Lambda_475;
        __Cr___invoke_r_void_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_355_19669(func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Tagged_Map_ref_450_589c3(
        p0: *const __policy_storage,
        p1: *mut internal_Tagged_c3d49<Map>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Tagged_Map_ref_450_871ec(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Tagged_Map_ref_450_42968(
        __buf: *const __policy_storage,
        __args: internal_Tagged_c3d49<Map>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MapUpdater_CompleteInobjectSlackTracking_Lambda_493;
        __Cr___invoke_r_void_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_355_5ef46(func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Tagged_Map_ref_450_bae7c(
        p0: *const __policy_storage,
        p1: *mut internal_Tagged_c3d49<Map>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Tagged_Map_ref_450_42968(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Tagged_Map_ref_450_21268(
        __buf: *const __policy_storage,
        __args: internal_Tagged_c3d49<Map>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Map_ComputeMinObjectSlack_Lambda;
        __Cr___invoke_r_void_Lambda_ref_Tagged_Map_Lambda_ref_Tagged_Map_ref_355_9f5e2(func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Tagged_Map_ref_450_22f67(
        p0: *const __policy_storage,
        p1: *mut internal_Tagged_c3d49<Map>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Tagged_Map_ref_450_21268(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function_new_83a5a() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__empty_func_Tagged_Map_ref),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_a0b8f(
        this: *mut Self,
        __f: *mut InstanceSizeWithMinSlack_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const InstanceSizeWithMinSlack_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Tagged_Map_ref_450_cb1f8);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut InstanceSizeWithMinSlack_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<InstanceSizeWithMinSlack_Lambda>()) as *mut InstanceSizeWithMinSlack_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_96e85(
        this: *mut Self,
        __f: *mut MapUpdater_CompleteInobjectSlackTracking_Lambda_475,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MapUpdater_CompleteInobjectSlackTracking_Lambda_475>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Tagged_Map_ref_450_589c3);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut MapUpdater_CompleteInobjectSlackTracking_Lambda_475,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<MapUpdater_CompleteInobjectSlackTracking_Lambda_475>())
                    as *mut MapUpdater_CompleteInobjectSlackTracking_Lambda_475,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_3fc98(
        this: *mut Self,
        __f: *mut MapUpdater_CompleteInobjectSlackTracking_Lambda_493,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MapUpdater_CompleteInobjectSlackTracking_Lambda_493>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Tagged_Map_ref_450_bae7c);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut MapUpdater_CompleteInobjectSlackTracking_Lambda_493;
        } else {
            *(*this).__buf_.__large() =
                rt::operator_new(size_of::<MapUpdater_CompleteInobjectSlackTracking_Lambda_493>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_1acd3(
        this: *mut Self,
        __f: *mut Map_ComputeMinObjectSlack_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const Map_ComputeMinObjectSlack_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Tagged_Map_ref_450_22f67);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Map_ComputeMinObjectSlack_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Map_ComputeMinObjectSlack_Lambda>())
                    as *mut Map_ComputeMinObjectSlack_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_aa153(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_829fd {
    #[inline]
    pub unsafe fn __empty_func_void_ptr(
        p1: *const __policy_storage,
        p2: *mut rt::c_void,
        p3: *mut basic_string_view<i8, char_traits_i8>,
    ) {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function_new_ad4e0() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__empty_func_void_ptr),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_a0c70(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_e329d(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_519ec {
    #[inline]
    pub unsafe fn __empty_func___policy_storage_ptr_i8_ptr_CrashKeySize(
        p1: *const __policy_storage,
        p2: *const i8,
        p3: CrashKeySize,
    ) -> *mut rt::c_void {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function_new_5dc3a() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__empty_func___policy_storage_ptr_i8_ptr_CrashKeySize),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_0575a(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_d50ce(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_c5277 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ostream_ref_Graph_ref_OpIn_89376(
        __buf: *const __policy_storage,
        __args: *mut ostream,
        __args_3: *const Graph,
        __args_4: OpIndex,
    ) -> bool {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut PrintTurboshaftGraphForTurbolizer_Lambda_101;
        __invoke_r_bool_Lambda_ref_02f1(func, __args, __args_3, __args_4)
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_ostream_ref_Graph_ref_OpIn_5f17d(
        p0: *const __policy_storage,
        p1: *mut ostream,
        p2: *const Graph,
        p3: *mut OpIndex,
    ) -> bool {
        Self::__function___call_func_Lambda___policy_storage_ptr_ostream_ref_Graph_ref_OpIn_89376(p0, p1, p2, *p3)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ostream_ref_Graph_ref_OpIn_f7410(
        __buf: *const __policy_storage,
        __args: *mut ostream,
        __args_3: *const Graph,
        __args_4: OpIndex,
    ) -> bool {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut PrintTurboshaftGraphForTurbolizer_Lambda_74;
        __invoke_r_bool_Lambda_ref_cd75(func, __args, __args_3, __args_4)
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_ostream_ref_Graph_ref_OpIn_71b9b(
        p0: *const __policy_storage,
        p1: *mut ostream,
        p2: *const Graph,
        p3: *mut OpIndex,
    ) -> bool {
        Self::__function___call_func_Lambda___policy_storage_ptr_ostream_ref_Graph_ref_OpIn_f7410(p0, p1, p2, *p3)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ostream_ref_Graph_ref_OpIn_56d46(
        __buf: *const __policy_storage,
        __args: *mut ostream,
        __args_3: *const Graph,
        __args_4: OpIndex,
    ) -> bool {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut PrintTurboshaftGraphForTurbolizer_Lambda_82;
        __invoke_r_bool_Lambda_ref_1786(func, __args, __args_3, __args_4)
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_ostream_ref_Graph_ref_OpIn_6b379(
        p0: *const __policy_storage,
        p1: *mut ostream,
        p2: *const Graph,
        p3: *mut OpIndex,
    ) -> bool {
        Self::__function___call_func_Lambda___policy_storage_ptr_ostream_ref_Graph_ref_OpIn_56d46(p0, p1, p2, *p3)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ostream_ref_Graph_ref_OpIn_f04de(
        __buf: *const __policy_storage,
        __args: *mut ostream,
        __args_3: *const Graph,
        __args_4: OpIndex,
    ) -> bool {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut PrintTurboshaftGraphForTurbolizer_Lambda_93;
        __invoke_r_bool_Lambda_ref_0dfe(func, __args, __args_3, __args_4)
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_ostream_ref_Graph_ref_OpIn_c2939(
        p0: *const __policy_storage,
        p1: *mut ostream,
        p2: *const Graph,
        p3: *mut OpIndex,
    ) -> bool {
        Self::__function___call_func_Lambda___policy_storage_ptr_ostream_ref_Graph_ref_OpIn_f04de(p0, p1, p2, *p3)
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_ostream_ref_Graph_ref_OpIn_48f25(
        p0: *const __policy_storage,
        p1: *mut ostream,
        p2: *const Graph,
        p3: *mut OpIndex,
    ) -> bool {
        Self::__call_func_ostream_ref::<EmitProjectionReducer_511d>(p0, p1, p2, *p3)
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_ostream_ref_Graph_ref_OpIn_7cd15(
        p0: *const __policy_storage,
        p1: *mut ostream,
        p2: *const Graph,
        p3: *mut OpIndex,
    ) -> bool {
        Self::__call_func_ostream_ref::<AssemblerOpInterface<ReducerBase<GraphEmitter_f757>>>(p0, p1, p2, *p3)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_87e0b(
        this: *mut Self,
        __f: *mut PrintTurboshaftGraphForTurbolizer_Lambda_101,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const PrintTurboshaftGraphForTurbolizer_Lambda_101>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_ostream_ref_Graph_ref_OpIn_5f17d);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut PrintTurboshaftGraphForTurbolizer_Lambda_101;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<PrintTurboshaftGraphForTurbolizer_Lambda_101>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_17d8e(
        this: *mut Self,
        __f: *mut PrintTurboshaftGraphForTurbolizer_Lambda_74,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const PrintTurboshaftGraphForTurbolizer_Lambda_74>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_ostream_ref_Graph_ref_OpIn_71b9b);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut PrintTurboshaftGraphForTurbolizer_Lambda_74;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<PrintTurboshaftGraphForTurbolizer_Lambda_74>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_90e27(
        this: *mut Self,
        __f: *mut PrintTurboshaftGraphForTurbolizer_Lambda_82,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const PrintTurboshaftGraphForTurbolizer_Lambda_82>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_ostream_ref_Graph_ref_OpIn_6b379);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut PrintTurboshaftGraphForTurbolizer_Lambda_82;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<PrintTurboshaftGraphForTurbolizer_Lambda_82>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b585c(
        this: *mut Self,
        __f: *mut PrintTurboshaftGraphForTurbolizer_Lambda_93,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const PrintTurboshaftGraphForTurbolizer_Lambda_93>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_ostream_ref_Graph_ref_OpIn_c2939);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut PrintTurboshaftGraphForTurbolizer_Lambda_93;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<PrintTurboshaftGraphForTurbolizer_Lambda_93>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b7eb8(
        this: *mut Self,
        __f: *mut TypeInferenceReducer_Analyze_Lambda<EmitProjectionReducer_511d>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TypeInferenceReducer_Analyze_Lambda<EmitProjectionReducer_511d>>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_ostream_ref_Graph_ref_OpIn_48f25);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut TypeInferenceReducer_Analyze_Lambda<EmitProjectionReducer_511d>,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<TypeInferenceReducer_Analyze_Lambda<EmitProjectionReducer_511d>>())
                    as *mut TypeInferenceReducer_Analyze_Lambda<EmitProjectionReducer_511d>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_6ff22(
        this: *mut Self,
        __f: *mut TypeInferenceReducer_7c92_Analyze_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TypeInferenceReducer_7c92_Analyze_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_ostream_ref_Graph_ref_OpIn_7cd15);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut TypeInferenceReducer_7c92_Analyze_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<TypeInferenceReducer_7c92_Analyze_Lambda>())
                    as *mut TypeInferenceReducer_7c92_Analyze_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_05c71(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_66d7f(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_e11aa {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_DirectHandle_String__ref_D_01c65(
        __buf: *const __policy_storage,
        __args: DirectHandle<String_>,
        __args_3: DirectHandle<Object>,
        __args_4: ScopeIterator_ScopeType,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ScopeIterator_DeclaresLocals_Lambda;
        __invoke_r_bool_Lambda_ref_54dd(func, __args, __args_3, __args_4)
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_DirectHandle_String__ref_D_03349(
        p0: *const __policy_storage,
        p1: *mut DirectHandle<String_>,
        p2: *mut DirectHandle<Object>,
        p3: ScopeIterator_ScopeType,
    ) -> bool {
        Self::__function___call_func_Lambda___policy_storage_ptr_DirectHandle_String__ref_D_01c65(p0, *p1, *p2, p3)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_DirectHandle_String__ref_D_e9eeb(
        __buf: *const __policy_storage,
        __args: DirectHandle<String_>,
        __args_3: DirectHandle<Object>,
        __args_4: ScopeIterator_ScopeType,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ScopeIterator_GetVariableInfo_Lambda;
        __invoke_r_bool_Lambda_ref_b8f4(func, __args, __args_3, __args_4)
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_DirectHandle_String__ref_D_1a870(
        p0: *const __policy_storage,
        p1: *mut DirectHandle<String_>,
        p2: *mut DirectHandle<Object>,
        p3: ScopeIterator_ScopeType,
    ) -> bool {
        Self::__function___call_func_Lambda___policy_storage_ptr_DirectHandle_String__ref_D_e9eeb(p0, *p1, *p2, p3)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_DirectHandle_String__ref_D_f0a46(
        __buf: *const __policy_storage,
        __args: DirectHandle<String_>,
        __args_3: DirectHandle<Object>,
        __args_4: ScopeIterator_ScopeType,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ScopeIterator_ScopeObject_Lambda;
        __invoke_r_bool_Lambda_ref_8513(func, __args, __args_3, __args_4)
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_DirectHandle_String__ref_D_fd4b5(
        p0: *const __policy_storage,
        p1: *mut DirectHandle<String_>,
        p2: *mut DirectHandle<Object>,
        p3: ScopeIterator_ScopeType,
    ) -> bool {
        Self::__function___call_func_Lambda___policy_storage_ptr_DirectHandle_String__ref_D_f0a46(p0, *p1, *p2, p3)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_c4624(
        this: *mut Self,
        __f: *mut ScopeIterator_DeclaresLocals_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ScopeIterator_DeclaresLocals_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_DirectHandle_String__ref_D_03349);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut ScopeIterator_DeclaresLocals_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ScopeIterator_DeclaresLocals_Lambda>())
                    as *mut ScopeIterator_DeclaresLocals_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_6b1be(
        this: *mut Self,
        __f: *mut ScopeIterator_GetVariableInfo_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ScopeIterator_GetVariableInfo_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_DirectHandle_String__ref_D_1a870);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut ScopeIterator_GetVariableInfo_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ScopeIterator_GetVariableInfo_Lambda>())
                    as *mut ScopeIterator_GetVariableInfo_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_e8e4a(
        this: *mut Self,
        __f: *mut ScopeIterator_ScopeObject_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ScopeIterator_ScopeObject_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_DirectHandle_String__ref_D_fd4b5);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut ScopeIterator_ScopeObject_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ScopeIterator_ScopeObject_Lambda>())
                    as *mut ScopeIterator_ScopeObject_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_7b00f(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_88bf0 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_InstanceType_450_a4c5f(
        __buf: *const __policy_storage,
        __args: InstanceType,
    ) -> bool {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut MapInference_AllOfInstanceTypesAre_Lambda;
        __Cr___invoke_r_bool_Lambda_ref_InstanceType_Lambda_ref_InstanceType_ref_355_859e6(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_InstanceType_450_e0cc6(
        __buf: *const __policy_storage,
        __args: InstanceType,
    ) -> bool {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut MapInference_AnyOfInstanceTypesAre_Lambda;
        __Cr___invoke_r_bool_Lambda_ref_InstanceType_Lambda_ref_InstanceType_ref_355_b3541(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_InstanceType_450_681af(
        __buf: *const __policy_storage,
        __args: InstanceType,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut AllOfInstanceTypesAre_Lambda;
        __Cr___invoke_r_bool_Lambda_ref_InstanceType_Lambda_ref_InstanceType_ref_355_a5aed(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_fn_InstanceType(__buf: *const __policy_storage, __args: InstanceType) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Option<unsafe fn(InstanceType) -> bool>;
        __invoke_r_fn_ref_T_355::<InstanceType>(*func, __args)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_913eb(
        this: *mut Self,
        __f: *mut MapInference_AllOfInstanceTypesAre_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MapInference_AllOfInstanceTypesAre_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_InstanceType_450_a4c5f);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut MapInference_AllOfInstanceTypesAre_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<MapInference_AllOfInstanceTypesAre_Lambda>())
                    as *mut MapInference_AllOfInstanceTypesAre_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_668a5(
        this: *mut Self,
        __f: *mut MapInference_AnyOfInstanceTypesAre_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MapInference_AnyOfInstanceTypesAre_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_InstanceType_450_e0cc6);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut MapInference_AnyOfInstanceTypesAre_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<MapInference_AnyOfInstanceTypesAre_Lambda>())
                    as *mut MapInference_AnyOfInstanceTypesAre_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_9a17e(
        this: *mut Self,
        __f: *mut AllOfInstanceTypesAre_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const AllOfInstanceTypesAre_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_InstanceType_450_681af);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut AllOfInstanceTypesAre_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<AllOfInstanceTypesAre_Lambda>()) as *mut AllOfInstanceTypesAre_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_fn_0_fn_ref_460_1c41d(this: *mut Self, __f: Option<unsafe fn(InstanceType) -> bool>) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_fn_105_2f88f::<InstanceType>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__call_func_fn_InstanceType);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Option<unsafe fn(InstanceType) -> bool>, __f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Option<unsafe fn(InstanceType) -> bool>>())
                    as *mut Option<unsafe fn(InstanceType) -> bool>,
                __f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_9dd03(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_3f6a9(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_9704c {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_IsStaticFlag_450_30f46(
        __buf: *const __policy_storage,
        __args: IsStaticFlag,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GetPrivateMembers_Lambda_292;
        __Cr___invoke_r_bool_Lambda_ref_IsStaticFlag_Lambda_ref_IsStaticFlag_ref_355_1d6d5(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_IsStaticFlag_450_c7afa(
        __buf: *const __policy_storage,
        __args: IsStaticFlag,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GetPrivateMembers_Lambda_295;
        __Cr___invoke_r_bool_Lambda_ref_IsStaticFlag_Lambda_ref_IsStaticFlag_ref_355_70e84(func, __args)
    }

    #[inline]
    pub unsafe fn __call_func_fn_VariableMode(__buf: *const __policy_storage, __args: VariableMode) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Option<unsafe fn(VariableMode) -> bool>;
        __invoke_r_fn_ref_T_355::<VariableMode>(*func, __args)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_785cc(
        this: *mut Self,
        __f: *mut GetPrivateMembers_Lambda_292,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const GetPrivateMembers_Lambda_292>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_IsStaticFlag_450_30f46);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut GetPrivateMembers_Lambda_292;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<GetPrivateMembers_Lambda_292>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_cae65(
        this: *mut Self,
        __f: *mut GetPrivateMembers_Lambda_295,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const GetPrivateMembers_Lambda_295>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_IsStaticFlag_450_c7afa);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut GetPrivateMembers_Lambda_295;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<GetPrivateMembers_Lambda_295>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_fn_0_fn_ref_460_9907f(this: *mut Self, __f: Option<unsafe fn(VariableMode) -> bool>) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_fn_105_2f88f::<VariableMode>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__call_func_fn_VariableMode);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Option<unsafe fn(VariableMode) -> bool>, __f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Option<unsafe fn(VariableMode) -> bool>>())
                    as *mut Option<unsafe fn(VariableMode) -> bool>,
                __f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_22cd0(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_ba15c(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_aa9b1 {
    #[inline]
    pub unsafe fn __call_func_Lambda___policy_storage_ptr_Tagged_HeapObject_ref_450(
        __buf: *const __policy_storage,
        __args: Tagged_HeapObject,
    ) -> bool {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ScavengerCollector_CollectGarbage_Lambda_1873;
        __invoke_r_bool_Lambda_ref_55bf(func, __args)
    }

    pub unsafe fn __call_func_Lambda_plain___policy_storage_ptr_Tagged_HeapObject_ref_450(
        p0: *const __policy_storage,
        p1: *mut Tagged_HeapObject,
    ) -> bool {
        Self::__call_func_Lambda___policy_storage_ptr_Tagged_HeapObject_ref_450(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_287cb(
        this: *mut Self,
        __f: *mut ScavengerCollector_CollectGarbage_Lambda_1873,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ScavengerCollector_CollectGarbage_Lambda_1873>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__call_func_Lambda_plain___policy_storage_ptr_Tagged_HeapObject_ref_450);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut ScavengerCollector_CollectGarbage_Lambda_1873;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<ScavengerCollector_CollectGarbage_Lambda_1873>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_5764d(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_b87aa {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_TopLevelLiveRange_ptr_450_b4aa0(
        __buf: *const __policy_storage,
        __args: *mut TopLevelLiveRange,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3366;
        __invoke_r_bool_Lambda_ref_654d(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_TopLevelLiveRange_ptr_450_be2df(
        __buf: *const __policy_storage,
        __args: *mut TopLevelLiveRange,
    ) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3369;
        __invoke_r_bool_Lambda_ref_5cc4(func, __args)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_37ff2(
        this: *mut Self,
        __f: *mut LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3366,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3366>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_TopLevelLiveRange_ptr_450_b4aa0);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3366;
        } else {
            *(*this).__buf_.__large() =
                rt::operator_new(size_of::<LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3366>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b84a2(
        this: *mut Self,
        __f: *mut LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3369,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3369>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_TopLevelLiveRange_ptr_450_be2df);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3369;
        } else {
            *(*this).__buf_.__large() =
                rt::operator_new(size_of::<LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3369>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_16b4f(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_b275c {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_f64_f64_450_e213d(
        __buf: *const __policy_storage,
        __args: f64,
        __args_3: f64,
    ) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut FloatOperationTyper_Add_Lambda<64>;
        __Cr___invoke_r_f64_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_355_207f1(func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_f64_f64_450_40ec5(
        __buf: *const __policy_storage,
        __args: f64,
        __args_3: f64,
    ) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut FloatOperationTyper_Subtract_Lambda<64>;
        __Cr___invoke_r_f64_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_355_0cf22(func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_f64_f64_450_ff474(
        __buf: *const __policy_storage,
        __args: f64,
        __args_3: f64,
    ) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut FloatOperationTyper_Multiply_Lambda<64>;
        __Cr___invoke_r_f64_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_355_bec4c(func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_f64_f64_450_680ab(
        __buf: *const __policy_storage,
        __args: f64,
        __args_3: f64,
    ) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut FloatOperationTyper_Divide_Lambda<64>;
        __Cr___invoke_r_f64_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_355_494a3(func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_f64_f64_450_75fe7(
        __buf: *const __policy_storage,
        __args: f64,
        __args_3: f64,
    ) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut FloatOperationTyper_Min_Lambda<64>;
        __Cr___invoke_r_f64_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_355_43874(func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_f64_f64_450_ae980(
        __buf: *const __policy_storage,
        __args: f64,
        __args_3: f64,
    ) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut FloatOperationTyper_Max_Lambda<64>;
        __Cr___invoke_r_f64_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_355_75e49(func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_f64_f64_450_496cf(
        __buf: *const __policy_storage,
        __args: f64,
        __args_3: f64,
    ) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut FloatOperationTyper_Power_Lambda<64>;
        __Cr___invoke_r_f64_Lambda_ref_f64_f64_Lambda_ref_f64_ref_f64_ref_355_52bf7(func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_f0db2(
        this: *mut Self,
        __f: *mut FloatOperationTyper_Add_Lambda<64>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const FloatOperationTyper_Add_Lambda<64>>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_f64_f64_450_e213d);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut FloatOperationTyper_Add_Lambda<64>;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<FloatOperationTyper_Add_Lambda<64>>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_fde79(
        this: *mut Self,
        __f: *mut FloatOperationTyper_Subtract_Lambda<64>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const FloatOperationTyper_Subtract_Lambda<64>>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_f64_f64_450_40ec5);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut FloatOperationTyper_Subtract_Lambda<64>;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<FloatOperationTyper_Subtract_Lambda<64>>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_52afb(
        this: *mut Self,
        __f: *mut FloatOperationTyper_Multiply_Lambda<64>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const FloatOperationTyper_Multiply_Lambda<64>>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_f64_f64_450_ff474);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut FloatOperationTyper_Multiply_Lambda<64>;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<FloatOperationTyper_Multiply_Lambda<64>>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_16d82(
        this: *mut Self,
        __f: *mut FloatOperationTyper_Divide_Lambda<64>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const FloatOperationTyper_Divide_Lambda<64>>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_f64_f64_450_680ab);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut FloatOperationTyper_Divide_Lambda<64>;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<FloatOperationTyper_Divide_Lambda<64>>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_1820d(
        this: *mut Self,
        __f: *mut FloatOperationTyper_Min_Lambda<64>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const FloatOperationTyper_Min_Lambda<64>>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_f64_f64_450_75fe7);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut FloatOperationTyper_Min_Lambda<64>;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<FloatOperationTyper_Min_Lambda<64>>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_c50b0(
        this: *mut Self,
        __f: *mut FloatOperationTyper_Max_Lambda<64>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const FloatOperationTyper_Max_Lambda<64>>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_f64_f64_450_ae980);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut FloatOperationTyper_Max_Lambda<64>;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<FloatOperationTyper_Max_Lambda<64>>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_aadfa(
        this: *mut Self,
        __f: *mut FloatOperationTyper_Power_Lambda<64>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const FloatOperationTyper_Power_Lambda<64>>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_f64_f64_450_496cf);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut FloatOperationTyper_Power_Lambda<64>;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<FloatOperationTyper_Power_Lambda<64>>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_29b83(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_01cd6 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_f32_f32_450_48895(
        __buf: *const __policy_storage,
        __args: f32,
        __args_3: f32,
    ) -> f32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut FloatOperationTyper_Add_Lambda<32>;
        __Cr___invoke_r_f32_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_355_2604a(func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_f32_f32_450_0df65(
        __buf: *const __policy_storage,
        __args: f32,
        __args_3: f32,
    ) -> f32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut FloatOperationTyper_Subtract_Lambda<32>;
        __Cr___invoke_r_f32_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_355_d1cb3(func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_f32_f32_450_0304c(
        __buf: *const __policy_storage,
        __args: f32,
        __args_3: f32,
    ) -> f32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut FloatOperationTyper_Multiply_Lambda<32>;
        __Cr___invoke_r_f32_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_355_a579e(func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_f32_f32_450_e3428(
        __buf: *const __policy_storage,
        __args: f32,
        __args_3: f32,
    ) -> f32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut FloatOperationTyper_Divide_Lambda<32>;
        __Cr___invoke_r_f32_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_355_c6f19(func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_f32_f32_450_73594(
        __buf: *const __policy_storage,
        __args: f32,
        __args_3: f32,
    ) -> f32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut FloatOperationTyper_Min_Lambda<32>;
        __Cr___invoke_r_f32_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_355_309af(func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_f32_f32_450_eb8df(
        __buf: *const __policy_storage,
        __args: f32,
        __args_3: f32,
    ) -> f32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut FloatOperationTyper_Max_Lambda<32>;
        __Cr___invoke_r_f32_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_355_950c2(func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_f32_f32_450_c4c95(
        __buf: *const __policy_storage,
        __args: f32,
        __args_3: f32,
    ) -> f32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut FloatOperationTyper_Power_Lambda<32>;
        __Cr___invoke_r_f32_Lambda_ref_f32_f32_Lambda_ref_f32_ref_f32_ref_355_2dbfc(func, __args, __args_3)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b576e(
        this: *mut Self,
        __f: *mut FloatOperationTyper_Add_Lambda<32>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const FloatOperationTyper_Add_Lambda<32>>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_f32_f32_450_48895);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut FloatOperationTyper_Add_Lambda<32>;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<FloatOperationTyper_Add_Lambda<32>>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_511a3(
        this: *mut Self,
        __f: *mut FloatOperationTyper_Subtract_Lambda<32>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const FloatOperationTyper_Subtract_Lambda<32>>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_f32_f32_450_0df65);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut FloatOperationTyper_Subtract_Lambda<32>;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<FloatOperationTyper_Subtract_Lambda<32>>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_95523(
        this: *mut Self,
        __f: *mut FloatOperationTyper_Multiply_Lambda<32>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const FloatOperationTyper_Multiply_Lambda<32>>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_f32_f32_450_0304c);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut FloatOperationTyper_Multiply_Lambda<32>;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<FloatOperationTyper_Multiply_Lambda<32>>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_51324(
        this: *mut Self,
        __f: *mut FloatOperationTyper_Divide_Lambda<32>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const FloatOperationTyper_Divide_Lambda<32>>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_f32_f32_450_e3428);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut FloatOperationTyper_Divide_Lambda<32>;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<FloatOperationTyper_Divide_Lambda<32>>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_f9693(
        this: *mut Self,
        __f: *mut FloatOperationTyper_Min_Lambda<32>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const FloatOperationTyper_Min_Lambda<32>>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_f32_f32_450_73594);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut FloatOperationTyper_Min_Lambda<32>;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<FloatOperationTyper_Min_Lambda<32>>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_d6fca(
        this: *mut Self,
        __f: *mut FloatOperationTyper_Max_Lambda<32>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const FloatOperationTyper_Max_Lambda<32>>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_f32_f32_450_eb8df);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut FloatOperationTyper_Max_Lambda<32>;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<FloatOperationTyper_Max_Lambda<32>>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_41549(
        this: *mut Self,
        __f: *mut FloatOperationTyper_Power_Lambda<32>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const FloatOperationTyper_Power_Lambda<32>>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_f32_f32_450_c4c95);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut FloatOperationTyper_Power_Lambda<32>;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<FloatOperationTyper_Power_Lambda<32>>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_79b55(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_b9279 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_string_view_ref_450_190db(
        ret: *mut result<unique_ptr_Duration, temporal_rs_TemporalError>,
        __buf: *const __policy_storage,
        __args: basic_string_view<i8, char_traits_i8>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ToTemporalDurationRust_Lambda_2305;
        __invoke_r_a58b(ret, func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_string_view_ref_450_fafe1(
        p0: *mut result<unique_ptr_Duration, temporal_rs_TemporalError>,
        p1: *const __policy_storage,
        p2: *mut basic_string_view<i8, char_traits_i8>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_string_view_ref_450_190db(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_e008e(
        this: *mut Self,
        __f: *mut ToTemporalDurationRust_Lambda_2305,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ToTemporalDurationRust_Lambda_2305>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_string_view_ref_450_fafe1);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut ToTemporalDurationRust_Lambda_2305;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<ToTemporalDurationRust_Lambda_2305>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_94793(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_eca2b {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_u16string_view_ref_450_e0c26(
        ret: *mut result<unique_ptr_Duration, temporal_rs_TemporalError>,
        __buf: *const __policy_storage,
        __args: basic_string_view<u16, char_traits_u16>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ToTemporalDurationRust_Lambda_2309;
        __invoke_r_4c38(ret, func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_u16string_view_ref_450_da32c(
        p0: *mut result<unique_ptr_Duration, temporal_rs_TemporalError>,
        p1: *const __policy_storage,
        p2: *mut basic_string_view<u16, char_traits_u16>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_u16string_view_ref_450_e0c26(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_ff6cc(
        this: *mut Self,
        __f: *mut ToTemporalDurationRust_Lambda_2309,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ToTemporalDurationRust_Lambda_2309>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_u16string_view_ref_450_da32c);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut ToTemporalDurationRust_Lambda_2309;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<ToTemporalDurationRust_Lambda_2309>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_ec5db(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_caa37 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_string_view_ref_450_f85ff(
        ret: *mut result<unique_ptr_Instant, temporal_rs_TemporalError>,
        __buf: *const __policy_storage,
        __args: basic_string_view<i8, char_traits_i8>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ToTemporalInstant_Lambda_2402;
        __invoke_r_de13(ret, func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_string_view_ref_450_06120(
        p0: *mut result<unique_ptr_Instant, temporal_rs_TemporalError>,
        p1: *const __policy_storage,
        p2: *mut basic_string_view<i8, char_traits_i8>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_string_view_ref_450_f85ff(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_1b2dc(
        this: *mut Self,
        __f: *mut ToTemporalInstant_Lambda_2402,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ToTemporalInstant_Lambda_2402>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_string_view_ref_450_06120);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut ToTemporalInstant_Lambda_2402;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<ToTemporalInstant_Lambda_2402>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_23168(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_59ac6 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_u16string_view_ref_450_6e1d8(
        ret: *mut result<unique_ptr_Instant, temporal_rs_TemporalError>,
        __buf: *const __policy_storage,
        __args: basic_string_view<u16, char_traits_u16>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ToTemporalInstant_Lambda_2406;
        __invoke_r_ef74(ret, func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_u16string_view_ref_450_05974(
        p0: *mut result<unique_ptr_Instant, temporal_rs_TemporalError>,
        p1: *const __policy_storage,
        p2: *mut basic_string_view<u16, char_traits_u16>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_u16string_view_ref_450_6e1d8(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_d45c7(
        this: *mut Self,
        __f: *mut ToTemporalInstant_Lambda_2406,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ToTemporalInstant_Lambda_2406>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_u16string_view_ref_450_05974);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut ToTemporalInstant_Lambda_2406;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<ToTemporalInstant_Lambda_2406>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_1ce0f(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_8f017 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_string_view_ref_450_b0b29(
        ret: *mut result<unique_ptr_ParsedDate, temporal_rs_TemporalError>,
        __buf: *const __policy_storage,
        __args: basic_string_view<i8, char_traits_i8>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ToTemporalDate_Lambda_2640;
        __invoke_r_1dfd(ret, func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_string_view_ref_450_91c44(
        p0: *mut result<unique_ptr_ParsedDate, temporal_rs_TemporalError>,
        p1: *const __policy_storage,
        p2: *mut basic_string_view<i8, char_traits_i8>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_string_view_ref_450_b0b29(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_string_view_ref_450_9800d(
        ret: *mut result<unique_ptr_ParsedDate, temporal_rs_TemporalError>,
        __buf: *const __policy_storage,
        __args: basic_string_view<i8, char_traits_i8>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ToTemporalYearMonth_Lambda_2861;
        __invoke_r_4f51(ret, func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_string_view_ref_450_84232(
        p0: *mut result<unique_ptr_ParsedDate, temporal_rs_TemporalError>,
        p1: *const __policy_storage,
        p2: *mut basic_string_view<i8, char_traits_i8>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_string_view_ref_450_9800d(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_string_view_ref_450_b10d2(
        ret: *mut result<unique_ptr_ParsedDate, temporal_rs_TemporalError>,
        __buf: *const __policy_storage,
        __args: basic_string_view<i8, char_traits_i8>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ToTemporalMonthDay_Lambda_3138;
        __invoke_r_867f(ret, func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_string_view_ref_450_5b2f9(
        p0: *mut result<unique_ptr_ParsedDate, temporal_rs_TemporalError>,
        p1: *const __policy_storage,
        p2: *mut basic_string_view<i8, char_traits_i8>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_string_view_ref_450_b10d2(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_a9855(this: *mut Self, __f: *mut ToTemporalDate_Lambda_2640) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ToTemporalDate_Lambda_2640>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_string_view_ref_450_91c44);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut ToTemporalDate_Lambda_2640;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<ToTemporalDate_Lambda_2640>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_c88d7(
        this: *mut Self,
        __f: *mut ToTemporalYearMonth_Lambda_2861,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ToTemporalYearMonth_Lambda_2861>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_string_view_ref_450_84232);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut ToTemporalYearMonth_Lambda_2861;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<ToTemporalYearMonth_Lambda_2861>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_220c8(
        this: *mut Self,
        __f: *mut ToTemporalMonthDay_Lambda_3138,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ToTemporalMonthDay_Lambda_3138>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_string_view_ref_450_5b2f9);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut ToTemporalMonthDay_Lambda_3138;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<ToTemporalMonthDay_Lambda_3138>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_65801(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_9d0bc {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_u16string_view_ref_450_f0dcb(
        ret: *mut result<unique_ptr_ParsedDate, temporal_rs_TemporalError>,
        __buf: *const __policy_storage,
        __args: basic_string_view<u16, char_traits_u16>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ToTemporalDate_Lambda_2644;
        __invoke_r_7483(ret, func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_u16string_view_ref_450_22ced(
        p0: *mut result<unique_ptr_ParsedDate, temporal_rs_TemporalError>,
        p1: *const __policy_storage,
        p2: *mut basic_string_view<u16, char_traits_u16>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_u16string_view_ref_450_f0dcb(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_u16string_view_ref_450_0df24(
        ret: *mut result<unique_ptr_ParsedDate, temporal_rs_TemporalError>,
        __buf: *const __policy_storage,
        __args: basic_string_view<u16, char_traits_u16>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ToTemporalYearMonth_Lambda_2865;
        __invoke_r_1ead(ret, func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_u16string_view_ref_450_e5e84(
        p0: *mut result<unique_ptr_ParsedDate, temporal_rs_TemporalError>,
        p1: *const __policy_storage,
        p2: *mut basic_string_view<u16, char_traits_u16>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_u16string_view_ref_450_0df24(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_u16string_view_ref_450_1dbed(
        ret: *mut result<unique_ptr_ParsedDate, temporal_rs_TemporalError>,
        __buf: *const __policy_storage,
        __args: basic_string_view<u16, char_traits_u16>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ToTemporalMonthDay_Lambda_3142;
        __invoke_r_9799(ret, func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_u16string_view_ref_450_3b960(
        p0: *mut result<unique_ptr_ParsedDate, temporal_rs_TemporalError>,
        p1: *const __policy_storage,
        p2: *mut basic_string_view<u16, char_traits_u16>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_u16string_view_ref_450_1dbed(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_aa22d(this: *mut Self, __f: *mut ToTemporalDate_Lambda_2644) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ToTemporalDate_Lambda_2644>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_u16string_view_ref_450_22ced);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut ToTemporalDate_Lambda_2644;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<ToTemporalDate_Lambda_2644>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b36ac(
        this: *mut Self,
        __f: *mut ToTemporalYearMonth_Lambda_2865,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ToTemporalYearMonth_Lambda_2865>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_u16string_view_ref_450_e5e84);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut ToTemporalYearMonth_Lambda_2865;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<ToTemporalYearMonth_Lambda_2865>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_f12d2(
        this: *mut Self,
        __f: *mut ToTemporalMonthDay_Lambda_3142,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ToTemporalMonthDay_Lambda_3142>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_u16string_view_ref_450_3b960);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut ToTemporalMonthDay_Lambda_3142;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<ToTemporalMonthDay_Lambda_3142>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_5a688(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_c5b02 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_string_view_ref_450_1515a(
        ret: *mut result<unique_ptr_ParsedDateTime, temporal_rs_TemporalError>,
        __buf: *const __policy_storage,
        __args: basic_string_view<i8, char_traits_i8>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ToTemporalDateTime_Lambda_2760;
        __invoke_r_fcb3(ret, func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_string_view_ref_450_74941(
        p0: *mut result<unique_ptr_ParsedDateTime, temporal_rs_TemporalError>,
        p1: *const __policy_storage,
        p2: *mut basic_string_view<i8, char_traits_i8>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_string_view_ref_450_1515a(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_bf854(
        this: *mut Self,
        __f: *mut ToTemporalDateTime_Lambda_2760,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ToTemporalDateTime_Lambda_2760>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_string_view_ref_450_74941);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut ToTemporalDateTime_Lambda_2760;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<ToTemporalDateTime_Lambda_2760>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_7a18e(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_5ab61 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_u16string_view_ref_450_9bae0(
        ret: *mut result<unique_ptr_ParsedDateTime, temporal_rs_TemporalError>,
        __buf: *const __policy_storage,
        __args: basic_string_view<u16, char_traits_u16>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ToTemporalDateTime_Lambda_2764;
        __invoke_r_bd50(ret, func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_u16string_view_ref_450_97e59(
        p0: *mut result<unique_ptr_ParsedDateTime, temporal_rs_TemporalError>,
        p1: *const __policy_storage,
        p2: *mut basic_string_view<u16, char_traits_u16>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_u16string_view_ref_450_9bae0(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_c0f55(
        this: *mut Self,
        __f: *mut ToTemporalDateTime_Lambda_2764,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ToTemporalDateTime_Lambda_2764>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_u16string_view_ref_450_97e59);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut ToTemporalDateTime_Lambda_2764;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<ToTemporalDateTime_Lambda_2764>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_88e00(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_ed4a0 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_string_view_ref_450_3571a(
        ret: *mut result<unique_ptr_ParsedZonedDateTime, temporal_rs_TemporalError>,
        __buf: *const __policy_storage,
        __args: basic_string_view<i8, char_traits_i8>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ToTemporalZonedDateTime_Lambda_3024;
        __invoke_r_73a0(ret, func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_string_view_ref_450_f0091(
        p0: *mut result<unique_ptr_ParsedZonedDateTime, temporal_rs_TemporalError>,
        p1: *const __policy_storage,
        p2: *mut basic_string_view<i8, char_traits_i8>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_string_view_ref_450_3571a(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_c6cd2(
        this: *mut Self,
        __f: *mut ToTemporalZonedDateTime_Lambda_3024,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ToTemporalZonedDateTime_Lambda_3024>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_string_view_ref_450_f0091);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut ToTemporalZonedDateTime_Lambda_3024;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<ToTemporalZonedDateTime_Lambda_3024>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_9d9cc(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_681f1 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_u16string_view_ref_450_300d9(
        ret: *mut result<unique_ptr_ParsedZonedDateTime, temporal_rs_TemporalError>,
        __buf: *const __policy_storage,
        __args: basic_string_view<u16, char_traits_u16>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ToTemporalZonedDateTime_Lambda_3029;
        __invoke_r_daf5(ret, func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_u16string_view_ref_450_d294a(
        p0: *mut result<unique_ptr_ParsedZonedDateTime, temporal_rs_TemporalError>,
        p1: *const __policy_storage,
        p2: *mut basic_string_view<u16, char_traits_u16>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_u16string_view_ref_450_300d9(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_f7e73(
        this: *mut Self,
        __f: *mut ToTemporalZonedDateTime_Lambda_3029,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ToTemporalZonedDateTime_Lambda_3029>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_u16string_view_ref_450_d294a);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut ToTemporalZonedDateTime_Lambda_3029;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<ToTemporalZonedDateTime_Lambda_3029>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_19cdf(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_046b9 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_string_view_ref_450_e7b2f(
        ret: *mut result<unique_ptr_PlainTime, temporal_rs_TemporalError>,
        __buf: *const __policy_storage,
        __args: basic_string_view<i8, char_traits_i8>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ToTemporalTime_Lambda_2508;
        __invoke_r_9c39(ret, func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_string_view_ref_450_d0805(
        p0: *mut result<unique_ptr_PlainTime, temporal_rs_TemporalError>,
        p1: *const __policy_storage,
        p2: *mut basic_string_view<i8, char_traits_i8>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_string_view_ref_450_e7b2f(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_f20a9(this: *mut Self, __f: *mut ToTemporalTime_Lambda_2508) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ToTemporalTime_Lambda_2508>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_string_view_ref_450_d0805);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut ToTemporalTime_Lambda_2508;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<ToTemporalTime_Lambda_2508>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_7204f(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_814d0 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_u16string_view_ref_450_c7c64(
        ret: *mut result<unique_ptr_PlainTime, temporal_rs_TemporalError>,
        __buf: *const __policy_storage,
        __args: basic_string_view<u16, char_traits_u16>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut ToTemporalTime_Lambda_2512;
        __invoke_r_b51f(ret, func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_u16string_view_ref_450_a2953(
        p0: *mut result<unique_ptr_PlainTime, temporal_rs_TemporalError>,
        p1: *const __policy_storage,
        p2: *mut basic_string_view<u16, char_traits_u16>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_u16string_view_ref_450_c7c64(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_ebaec(this: *mut Self, __f: *mut ToTemporalTime_Lambda_2512) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ToTemporalTime_Lambda_2512>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_u16string_view_ref_450_a2953);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut ToTemporalTime_Lambda_2512;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<ToTemporalTime_Lambda_2512>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_8271c(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_7b132 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_string_view_ref_450_9b16c(
        ret: *mut result<temporal_rs_OwnedRelativeTo, temporal_rs_TemporalError>,
        __buf: *const __policy_storage,
        __args: basic_string_view<i8, char_traits_i8>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GetTemporalRelativeToOptionHandleUndefined_Lambda_3399;
        __invoke_r_ec08(ret, func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_string_view_ref_450_307d1(
        p0: *mut result<temporal_rs_OwnedRelativeTo, temporal_rs_TemporalError>,
        p1: *const __policy_storage,
        p2: *mut basic_string_view<i8, char_traits_i8>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_string_view_ref_450_9b16c(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_3ee18(
        this: *mut Self,
        __f: *mut GetTemporalRelativeToOptionHandleUndefined_Lambda_3399,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const GetTemporalRelativeToOptionHandleUndefined_Lambda_3399>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_string_view_ref_450_307d1);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut GetTemporalRelativeToOptionHandleUndefined_Lambda_3399;
        } else {
            *(*this).__buf_.__large() =
                rt::operator_new(size_of::<GetTemporalRelativeToOptionHandleUndefined_Lambda_3399>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_7f4de(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_cf594 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_u16string_view_ref_450_6ee0a(
        ret: *mut result<temporal_rs_OwnedRelativeTo, temporal_rs_TemporalError>,
        __buf: *const __policy_storage,
        __args: basic_string_view<u16, char_traits_u16>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut GetTemporalRelativeToOptionHandleUndefined_Lambda_3404;
        __invoke_r_0e8a(ret, func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_u16string_view_ref_450_d1733(
        p0: *mut result<temporal_rs_OwnedRelativeTo, temporal_rs_TemporalError>,
        p1: *const __policy_storage,
        p2: *mut basic_string_view<u16, char_traits_u16>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_u16string_view_ref_450_6ee0a(p0, p1, *p2)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_e2af7(
        this: *mut Self,
        __f: *mut GetTemporalRelativeToOptionHandleUndefined_Lambda_3404,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const GetTemporalRelativeToOptionHandleUndefined_Lambda_3404>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_u16string_view_ref_450_d1733);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut GetTemporalRelativeToOptionHandleUndefined_Lambda_3404;
        } else {
            *(*this).__buf_.__large() =
                rt::operator_new(size_of::<GetTemporalRelativeToOptionHandleUndefined_Lambda_3404>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_5ac45(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_906ab {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_0506e(
        __buf: *const __policy_storage,
    ) -> Handle<Object> {
        let func = *(*__buf).__large() as *mut AccessInfoFactory_ComputeAccessorDescriptorAccessInfo_Lambda;
        __invoke_r_Handle_Object_Lambda_ref(func)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_33fa9(
        this: *mut Self,
        __f: *mut AccessInfoFactory_ComputeAccessorDescriptorAccessInfo_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const AccessInfoFactory_ComputeAccessorDescriptorAccessInfo_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_0506e);
        (*this).__policy_ = __policy::__function___create_Lambda_367_f0976();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut AccessInfoFactory_ComputeAccessorDescriptorAccessInfo_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<AccessInfoFactory_ComputeAccessorDescriptorAccessInfo_Lambda>())
                    as *mut AccessInfoFactory_ComputeAccessorDescriptorAccessInfo_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_a16a1(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_cb8db {
    #[inline]
    pub unsafe fn __function___call_func_fn___policy_storage_ptr_Isolate_ptr_FormattedValue_0542c(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_3: *const FormattedValue,
    ) -> MaybeDirectHandle<JSArray> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<JSArray>>;
        __invoke_r_fn_ref_T_T_355::<*mut Isolate, *const FormattedValue, MaybeDirectHandle<JSArray>>(
            *func, __args, __args_3,
        )
    }

    #[inline]
    pub unsafe fn __function_ctor_fn_0_fn_ref_460_d1251(
        this: *mut Self,
        __f: Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<JSArray>>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_fn_105_9d831::<*mut Isolate, *const FormattedValue, MaybeDirectHandle<JSArray>>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_fn___policy_storage_ptr_Isolate_ptr_FormattedValue_0542c);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<JSArray>>,
                __f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<JSArray>>,
                >())
                    as *mut Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<JSArray>>,
                __f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_fe242(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_ad77b {
    #[inline]
    pub unsafe fn __function___call_func_fn___policy_storage_ptr_Isolate_ptr_FormattedValue_f6b98(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_3: *const FormattedValue,
    ) -> MaybeDirectHandle<String_> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<String_>>;
        __invoke_r_fn_ref_T_T_355::<*mut Isolate, *const FormattedValue, MaybeDirectHandle<String_>>(
            *func, __args, __args_3,
        )
    }

    #[inline]
    pub unsafe fn __function_ctor_fn_0_fn_ref_460_d23a7(
        this: *mut Self,
        __f: Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<String_>>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_fn_105_9d831::<*mut Isolate, *const FormattedValue, MaybeDirectHandle<String_>>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_fn___policy_storage_ptr_Isolate_ptr_FormattedValue_f6b98);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<String_>>,
                __f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<String_>>,
                >())
                    as *mut Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<String_>>,
                __f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_9261e(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_c8f54 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_i32_450_c7829(
        __buf: *const __policy_storage,
        __args: i32,
    ) -> Tagged_Smi {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut DeoptimizationLiteral_Read_Lambda_142;
        __invoke_r_Tagged_Smi_Lambda_ref_i32(func, __args)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_d4f3d(
        this: *mut Self,
        __f: *mut DeoptimizationLiteral_Read_Lambda_142,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const DeoptimizationLiteral_Read_Lambda_142>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_i32_450_c7829);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut DeoptimizationLiteral_Read_Lambda_142;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<DeoptimizationLiteral_Read_Lambda_142>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_57037(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_29f0b {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Zone_ptr_450_1dd6a(
        __buf: *const __policy_storage,
        __args: *mut Zone,
    ) -> *mut CallDescriptor {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut Pipeline_NewCSLinkageCodeStubBuiltinCompilationJob_Lambda;
        __invoke_r_dcad(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Zone_ptr_450_5cad8(
        __buf: *const __policy_storage,
        __args: *mut Zone,
    ) -> *mut CallDescriptor {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut Pipeline_NewJSLinkageCodeStubBuiltinCompilationJob_Lambda;
        __invoke_r_4fc9(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Zone_ptr_450_ec3bd(
        __buf: *const __policy_storage,
        __args: *mut Zone,
    ) -> *mut CallDescriptor {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut Pipeline_NewBytecodeHandlerCompilationJob_Lambda;
        __invoke_r_b056(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Zone_ptr_450_75a31(
        __buf: *const __policy_storage,
        __args: *mut Zone,
    ) -> *mut CallDescriptor {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut Pipeline_NewBytecodeHandlerCompilationJobTSA_Lambda;
        __invoke_r_e4b4(func, __args)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_e8569(
        this: *mut Self,
        __f: *mut Pipeline_NewCSLinkageCodeStubBuiltinCompilationJob_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const Pipeline_NewCSLinkageCodeStubBuiltinCompilationJob_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Zone_ptr_450_1dd6a);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut Pipeline_NewCSLinkageCodeStubBuiltinCompilationJob_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Pipeline_NewCSLinkageCodeStubBuiltinCompilationJob_Lambda>())
                    as *mut Pipeline_NewCSLinkageCodeStubBuiltinCompilationJob_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_c3c10(
        this: *mut Self,
        __f: *mut Pipeline_NewJSLinkageCodeStubBuiltinCompilationJob_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const Pipeline_NewJSLinkageCodeStubBuiltinCompilationJob_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Zone_ptr_450_5cad8);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut Pipeline_NewJSLinkageCodeStubBuiltinCompilationJob_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Pipeline_NewJSLinkageCodeStubBuiltinCompilationJob_Lambda>())
                    as *mut Pipeline_NewJSLinkageCodeStubBuiltinCompilationJob_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_61d6e(
        this: *mut Self,
        __f: *mut Pipeline_NewBytecodeHandlerCompilationJob_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const Pipeline_NewBytecodeHandlerCompilationJob_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Zone_ptr_450_ec3bd);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut Pipeline_NewBytecodeHandlerCompilationJob_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<Pipeline_NewBytecodeHandlerCompilationJob_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_3155e(
        this: *mut Self,
        __f: *mut Pipeline_NewBytecodeHandlerCompilationJobTSA_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const Pipeline_NewBytecodeHandlerCompilationJobTSA_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Zone_ptr_450_75a31);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut Pipeline_NewBytecodeHandlerCompilationJobTSA_Lambda;
        } else {
            *(*this).__buf_.__large() =
                rt::operator_new(size_of::<Pipeline_NewBytecodeHandlerCompilationJobTSA_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_bcd99(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_4180f(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_9d27a {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_OpIndex_ref_450_37c1f(
        __buf: *const __policy_storage,
        __args: OpIndex,
    ) -> Type {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_414;
        __Cr___invoke_r_Type_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_355_43d40(func, __args)
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_OpIndex_ref_450_3ad5c(
        p0: *const __policy_storage,
        p1: *mut OpIndex,
    ) -> Type {
        Self::__function___call_func_Lambda___policy_storage_ptr_OpIndex_ref_450_37c1f(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_OpIndex_ref_450_d1b3e(
        __buf: *const __policy_storage,
        __args: OpIndex,
    ) -> Type {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_245;
        __Cr___invoke_r_Type_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_355_f0dcf(func, __args)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_OpIndex_ref_450_d4e26(
        __buf: *const __policy_storage,
        __args: OpIndex,
    ) -> Type {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut TypeInferenceReducer_RefineTypesAfterBranch_Lambda_245<EmitProjectionReducer_511d>;
        __Cr___invoke_r_Type_Lambda_ref_OpIndex_Lambda_ref_OpIndex_ref_355_66704(func, __args)
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_OpIndex_ref_450_3b592(
        p0: *const __policy_storage,
        p1: *mut OpIndex,
    ) -> Type {
        Self::__function___call_func_Lambda___policy_storage_ptr_OpIndex_ref_450_d1b3e(p0, *p1)
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_OpIndex_ref_450_f912f(
        p0: *const __policy_storage,
        p1: *mut OpIndex,
    ) -> Type {
        Self::__function___call_func_Lambda___policy_storage_ptr_OpIndex_ref_450_d4e26(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_13e1d(
        this: *mut Self,
        __f: *mut TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_414,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_414>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_OpIndex_ref_450_3ad5c);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_414,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_414>())
                    as *mut TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_414,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_cce17(
        this: *mut Self,
        __f: *mut TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_245,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_245>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_OpIndex_ref_450_3b592);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_245,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_245>())
                    as *mut TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_245,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b8599(
        this: *mut Self,
        __f: *mut TypeInferenceReducer_RefineTypesAfterBranch_Lambda_245<EmitProjectionReducer_511d>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TypeInferenceReducer_RefineTypesAfterBranch_Lambda_245<EmitProjectionReducer_511d>>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_OpIndex_ref_450_f912f);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut TypeInferenceReducer_RefineTypesAfterBranch_Lambda_245<EmitProjectionReducer_511d>,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    TypeInferenceReducer_RefineTypesAfterBranch_Lambda_245<EmitProjectionReducer_511d>,
                >())
                    as *mut TypeInferenceReducer_RefineTypesAfterBranch_Lambda_245<EmitProjectionReducer_511d>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_303f8(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_d1e36(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_434d7 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_21efd(
        __buf: *const __policy_storage,
    ) -> V<WordWithBits<32>> {
        let func = *(*__buf).__large() as *mut MachineLoweringReducer_d739_ReduceNewArray_Lambda;
        __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_d1601(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_81892(
        __buf: *const __policy_storage,
    ) -> V<WordWithBits<32>> {
        let func = *(*__buf).__large() as *mut MachineLoweringReducer_d739_ReduceDoubleArrayMinMax_Lambda;
        __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_60afc(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_69232(
        __buf: *const __policy_storage,
    ) -> V<WordWithBits<32>> {
        let func = *(*__buf).__large() as *mut MachineLoweringReducer_d739_CreateSubstring_Lambda_2904;
        __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_b56f8(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_2898b(
        __buf: *const __policy_storage,
    ) -> V<WordWithBits<32>> {
        let func = *(*__buf).__large() as *mut MachineLoweringReducer_d739_CreateSubstring_Lambda_2915;
        __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_184f9(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_a494d(
        __buf: *const __policy_storage,
    ) -> V<WordWithBits<32>> {
        let func = *(*__buf).__large() as *mut MachineLoweringReducer_d739_ReduceStringLocaleCompareIntl_Lambda_3259;
        __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_d687e(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_37e0b(
        __buf: *const __policy_storage,
    ) -> V<WordWithBits<32>> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5818;
        __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_c755c(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_e1b9f(
        __buf: *const __policy_storage,
    ) -> V<WordWithBits<32>> {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5837;
        __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_9f3a3(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_1f8fb(
        __buf: *const __policy_storage,
    ) -> V<WordWithBits<32>> {
        let func = *(*__buf).__large() as *mut TurboshaftGraphBuildingInterface_ArrayFillImpl_Lambda;
        __Cr___invoke_r_V_Word32_Lambda_ref_Lambda_ref_355_47f29(func)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_0e91b(
        this: *mut Self,
        __f: *mut MachineLoweringReducer_d739_ReduceNewArray_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MachineLoweringReducer_d739_ReduceNewArray_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_21efd);
        (*this).__policy_ = __policy::__function___create_Lambda_367_cb85a();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut MachineLoweringReducer_d739_ReduceNewArray_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<MachineLoweringReducer_d739_ReduceNewArray_Lambda>())
                    as *mut MachineLoweringReducer_d739_ReduceNewArray_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_30e2c(
        this: *mut Self,
        __f: *mut MachineLoweringReducer_d739_ReduceDoubleArrayMinMax_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MachineLoweringReducer_d739_ReduceDoubleArrayMinMax_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_81892);
        (*this).__policy_ = __policy::__function___create_Lambda_367_6d700();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut MachineLoweringReducer_d739_ReduceDoubleArrayMinMax_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<MachineLoweringReducer_d739_ReduceDoubleArrayMinMax_Lambda>())
                    as *mut MachineLoweringReducer_d739_ReduceDoubleArrayMinMax_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_7084f(
        this: *mut Self,
        __f: *mut MachineLoweringReducer_d739_CreateSubstring_Lambda_2904,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MachineLoweringReducer_d739_CreateSubstring_Lambda_2904>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_69232);
        (*this).__policy_ = __policy::__function___create_Lambda_367_bed03();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut MachineLoweringReducer_d739_CreateSubstring_Lambda_2904,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<MachineLoweringReducer_d739_CreateSubstring_Lambda_2904>())
                    as *mut MachineLoweringReducer_d739_CreateSubstring_Lambda_2904,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_d7384(
        this: *mut Self,
        __f: *mut MachineLoweringReducer_d739_CreateSubstring_Lambda_2915,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MachineLoweringReducer_d739_CreateSubstring_Lambda_2915>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_2898b);
        (*this).__policy_ = __policy::__function___create_Lambda_367_711dc();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut MachineLoweringReducer_d739_CreateSubstring_Lambda_2915,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<MachineLoweringReducer_d739_CreateSubstring_Lambda_2915>())
                    as *mut MachineLoweringReducer_d739_CreateSubstring_Lambda_2915,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_66a4c(
        this: *mut Self,
        __f: *mut MachineLoweringReducer_d739_ReduceStringLocaleCompareIntl_Lambda_3259,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MachineLoweringReducer_d739_ReduceStringLocaleCompareIntl_Lambda_3259>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_a494d);
        (*this).__policy_ = __policy::__function___create_Lambda_367_fb4ba();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut MachineLoweringReducer_d739_ReduceStringLocaleCompareIntl_Lambda_3259,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<MachineLoweringReducer_d739_ReduceStringLocaleCompareIntl_Lambda_3259>())
                    as *mut MachineLoweringReducer_d739_ReduceStringLocaleCompareIntl_Lambda_3259,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_932ff(
        this: *mut Self,
        __f: *mut TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5818,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5818>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_37e0b);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5818,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5818>())
                    as *mut TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5818,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_526bd(
        this: *mut Self,
        __f: *mut TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5837,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5837>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_e1b9f);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5837,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5837>())
                    as *mut TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5837,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_a9d65(
        this: *mut Self,
        __f: *mut TurboshaftGraphBuildingInterface_ArrayFillImpl_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TurboshaftGraphBuildingInterface_ArrayFillImpl_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_1f8fb);
        (*this).__policy_ = __policy::__function___create_Lambda_367_69617();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut TurboshaftGraphBuildingInterface_ArrayFillImpl_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<TurboshaftGraphBuildingInterface_ArrayFillImpl_Lambda>())
                    as *mut TurboshaftGraphBuildingInterface_ArrayFillImpl_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_cc07b(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> *mut BasicBlock> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_849a7(
        __buf: *const __policy_storage,
    ) -> *mut BasicBlock {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut MaglevGraphBuilder_VisitJumpLoop_Lambda;
        __invoke_r_BasicBlock_ptr_Lambda_ref(func)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_f163d(
        this: *mut Self,
        __f: *mut MaglevGraphBuilder_VisitJumpLoop_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MaglevGraphBuilder_VisitJumpLoop_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_849a7);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut MaglevGraphBuilder_VisitJumpLoop_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<MaglevGraphBuilder_VisitJumpLoop_Lambda>())
                    as *mut MaglevGraphBuilder_VisitJumpLoop_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_15ca5(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, f64)> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_f64_450_6030b(
        __buf: *const __policy_storage,
        __args: f64,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut LazyCompileDispatcher_ScheduleIdleTaskFromAnyThread_Lambda;
        __invoke_r_void_Lambda_ref_f64(func, __args);
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_4cb71(
        this: *mut Self,
        __f: *mut LazyCompileDispatcher_ScheduleIdleTaskFromAnyThread_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const LazyCompileDispatcher_ScheduleIdleTaskFromAnyThread_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_f64_450_6030b);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut LazyCompileDispatcher_ScheduleIdleTaskFromAnyThread_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<LazyCompileDispatcher_ScheduleIdleTaskFromAnyThread_Lambda>())
                    as *mut LazyCompileDispatcher_ScheduleIdleTaskFromAnyThread_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_a0b6e(__f: *mut Self) -> Self {
        let this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__destroy.is_some() {
            (*__f).__policy_ = __policy::__function___create_empty_0c0a7();
            (*__f).__func_ = None;
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_8e108(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_ed099 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_d6263(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        let func = *(*__buf).__large() as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2835;
        __invoke_r_void_Lambda_ref_6890(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_b1c93(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2864;
        __invoke_r_void_Lambda_ref_ebd0(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_ced90(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2875;
        __invoke_r_void_Lambda_ref_fa14(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_de168(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2896;
        __invoke_r_void_Lambda_ref_0c15(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_b19c4(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2911;
        __invoke_r_void_Lambda_ref_dd4a(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_8219c(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2925;
        __invoke_r_void_Lambda_ref_8c03(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_dba97(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2968;
        __invoke_r_void_Lambda_ref_e704(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_a3ae9(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2976;
        __invoke_r_void_Lambda_ref_40b6(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_857d3(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2988;
        __invoke_r_void_Lambda_ref_6a97(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_4f707(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3000;
        __invoke_r_void_Lambda_ref_d67f(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_ff856(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3021;
        __invoke_r_void_Lambda_ref_147e(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_e6c60(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3042;
        __invoke_r_void_Lambda_ref_a04d(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_e2c16(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3063;
        __invoke_r_void_Lambda_ref_fcc4(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_5c649(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3102;
        __invoke_r_void_Lambda_ref_c31d(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_78078(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3121;
        __invoke_r_void_Lambda_ref_34ce(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_3ed40(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3130;
        __invoke_r_void_Lambda_ref_b6a8(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_90b81(
        __buf: *const __policy_storage,
        __args: *mut ParallelItem,
        __args_3: *mut JobDelegate,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3138;
        __invoke_r_void_Lambda_ref_90ff(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_e2d34(
        this: *mut Self,
        __f: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2835,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MarkCompactCollector_ClearNonLiveReferences_Lambda_2835>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_d6263);
        (*this).__policy_ = __policy::__function___create_Lambda_367_89a84();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2835,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollector_ClearNonLiveReferences_Lambda_2835>())
                    as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2835,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_57d54(
        this: *mut Self,
        __f: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2864,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MarkCompactCollector_ClearNonLiveReferences_Lambda_2864>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_b1c93);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2864,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollector_ClearNonLiveReferences_Lambda_2864>())
                    as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2864,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_dd9f0(
        this: *mut Self,
        __f: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2875,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MarkCompactCollector_ClearNonLiveReferences_Lambda_2875>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_ced90);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2875,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollector_ClearNonLiveReferences_Lambda_2875>())
                    as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2875,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_18e44(
        this: *mut Self,
        __f: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2896,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MarkCompactCollector_ClearNonLiveReferences_Lambda_2896>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_de168);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2896,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollector_ClearNonLiveReferences_Lambda_2896>())
                    as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2896,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_d1acb(
        this: *mut Self,
        __f: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2911,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MarkCompactCollector_ClearNonLiveReferences_Lambda_2911>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_b19c4);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2911,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollector_ClearNonLiveReferences_Lambda_2911>())
                    as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2911,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_681ee(
        this: *mut Self,
        __f: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2925,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MarkCompactCollector_ClearNonLiveReferences_Lambda_2925>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_8219c);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2925,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollector_ClearNonLiveReferences_Lambda_2925>())
                    as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2925,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b3634(
        this: *mut Self,
        __f: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2968,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MarkCompactCollector_ClearNonLiveReferences_Lambda_2968>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_dba97);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2968,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollector_ClearNonLiveReferences_Lambda_2968>())
                    as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2968,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_d47f6(
        this: *mut Self,
        __f: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2976,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MarkCompactCollector_ClearNonLiveReferences_Lambda_2976>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_a3ae9);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2976,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollector_ClearNonLiveReferences_Lambda_2976>())
                    as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2976,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_182d4(
        this: *mut Self,
        __f: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2988,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MarkCompactCollector_ClearNonLiveReferences_Lambda_2988>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_857d3);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2988,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollector_ClearNonLiveReferences_Lambda_2988>())
                    as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_2988,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_4ddf3(
        this: *mut Self,
        __f: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3000,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MarkCompactCollector_ClearNonLiveReferences_Lambda_3000>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_4f707);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3000,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollector_ClearNonLiveReferences_Lambda_3000>())
                    as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3000,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_43be5(
        this: *mut Self,
        __f: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3021,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MarkCompactCollector_ClearNonLiveReferences_Lambda_3021>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_ff856);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3021,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollector_ClearNonLiveReferences_Lambda_3021>())
                    as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3021,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_d4e8e(
        this: *mut Self,
        __f: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3042,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MarkCompactCollector_ClearNonLiveReferences_Lambda_3042>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_e6c60);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3042,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollector_ClearNonLiveReferences_Lambda_3042>())
                    as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3042,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_79613(
        this: *mut Self,
        __f: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3063,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MarkCompactCollector_ClearNonLiveReferences_Lambda_3063>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_e2c16);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3063,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollector_ClearNonLiveReferences_Lambda_3063>())
                    as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3063,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_10414(
        this: *mut Self,
        __f: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3102,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MarkCompactCollector_ClearNonLiveReferences_Lambda_3102>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_5c649);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3102,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollector_ClearNonLiveReferences_Lambda_3102>())
                    as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3102,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_f402a(
        this: *mut Self,
        __f: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3121,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MarkCompactCollector_ClearNonLiveReferences_Lambda_3121>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_78078);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3121,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollector_ClearNonLiveReferences_Lambda_3121>())
                    as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3121,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_2472b(
        this: *mut Self,
        __f: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3130,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MarkCompactCollector_ClearNonLiveReferences_Lambda_3130>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_3ed40);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3130,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollector_ClearNonLiveReferences_Lambda_3130>())
                    as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3130,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_77295(
        this: *mut Self,
        __f: *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3138,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MarkCompactCollector_ClearNonLiveReferences_Lambda_3138>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_ParallelItem_ptr_JobDelega_90b81);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3138,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<MarkCompactCollector_ClearNonLiveReferences_Lambda_3138>())
                    as *mut MarkCompactCollector_ClearNonLiveReferences_Lambda_3138,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_a7d1d(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_b3339(__f: *mut Self) -> Self {
        let this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__destroy.is_some() {
            (*__f).__policy_ = __policy::__function___create_empty_0c0a7();
            (*__f).__func_ = None;
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_3329a(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_41bc2 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Handle_DebugInfo_ref_450_a19d4(
        __buf: *const __policy_storage,
        __args: Handle<DebugInfo>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Debug_ClearAllBreakPoints_Lambda;
        __Cr___invoke_r_void_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_355_f2934(func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Handle_DebugInfo_ref_450_4c646(
        p0: *const __policy_storage,
        p1: *mut Handle<DebugInfo>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Handle_DebugInfo_ref_450_a19d4(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Handle_DebugInfo_ref_450_6a8f8(
        __buf: *const __policy_storage,
        __args: Handle<DebugInfo>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Debug_RemoveAllCoverageInfos_Lambda;
        __Cr___invoke_r_void_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_355_32437(func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Handle_DebugInfo_ref_450_29bb0(
        p0: *const __policy_storage,
        p1: *mut Handle<DebugInfo>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Handle_DebugInfo_ref_450_6a8f8(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Handle_DebugInfo_ref_450_d2a0c(
        __buf: *const __policy_storage,
        __args: Handle<DebugInfo>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Debug_ClearAllDebuggerHints_Lambda;
        __Cr___invoke_r_void_Lambda_ref_Handle_DebugInfo_Lambda_ref_Handle_DebugInfo_ref_355_d110f(func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Handle_DebugInfo_ref_450_796ce(
        p0: *const __policy_storage,
        p1: *mut Handle<DebugInfo>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Handle_DebugInfo_ref_450_d2a0c(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_fe6f6(
        this: *mut Self,
        __f: *mut Debug_ClearAllBreakPoints_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const Debug_ClearAllBreakPoints_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Handle_DebugInfo_ref_450_4c646);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Debug_ClearAllBreakPoints_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Debug_ClearAllBreakPoints_Lambda>())
                    as *mut Debug_ClearAllBreakPoints_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_fd8e8(
        this: *mut Self,
        __f: *mut Debug_RemoveAllCoverageInfos_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const Debug_RemoveAllCoverageInfos_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Handle_DebugInfo_ref_450_29bb0);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Debug_RemoveAllCoverageInfos_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Debug_RemoveAllCoverageInfos_Lambda>())
                    as *mut Debug_RemoveAllCoverageInfos_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_9ba26(
        this: *mut Self,
        __f: *mut Debug_ClearAllDebuggerHints_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const Debug_ClearAllDebuggerHints_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Handle_DebugInfo_ref_450_796ce);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut Debug_ClearAllDebuggerHints_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<Debug_ClearAllDebuggerHints_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_6ea99(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_77619 {
    #[inline]
    pub unsafe fn __call_func_Lambda_Handle_NativeContext_ref(
        __buf: *const __policy_storage,
        __args: Handle<NativeContext>,
    ) {
        let func = *(*__buf).__large() as *mut V8HeapExplorer_CollectTemporaryNativeContextTags_Lambda;
        __invoke_r_void_Lambda_ref_c0b1(func, __args);
    }

    pub unsafe fn __call_func_Lambda_plain_Handle_NativeContext_ref(
        p0: *const __policy_storage,
        p1: *mut Handle<NativeContext>,
    ) {
        Self::__call_func_Lambda_Handle_NativeContext_ref(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_431b9(
        this: *mut Self,
        __f: *mut V8HeapExplorer_CollectTemporaryNativeContextTags_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8HeapExplorer_CollectTemporaryNativeContextTags_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__call_func_Lambda_plain_Handle_NativeContext_ref);
        (*this).__policy_ = __policy::__function___create_Lambda_367_62fdf();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut V8HeapExplorer_CollectTemporaryNativeContextTags_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<V8HeapExplorer_CollectTemporaryNativeContextTags_Lambda>())
                    as *mut V8HeapExplorer_CollectTemporaryNativeContextTags_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_8057b(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_a769c(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_d789a {
    #[inline]
    pub unsafe fn __call_func_fn_Heap_ptr(
        __buf: *const __policy_storage,
        __args: *mut Heap,
        __args_3: usize,
        __args_4: usize,
        __args_5: bool,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut Option<unsafe fn(*mut Heap, usize, usize, bool)>;
        __invoke_r_void_fn_ref_35f4(*func, __args, __args_3, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn __function_ctor_fn_0_fn_ref_460_095dc(
        this: *mut Self,
        __f: Option<unsafe fn(*mut Heap, usize, usize, bool)>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null_fn(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__call_func_fn_Heap_ptr);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Option<unsafe fn(*mut Heap, usize, usize, bool)>, __f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Option<unsafe fn(*mut Heap, usize, usize, bool)>>())
                    as *mut Option<unsafe fn(*mut Heap, usize, usize, bool)>,
                __f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_4a076(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Isolate_PromiseHandler)> {
    #[inline]
    pub unsafe fn __call_func_Lambda_PromiseHandler_ref(
        __buf: *const __policy_storage,
        __args: Isolate_PromiseHandler,
    ) {
        let func = *(*__buf).__large() as *mut Debug_OnException_Lambda;
        __invoke_r_void_Lambda_ref_PromiseHandler(func, __args);
    }

    pub unsafe fn __call_func_Lambda_plain_PromiseHandler_ref(
        p0: *const __policy_storage,
        p1: *mut Isolate_PromiseHandler,
    ) {
        Self::__call_func_Lambda_PromiseHandler_ref(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_96aea(this: *mut Self, __f: *mut Debug_OnException_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const Debug_OnException_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__call_func_Lambda_plain_PromiseHandler_ref);
        (*this).__policy_ = __policy::__function___create_Lambda_367_7b435();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Debug_OnException_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Debug_OnException_Lambda>()) as *mut Debug_OnException_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_1f53d(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_5a0dd {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Label_ptr_Distance_450_09c54(
        __buf: *const __policy_storage,
        __args: *mut Label,
        __args_3: Label_Distance,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut BaselineCompiler_VisitToBooleanLogicalNot_Lambda;
        __invoke_r_void_Lambda_ref_2f1a(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Label_ptr_Distance_450_0ecad(
        __buf: *const __policy_storage,
        __args: *mut Label,
        __args_3: Label_Distance,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut BaselineCompiler_VisitLogicalNot_Lambda;
        __invoke_r_void_Lambda_ref_8381(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Label_ptr_Distance_450_f1ebb(
        __buf: *const __policy_storage,
        __args: *mut Label,
        __args_3: Label_Distance,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut BaselineCompiler_TryEmitInlineSmiCompare_19_668_657_Lambda;
        __Cr___invoke_r_Lambda_ref_Label_ptr_ref_Distance_ref_355_8d729::<19, 668, 657, { kLessThanEqual }>(
            func, __args, __args_3,
        );
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Label_ptr_Distance_450_c82a4(
        __buf: *const __policy_storage,
        __args: *mut Label,
        __args_3: Label_Distance,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut BaselineCompiler_TryEmitInlineSmiCompare_18_660_655_Lambda;
        __Cr___invoke_r_Lambda_ref_Label_ptr_ref_Distance_ref_355_8d729::<18, 660, 655, { kLessThan }>(
            func, __args, __args_3,
        );
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Label_ptr_Distance_450_e9d43(
        __buf: *const __policy_storage,
        __args: *mut Label,
        __args_3: Label_Distance,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut BaselineCompiler_TryEmitInlineSmiCompare_21_672_658_Lambda;
        __Cr___invoke_r_Lambda_ref_Label_ptr_ref_Distance_ref_355_57bcb::<21, 672, 658, { kLessThanEqual }>(
            func, __args, __args_3,
        );
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Label_ptr_Distance_450_6f268(
        __buf: *const __policy_storage,
        __args: *mut Label,
        __args_3: Label_Distance,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut BaselineCompiler_TryEmitInlineSmiCompare_20_664_656_Lambda;
        __Cr___invoke_r_Lambda_ref_Label_ptr_ref_Distance_ref_355_57bcb::<20, 664, 656, { kLessThan }>(
            func, __args, __args_3,
        );
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Label_ptr_Distance_450_fac10(
        __buf: *const __policy_storage,
        __args: *mut Label,
        __args_3: Label_Distance,
    ) {
        let func = *(*__buf).__large() as *mut BaselineCompiler_TryEmitInlineSmiCompare_16_642_636_Lambda;
        __Cr___invoke_r_Lambda_ref_Label_ptr_ref_Distance_ref_355_83dbd::<16, 642, 636>(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Label_ptr_Distance_450_df0cd(
        __buf: *const __policy_storage,
        __args: *mut Label,
        __args_3: Label_Distance,
    ) {
        let func = *(*__buf).__large() as *mut BaselineCompiler_TryEmitInlineSmiCompare_17_652_645_Lambda;
        __Cr___invoke_r_Lambda_ref_Label_ptr_ref_Distance_ref_355_83dbd::<17, 652, 645>(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Label_ptr_Distance_450_0f2c0(
        __buf: *const __policy_storage,
        __args: *mut Label,
        __args_3: Label_Distance,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut BaselineCompiler_VisitTestReferenceEqual_Lambda;
        __invoke_r_void_Lambda_ref_6e7a(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Label_ptr_Distance_450_7eb8b(
        __buf: *const __policy_storage,
        __args: *mut Label,
        __args_3: Label_Distance,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut BaselineCompiler_VisitTestNull_Lambda;
        __invoke_r_void_Lambda_ref_a006(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Label_ptr_Distance_450_4feb1(
        __buf: *const __policy_storage,
        __args: *mut Label,
        __args_3: Label_Distance,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut BaselineCompiler_VisitTestUndefined_Lambda;
        __invoke_r_void_Lambda_ref_fdc0(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_9a9b5(
        this: *mut Self,
        __f: *mut BaselineCompiler_VisitToBooleanLogicalNot_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const BaselineCompiler_VisitToBooleanLogicalNot_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Label_ptr_Distance_450_09c54);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut BaselineCompiler_VisitToBooleanLogicalNot_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<BaselineCompiler_VisitToBooleanLogicalNot_Lambda>())
                    as *mut BaselineCompiler_VisitToBooleanLogicalNot_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_4b188(
        this: *mut Self,
        __f: *mut BaselineCompiler_VisitLogicalNot_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const BaselineCompiler_VisitLogicalNot_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Label_ptr_Distance_450_0ecad);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut BaselineCompiler_VisitLogicalNot_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<BaselineCompiler_VisitLogicalNot_Lambda>())
                    as *mut BaselineCompiler_VisitLogicalNot_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_0ded9(
        this: *mut Self,
        __f: *mut BaselineCompiler_TryEmitInlineSmiCompare_16_642_636_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const BaselineCompiler_TryEmitInlineSmiCompare_16_642_636_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Label_ptr_Distance_450_fac10);
        (*this).__policy_ = __policy::__function___create_Lambda_367_dbfc6();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut BaselineCompiler_TryEmitInlineSmiCompare_16_642_636_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<BaselineCompiler_TryEmitInlineSmiCompare_16_642_636_Lambda>())
                    as *mut BaselineCompiler_TryEmitInlineSmiCompare_16_642_636_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_eb84b(
        this: *mut Self,
        __f: *mut BaselineCompiler_TryEmitInlineSmiCompare_19_668_657_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const BaselineCompiler_TryEmitInlineSmiCompare_19_668_657_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Label_ptr_Distance_450_f1ebb);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut BaselineCompiler_TryEmitInlineSmiCompare_19_668_657_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<BaselineCompiler_TryEmitInlineSmiCompare_19_668_657_Lambda>())
                    as *mut BaselineCompiler_TryEmitInlineSmiCompare_19_668_657_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_6f8e9(
        this: *mut Self,
        __f: *mut BaselineCompiler_TryEmitInlineSmiCompare_18_660_655_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const BaselineCompiler_TryEmitInlineSmiCompare_18_660_655_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Label_ptr_Distance_450_c82a4);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut BaselineCompiler_TryEmitInlineSmiCompare_18_660_655_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<BaselineCompiler_TryEmitInlineSmiCompare_18_660_655_Lambda>())
                    as *mut BaselineCompiler_TryEmitInlineSmiCompare_18_660_655_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_e05f8(
        this: *mut Self,
        __f: *mut BaselineCompiler_TryEmitInlineSmiCompare_21_672_658_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const BaselineCompiler_TryEmitInlineSmiCompare_21_672_658_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Label_ptr_Distance_450_e9d43);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut BaselineCompiler_TryEmitInlineSmiCompare_21_672_658_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<BaselineCompiler_TryEmitInlineSmiCompare_21_672_658_Lambda>())
                    as *mut BaselineCompiler_TryEmitInlineSmiCompare_21_672_658_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_61df4(
        this: *mut Self,
        __f: *mut BaselineCompiler_TryEmitInlineSmiCompare_17_652_645_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const BaselineCompiler_TryEmitInlineSmiCompare_17_652_645_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Label_ptr_Distance_450_df0cd);
        (*this).__policy_ = __policy::__function___create_Lambda_367_bd215();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut BaselineCompiler_TryEmitInlineSmiCompare_17_652_645_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<BaselineCompiler_TryEmitInlineSmiCompare_17_652_645_Lambda>())
                    as *mut BaselineCompiler_TryEmitInlineSmiCompare_17_652_645_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_505c7(
        this: *mut Self,
        __f: *mut BaselineCompiler_TryEmitInlineSmiCompare_20_664_656_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const BaselineCompiler_TryEmitInlineSmiCompare_20_664_656_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Label_ptr_Distance_450_6f268);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut BaselineCompiler_TryEmitInlineSmiCompare_20_664_656_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<BaselineCompiler_TryEmitInlineSmiCompare_20_664_656_Lambda>())
                    as *mut BaselineCompiler_TryEmitInlineSmiCompare_20_664_656_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_4e448(
        this: *mut Self,
        __f: *mut BaselineCompiler_VisitTestReferenceEqual_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const BaselineCompiler_VisitTestReferenceEqual_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Label_ptr_Distance_450_0f2c0);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut BaselineCompiler_VisitTestReferenceEqual_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<BaselineCompiler_VisitTestReferenceEqual_Lambda>())
                    as *mut BaselineCompiler_VisitTestReferenceEqual_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_10d4a(
        this: *mut Self,
        __f: *mut BaselineCompiler_VisitTestNull_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const BaselineCompiler_VisitTestNull_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Label_ptr_Distance_450_7eb8b);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut BaselineCompiler_VisitTestNull_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<BaselineCompiler_VisitTestNull_Lambda>())
                    as *mut BaselineCompiler_VisitTestNull_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b08f7(
        this: *mut Self,
        __f: *mut BaselineCompiler_VisitTestUndefined_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const BaselineCompiler_VisitTestUndefined_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Label_ptr_Distance_450_4feb1);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut BaselineCompiler_VisitTestUndefined_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<BaselineCompiler_VisitTestUndefined_Lambda>())
                    as *mut BaselineCompiler_VisitTestUndefined_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_363a0(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_ee7a8 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_TNode_Object_ref_450_1febc(
        __buf: *const __policy_storage,
        __args: TNode<Object>,
    ) {
        let func = *(*__buf).__large() as *mut PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2934;
        __invoke_r_void_Lambda_ref_TNode_Object(func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_TNode_Object_ref_450_2191c(
        p0: *const __policy_storage,
        p1: *mut TNode<Object>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_TNode_Object_ref_450_1febc(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_a3307(
        this: *mut Self,
        __f: *mut PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2934,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2934>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_TNode_Object_ref_450_2191c);
        (*this).__policy_ = __policy::__function___create_Lambda_367_c1de9();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2934,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2934>())
                    as *mut PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2934,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_2e178(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut TNode_Number)> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_a332b(
        __buf: *const __policy_storage,
        __args: TNode_Number,
    ) {
        let func = *(*__buf).__large() as *mut JSCallReducerAssembler_ReduceStringPrototypeStartsWith_Lambda;
        __Cr___invoke_r_void_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_355_99fad(func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_1e167(
        p0: *const __policy_storage,
        p1: *mut TNode_Number,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_a332b(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_fd450(
        __buf: *const __policy_storage,
        __args: TNode_Number,
    ) {
        let func = *(*__buf).__large() as *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1190;
        __Cr___invoke_r_void_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_355_a2d31(func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_ecd76(
        p0: *const __policy_storage,
        p1: *mut TNode_Number,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_fd450(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_b79cc(
        __buf: *const __policy_storage,
        __args: TNode_Number,
    ) {
        let func = *(*__buf).__large() as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeForEach_Lambda;
        __Cr___invoke_r_void_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_355_ec4cd(func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_6b988(
        p0: *const __policy_storage,
        p1: *mut TNode_Number,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_b79cc(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_93010(
        __buf: *const __policy_storage,
        __args: TNode_Number,
    ) {
        let func =
            *(*__buf).__large() as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1842;
        __Cr___invoke_r_void_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_355_fa80f(func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_71624(
        p0: *const __policy_storage,
        p1: *mut TNode_Number,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_93010(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_6017f(
        __buf: *const __policy_storage,
        __args: TNode_Number,
    ) {
        let func =
            *(*__buf).__large() as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1982;
        __Cr___invoke_r_void_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_355_e7dc8(func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_f9a19(
        p0: *const __policy_storage,
        p1: *mut TNode_Number,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_6017f(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_712a7(
        __buf: *const __policy_storage,
        __args: TNode_Number,
    ) {
        let func =
            *(*__buf).__large() as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2143;
        __Cr___invoke_r_void_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_355_3937a(func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_0035b(
        p0: *const __policy_storage,
        p1: *mut TNode_Number,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_712a7(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_57427(
        __buf: *const __policy_storage,
        __args: TNode_Number,
    ) {
        let func = *(*__buf).__large() as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeMap_Lambda;
        __Cr___invoke_r_void_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_355_e948a(func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_ef744(
        p0: *const __policy_storage,
        p1: *mut TNode_Number,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_57427(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_e7c93(
        __buf: *const __policy_storage,
        __args: TNode_Number,
    ) {
        let func = *(*__buf).__large() as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFind_Lambda;
        __Cr___invoke_r_void_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_355_4fb9c(func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_f74d3(
        p0: *const __policy_storage,
        p1: *mut TNode_Number,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_e7c93(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_e9e16(
        __buf: *const __policy_storage,
        __args: TNode_Number,
    ) {
        let func =
            *(*__buf).__large() as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeEverySome_Lambda;
        __Cr___invoke_r_void_Lambda_ref_TNode_Number_Lambda_ref_TNode_Number_ref_355_c6327(func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_2ee18(
        p0: *const __policy_storage,
        p1: *mut TNode_Number,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_TNode_Number_ref_450_e9e16(p0, *p1)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_72f11(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ReduceStringPrototypeStartsWith_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ReduceStringPrototypeStartsWith_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_1e167);
        (*this).__policy_ = __policy::__function___create_Lambda_367_37913();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut JSCallReducerAssembler_ReduceStringPrototypeStartsWith_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_ReduceStringPrototypeStartsWith_Lambda>())
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeStartsWith_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_a95e4(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1190,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1190>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_ecd76);
        (*this).__policy_ = __policy::__function___create_Lambda_367_7da38();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1190,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1190>())
                    as *mut JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1190,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_12b1a(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeForEach_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeForEach_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_6b988);
        (*this).__policy_ = __policy::__function___create_Lambda_367_c2f5a();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeForEach_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeForEach_Lambda>())
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeForEach_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_52e3e(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1842,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1842>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_71624);
        (*this).__policy_ = __policy::__function___create_Lambda_367_795f7();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1842,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1842>())
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1842,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_74f5c(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1982,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1982>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_f9a19);
        (*this).__policy_ = __policy::__function___create_Lambda_367_49133();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1982,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1982>())
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1982,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_7c359(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2143,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2143>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_0035b);
        (*this).__policy_ = __policy::__function___create_Lambda_367_6e582();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2143,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(
                    size_of::<IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2143>(),
                ) as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2143,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_8eddf(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeMap_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeMap_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_ef744);
        (*this).__policy_ = __policy::__function___create_Lambda_367_d66fa();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeMap_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeMap_Lambda>())
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeMap_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_94df3(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFind_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFind_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_f74d3);
        (*this).__policy_ = __policy::__function___create_Lambda_367_8c2ba();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFind_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFind_Lambda>())
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFind_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_35e38(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeEverySome_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeEverySome_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_TNode_Number_ref_450_2ee18);
        (*this).__policy_ = __policy::__function___create_Lambda_367_93c84();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeEverySome_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeEverySome_Lambda>())
                    as *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeEverySome_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_7a3c6(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_d878b {
    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Tagged_HeapObject_ref_Comp_acdf5(
        p0: *const __policy_storage,
        p1: *mut Tagged_HeapObject,
        p2: *mut CompressedObjectSlot,
        p3: *mut Tagged_HeapObject,
    ) {
        Self::__call_func_Tagged_HeapObject_ref(p0, *p1, *p2, *p3)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Tagged_HeapObject_ref_Comp_68156(
        __buf: *const __policy_storage,
        __args: Tagged_HeapObject,
        __args_3: CompressedObjectSlot,
        __args_4: Tagged_HeapObject,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3301;
        __invoke_r_void_Lambda_ref_2f0d(func, __args, __args_3, __args_4);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Tagged_HeapObject_ref_Comp_d0c85(
        p0: *const __policy_storage,
        p1: *mut Tagged_HeapObject,
        p2: *mut CompressedObjectSlot,
        p3: *mut Tagged_HeapObject,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Tagged_HeapObject_ref_Comp_68156(p0, *p1, *p2, *p3)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Tagged_HeapObject_ref_Comp_4f619(
        __buf: *const __policy_storage,
        __args: Tagged_HeapObject,
        __args_3: CompressedObjectSlot,
        __args_4: Tagged_HeapObject,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3372;
        __invoke_r_void_Lambda_ref_a56c(func, __args, __args_3, __args_4);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Tagged_HeapObject_ref_Comp_cb61f(
        p0: *const __policy_storage,
        p1: *mut Tagged_HeapObject,
        p2: *mut CompressedObjectSlot,
        p3: *mut Tagged_HeapObject,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Tagged_HeapObject_ref_Comp_4f619(p0, *p1, *p2, *p3)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Tagged_HeapObject_ref_Comp_4f17b(
        __buf: *const __policy_storage,
        __args: Tagged_HeapObject,
        __args_3: CompressedObjectSlot,
        __args_4: Tagged_HeapObject,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut MarkCompactCollector_FlushSFI_Lambda;
        __invoke_r_void_Lambda_ref_03fa(func, __args, __args_3, __args_4);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Tagged_HeapObject_ref_Comp_37f15(
        p0: *const __policy_storage,
        p1: *mut Tagged_HeapObject,
        p2: *mut CompressedObjectSlot,
        p3: *mut Tagged_HeapObject,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Tagged_HeapObject_ref_Comp_4f17b(p0, *p1, *p2, *p3)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Tagged_HeapObject_ref_Comp_c1007(
        __buf: *const __policy_storage,
        __args: Tagged_HeapObject,
        __args_3: CompressedObjectSlot,
        __args_4: Tagged_HeapObject,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut MarkCompactCollector_ClearFlushedJsFunctions_Lambda;
        __invoke_r_void_Lambda_ref_05ac(func, __args, __args_3, __args_4);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Tagged_HeapObject_ref_Comp_16758(
        p0: *const __policy_storage,
        p1: *mut Tagged_HeapObject,
        p2: *mut CompressedObjectSlot,
        p3: *mut Tagged_HeapObject,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Tagged_HeapObject_ref_Comp_c1007(p0, *p1, *p2, *p3)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Tagged_HeapObject_ref_Comp_bdfae(
        __buf: *const __policy_storage,
        __args: Tagged_HeapObject,
        __args_3: CompressedObjectSlot,
        __args_4: Tagged_HeapObject,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut MarkCompactCollector_ProcessJSWeakRefs_Lambda;
        __invoke_r_void_Lambda_ref_62aa(func, __args, __args_3, __args_4);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Tagged_HeapObject_ref_Comp_75540(
        p0: *const __policy_storage,
        p1: *mut Tagged_HeapObject,
        p2: *mut CompressedObjectSlot,
        p3: *mut Tagged_HeapObject,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Tagged_HeapObject_ref_Comp_bdfae(p0, *p1, *p2, *p3)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Tagged_HeapObject_ref_Comp_06f12(
        __buf: *const __policy_storage,
        __args: Tagged_HeapObject,
        __args_3: CompressedObjectSlot,
        __args_4: Tagged_HeapObject,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222;
        __invoke_r_void_Lambda_ref_5f9d(func, __args, __args_3, __args_4);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Tagged_HeapObject_ref_Comp_480f5(
        p0: *const __policy_storage,
        p1: *mut Tagged_HeapObject,
        p2: *mut CompressedObjectSlot,
        p3: *mut Tagged_HeapObject,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Tagged_HeapObject_ref_Comp_06f12(p0, *p1, *p2, *p3)
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Tagged_HeapObject_ref_Comp_b5ad4(
        p0: *const __policy_storage,
        p1: *mut Tagged_HeapObject,
        p2: *mut CompressedObjectSlot,
        p3: *mut Tagged_HeapObject,
    ) {
        Self::__call_func_Tagged_HeapObject_ref(p0, *p1, *p2, *p3)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_d558d(
        this: *mut Self,
        __f: *mut FinalizationRegistryCleanupTask_RunInternal_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const FinalizationRegistryCleanupTask_RunInternal_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Tagged_HeapObject_ref_Comp_acdf5);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut FinalizationRegistryCleanupTask_RunInternal_Lambda;
        } else {
            *(*this).__buf_.__large() =
                rt::operator_new(size_of::<FinalizationRegistryCleanupTask_RunInternal_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_10e8b(
        this: *mut Self,
        __f: *mut MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3301,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3301>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Tagged_HeapObject_ref_Comp_d0c85);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3301;
        } else {
            *(*this).__buf_.__large() =
                rt::operator_new(size_of::<MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3301>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_37030(
        this: *mut Self,
        __f: *mut MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3372,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3372>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Tagged_HeapObject_ref_Comp_cb61f);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3372;
        } else {
            *(*this).__buf_.__large() =
                rt::operator_new(size_of::<MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3372>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_2b88d(
        this: *mut Self,
        __f: *mut MarkCompactCollector_FlushSFI_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MarkCompactCollector_FlushSFI_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Tagged_HeapObject_ref_Comp_37f15);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut MarkCompactCollector_FlushSFI_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<MarkCompactCollector_FlushSFI_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_dc4f4(
        this: *mut Self,
        __f: *mut MarkCompactCollector_ClearFlushedJsFunctions_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MarkCompactCollector_ClearFlushedJsFunctions_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Tagged_HeapObject_ref_Comp_16758);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut MarkCompactCollector_ClearFlushedJsFunctions_Lambda;
        } else {
            *(*this).__buf_.__large() =
                rt::operator_new(size_of::<MarkCompactCollector_ClearFlushedJsFunctions_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_8b47a(
        this: *mut Self,
        __f: *mut MarkCompactCollector_ProcessJSWeakRefs_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const MarkCompactCollector_ProcessJSWeakRefs_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Tagged_HeapObject_ref_Comp_75540);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut MarkCompactCollector_ProcessJSWeakRefs_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<MarkCompactCollector_ProcessJSWeakRefs_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_baa79(
        this: *mut Self,
        __f: *mut ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Tagged_HeapObject_ref_Comp_480f5);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222>())
                    as *mut ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_e5154(this: *mut Self, __f: *mut SharedFunctionInfo_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const SharedFunctionInfo_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Tagged_HeapObject_ref_Comp_b5ad4);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut SharedFunctionInfo_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<SharedFunctionInfo_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_cfcaf(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_9b4d7(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_9687a {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_VariableMode_Handle_String_68755(
        __buf: *const __policy_storage,
        __args: VariableMode,
        __args_3: Handle<String_>,
        __args_4: Handle<Object>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GetPrivateMembers_Lambda_314;
        __invoke_r_void_Lambda_ref_0e9e(func, __args, __args_3, __args_4);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_VariableMode_Handle_String_4427b(
        p0: *const __policy_storage,
        p1: VariableMode,
        p2: *mut Handle<String_>,
        p3: *mut Handle<Object>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_VariableMode_Handle_String_68755(p0, p1, *p2, *p3)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_VariableMode_Handle_String_237f9(
        __buf: *const __policy_storage,
        __args: VariableMode,
        __args_3: Handle<String_>,
        __args_4: Handle<Object>,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut GetPrivateMembers_Lambda_359;
        __invoke_r_void_Lambda_ref_3098(func, __args, __args_3, __args_4);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_VariableMode_Handle_String_eb611(
        p0: *const __policy_storage,
        p1: VariableMode,
        p2: *mut Handle<String_>,
        p3: *mut Handle<Object>,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_VariableMode_Handle_String_237f9(p0, p1, *p2, *p3)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_fd151(
        this: *mut Self,
        __f: *mut GetPrivateMembers_Lambda_314,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const GetPrivateMembers_Lambda_314>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_VariableMode_Handle_String_4427b);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut GetPrivateMembers_Lambda_314, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<GetPrivateMembers_Lambda_314>()) as *mut GetPrivateMembers_Lambda_314,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b766b(
        this: *mut Self,
        __f: *mut GetPrivateMembers_Lambda_359,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const GetPrivateMembers_Lambda_359>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_VariableMode_Handle_String_eb611);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut GetPrivateMembers_Lambda_359, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<GetPrivateMembers_Lambda_359>()) as *mut GetPrivateMembers_Lambda_359,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_d000d(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut LiveRange)> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_LiveRange_ptr_450_c9262(
        __buf: *const __policy_storage,
        __args: *mut LiveRange,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3439;
        __Cr___invoke_r_void_Lambda_ref_LiveRange_ptr_Lambda_ref_LiveRange_ptr_ref_355_42725(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_LiveRange_ptr_450_cee81(
        __buf: *const __policy_storage,
        __args: *mut LiveRange,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3452;
        __Cr___invoke_r_void_Lambda_ref_LiveRange_ptr_Lambda_ref_LiveRange_ptr_ref_355_3c62d(func, __args);
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_ac428(
        this: *mut Self,
        __f: *mut LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3439,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3439>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_LiveRange_ptr_450_c9262);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3439,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3439>())
                    as *mut LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3439,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_4b08b(
        this: *mut Self,
        __f: *mut LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3452,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3452>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_LiveRange_ptr_450_cee81);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3452,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3452>())
                    as *mut LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3452,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_2bd96(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut Node)> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_79b7c(
        __buf: *const __policy_storage,
        __args: *mut Node,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut JSCallReducerAssembler_ctor_Lambda;
        __Cr___invoke_r_void_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_0d62a(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_e1d35(
        __buf: *const __policy_storage,
        __args: *mut Node,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4063;
        __Cr___invoke_r_void_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_58885(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_d4d88(
        __buf: *const __policy_storage,
        __args: *mut Node,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4085;
        __Cr___invoke_r_void_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_fed6e(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_47d29(
        __buf: *const __policy_storage,
        __args: *mut Node,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4169;
        __Cr___invoke_r_void_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_6953c(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_5a058(
        __buf: *const __policy_storage,
        __args: *mut Node,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4336;
        __Cr___invoke_r_void_Lambda_ref_Node_ptr_Lambda_ref_Node_ptr_ref_355_9e99a(func, __args);
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_2f8f5(
        this: *mut Self,
        __f: *mut JSCallReducerAssembler_ctor_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const JSCallReducerAssembler_ctor_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_79b7c);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut JSCallReducerAssembler_ctor_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<JSCallReducerAssembler_ctor_Lambda>())
                    as *mut JSCallReducerAssembler_ctor_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_260f2(
        this: *mut Self,
        __f: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4063,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<
            *const JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4063,
        >(__f)
        {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_e1d35);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4063, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(rt::operator_new(size_of::<JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4063>()) as *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4063, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_a6136(
        this: *mut Self,
        __f: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4085,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<
            *const JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4085,
        >(__f)
        {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_d4d88);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4085, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(rt::operator_new(size_of::<JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4085>()) as *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4085, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_9986c(
        this: *mut Self,
        __f: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4169,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<
            *const JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4169,
        >(__f)
        {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_47d29);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4169, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(rt::operator_new(size_of::<JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4169>()) as *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4169, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_94e32(
        this: *mut Self,
        __f: *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4336,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<
            *const JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4336,
        >(__f)
        {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_5a058);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4336, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(rt::operator_new(size_of::<JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4336>()) as *mut JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4336, *__f) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_77b94(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_ebd66(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_02537 {
    #[inline]
    pub unsafe fn __call_func_Lambda___policy_storage_ptr_Node_ptr_Reduction_ptr_450(
        __buf: *const __policy_storage,
        __args: *mut Node,
        __args_3: *mut EffectGraphReducer_Reduction,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut EscapeAnalysis_ctor_Lambda;
        __invoke_r_void_Lambda_ref_00ab(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_21139(this: *mut Self, __f: *mut EscapeAnalysis_ctor_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const EscapeAnalysis_ctor_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__call_func_Lambda___policy_storage_ptr_Node_ptr_Reduction_ptr_450);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut EscapeAnalysis_ctor_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<EscapeAnalysis_ctor_Lambda>()) as *mut EscapeAnalysis_ctor_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_f23f9(__f: *mut Self) -> Self {
        let this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__destroy.is_some() {
            (*__f).__policy_ = __policy::__function___create_empty_0c0a7();
            (*__f).__func_ = None;
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_b85ce(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_9ed30 {
    #[inline]
    pub unsafe fn __call_func_Lambda___policy_storage_ptr_OpIndex_ref_Type_ref_450(
        __buf: *const __policy_storage,
        __args: OpIndex,
        __args_3: *const Type,
    ) {
        let func = *(*__buf).__large() as *mut TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_415;
        __invoke_r_void_Lambda_ref_OpIndex_Type_ref(func, __args, __args_3);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_OpIndex_ref_Type_ref_450_6841c(
        p0: *const __policy_storage,
        p1: *mut OpIndex,
        p2: *const Type,
    ) {
        Self::__call_func_Lambda___policy_storage_ptr_OpIndex_ref_Type_ref_450(p0, *p1, p2)
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_OpIndex_ref_Type_ref_450_86913(
        p0: *const __policy_storage,
        p1: *mut OpIndex,
        p2: *const Type,
    ) {
        Self::__call_func_OpIndex_ref::<AssemblerOpInterface<ReducerBase<GraphEmitter_f757>>>(p0, *p1, p2)
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_OpIndex_ref_Type_ref_450_07020(
        p0: *const __policy_storage,
        p1: *mut OpIndex,
        p2: *const Type,
    ) {
        Self::__call_func_OpIndex_ref::<EmitProjectionReducer_511d>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_3fe87(
        this: *mut Self,
        __f: *mut TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_415,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_415>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_OpIndex_ref_Type_ref_450_6841c);
        (*this).__policy_ = __policy::__function___create_Lambda_367_b3d5f();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_415,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_415>())
                    as *mut TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_415,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_19016(
        this: *mut Self,
        __f: *mut TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_246,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_246>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_OpIndex_ref_Type_ref_450_86913);
        (*this).__policy_ = __policy::__function___create_Lambda_367_cc924();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_246,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_246>())
                    as *mut TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_246,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_39713(
        this: *mut Self,
        __f: *mut TypeInferenceReducer_RefineTypesAfterBranch_Lambda_246<EmitProjectionReducer_511d>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const TypeInferenceReducer_RefineTypesAfterBranch_Lambda_246<EmitProjectionReducer_511d>>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_OpIndex_ref_Type_ref_450_07020);
        (*this).__policy_ = __policy::__function___create_Lambda_367_e9e3b();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut TypeInferenceReducer_RefineTypesAfterBranch_Lambda_246<EmitProjectionReducer_511d>,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<
                    TypeInferenceReducer_RefineTypesAfterBranch_Lambda_246<EmitProjectionReducer_511d>,
                >())
                    as *mut TypeInferenceReducer_RefineTypesAfterBranch_Lambda_246<EmitProjectionReducer_511d>,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_2017d(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_d02df(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_5e0b1 {
    #[inline]
    pub unsafe fn __call_func_Lambda_Bytecode(
        __buf: *const __policy_storage,
        __args: Bytecode,
        __args_3: OperandScale,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Interpreter_Initialize_Lambda;
        __invoke_r_void_Lambda_ref_e61f(func, __args, __args_3);
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_2d8d0(
        this: *mut Self,
        __f: *mut Interpreter_Initialize_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const Interpreter_Initialize_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__call_func_Lambda_Bytecode);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Interpreter_Initialize_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Interpreter_Initialize_Lambda>()) as *mut Interpreter_Initialize_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_efbe3(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut InspectedContext)> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_InspectedContext_ptr_450_bb447(
        __buf: *const __policy_storage,
        __args: *mut InspectedContext,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut V8InspectorSessionImpl_discardInjectedScripts_Lambda;
        __invoke_r_void_Lambda_ref_ac54(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_InspectedContext_ptr_450_8efc1(
        __buf: *const __policy_storage,
        __args: *mut InspectedContext,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut V8InspectorSessionImpl_releaseObjectGroup_Lambda;
        __invoke_r_void_Lambda_ref_a2ef(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_InspectedContext_ptr_450_1c910(
        __buf: *const __policy_storage,
        __args: *mut InspectedContext,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut V8InspectorSessionImpl_setCustomObjectFormatterEnabled_Lambda;
        __invoke_r_void_Lambda_ref_4c57(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_InspectedContext_ptr_450_9a3de(
        __buf: *const __policy_storage,
        __args: *mut InspectedContext,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut V8InspectorSessionImpl_reportAllContexts_Lambda;
        __invoke_r_void_Lambda_ref_3570(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_InspectedContext_ptr_450_babf8(
        __buf: *const __policy_storage,
        __args: *mut InspectedContext,
    ) {
        let func = *(*__buf).__large() as *mut V8RuntimeAgentImpl_addBinding_Lambda;
        __invoke_r_void_Lambda_ref_2cc9(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_InspectedContext_ptr_450_b83ec(
        __buf: *const __policy_storage,
        __args: *mut InspectedContext,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut V8RuntimeAgentImpl_restore_Lambda;
        __invoke_r_void_Lambda_ref_dcdc(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_InspectedContext_ptr_450_2a0ce(
        __buf: *const __policy_storage,
        __args: *mut InspectedContext,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut V8RuntimeAgentImpl_reset_Lambda;
        __invoke_r_void_Lambda_ref_996c(func, __args);
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_496aa(
        this: *mut Self,
        __f: *mut V8InspectorSessionImpl_discardInjectedScripts_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8InspectorSessionImpl_discardInjectedScripts_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectedContext_ptr_450_bb447);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut V8InspectorSessionImpl_discardInjectedScripts_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<V8InspectorSessionImpl_discardInjectedScripts_Lambda>())
                    as *mut V8InspectorSessionImpl_discardInjectedScripts_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_4716e(
        this: *mut Self,
        __f: *mut V8InspectorSessionImpl_releaseObjectGroup_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8InspectorSessionImpl_releaseObjectGroup_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectedContext_ptr_450_8efc1);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut V8InspectorSessionImpl_releaseObjectGroup_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<V8InspectorSessionImpl_releaseObjectGroup_Lambda>())
                    as *mut V8InspectorSessionImpl_releaseObjectGroup_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_82a68(
        this: *mut Self,
        __f: *mut V8InspectorSessionImpl_setCustomObjectFormatterEnabled_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8InspectorSessionImpl_setCustomObjectFormatterEnabled_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectedContext_ptr_450_1c910);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut V8InspectorSessionImpl_setCustomObjectFormatterEnabled_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<V8InspectorSessionImpl_setCustomObjectFormatterEnabled_Lambda>())
                    as *mut V8InspectorSessionImpl_setCustomObjectFormatterEnabled_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_ea0ca(
        this: *mut Self,
        __f: *mut V8InspectorSessionImpl_reportAllContexts_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8InspectorSessionImpl_reportAllContexts_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectedContext_ptr_450_9a3de);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut V8InspectorSessionImpl_reportAllContexts_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<V8InspectorSessionImpl_reportAllContexts_Lambda>())
                    as *mut V8InspectorSessionImpl_reportAllContexts_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_accaf(
        this: *mut Self,
        __f: *mut V8RuntimeAgentImpl_addBinding_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8RuntimeAgentImpl_addBinding_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectedContext_ptr_450_babf8);
        (*this).__policy_ = __policy::__function___create_Lambda_367_f224f();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut V8RuntimeAgentImpl_addBinding_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<V8RuntimeAgentImpl_addBinding_Lambda>())
                    as *mut V8RuntimeAgentImpl_addBinding_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_f0b02(
        this: *mut Self,
        __f: *mut V8RuntimeAgentImpl_restore_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8RuntimeAgentImpl_restore_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectedContext_ptr_450_b83ec);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut V8RuntimeAgentImpl_restore_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<V8RuntimeAgentImpl_restore_Lambda>())
                    as *mut V8RuntimeAgentImpl_restore_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_56c70(
        this: *mut Self,
        __f: *mut V8RuntimeAgentImpl_reset_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8RuntimeAgentImpl_reset_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_InspectedContext_ptr_450_2a0ce);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut V8RuntimeAgentImpl_reset_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<V8RuntimeAgentImpl_reset_Lambda>()) as *mut V8RuntimeAgentImpl_reset_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_d4f02(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_03357(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut V8ConsoleMessageStorage_addMessage_Lambda;
        __invoke_r_void_Lambda_ref_bc24(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_3d340(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut V8ConsoleMessageStorage_clear_Lambda;
        __invoke_r_void_Lambda_ref_0b86(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_c8ea4(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut V8Console_Profile_Lambda;
        __invoke_r_void_Lambda_ref_774c(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_4d90c(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut V8Console_ProfileEnd_Lambda;
        __invoke_r_void_Lambda_ref_d7f0(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_28e3a(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut V8Debugger_disable_Lambda;
        __invoke_r_void_Lambda_ref_c0b8(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_f3e42(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut V8Debugger_captureStackTrace_Lambda;
        __invoke_r_void_Lambda_ref_e706(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_77231(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut V8Debugger_quitMessageLoopIfAgentsFinishedInstrumentation_Lambda;
        __invoke_r_void_Lambda_ref_2b62(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_76285(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut V8Debugger_handleProgramBreak_Lambda_528;
        __invoke_r_void_Lambda_ref_cfe9(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_eb3ce(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func = *(*__buf).__large() as *mut V8Debugger_handleProgramBreak_Lambda_552;
        __invoke_r_void_Lambda_ref_5751(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_f2aad(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut V8Debugger_handleProgramBreak_Lambda_564;
        __invoke_r_void_Lambda_ref_534d(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_1af70(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut V8Debugger_handleProgramBreak_Lambda_574;
        __invoke_r_void_Lambda_ref_a08d(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_ea887(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func = *(*__buf).__large() as *mut V8Debugger_ScriptCompiled_Lambda;
        __invoke_r_void_Lambda_ref_4826(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_e05be(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut V8Debugger_BreakOnInstrumentation_Lambda_670;
        __invoke_r_void_Lambda_ref_7e11(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_42073(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut V8Debugger_BreakOnInstrumentation_Lambda_680;
        __invoke_r_void_Lambda_ref_2fc1(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_2611d(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut V8Debugger_BreakOnInstrumentation_Lambda_699;
        __invoke_r_void_Lambda_ref_d470(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_0444a(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func = *(*__buf).__large() as *mut V8Debugger_IsFunctionBlackboxed_Lambda;
        __invoke_r_void_Lambda_ref_503a(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_f21b6(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func = *(*__buf).__large() as *mut V8Debugger_ShouldBeSkipped_Lambda;
        __invoke_r_void_Lambda_ref_96de(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_3ea70(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func = *(*__buf).__large() as *mut V8Debugger_ShouldEnterFunction_Lambda;
        __invoke_r_void_Lambda_ref_eb06(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_f6a9c(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func = *(*__buf).__large() as *mut V8InspectorImpl_contextCreated_Lambda;
        __invoke_r_void_Lambda_ref_c04d(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_a4b19(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut V8InspectorImpl_contextCollected_Lambda;
        __invoke_r_void_Lambda_ref_8abb(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_c9506(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut V8InspectorImpl_resetContextGroup_Lambda;
        __invoke_r_void_Lambda_ref_8193(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_ae0db(
        __buf: *const __policy_storage,
        __args: *mut V8InspectorSessionImpl,
    ) {
        let func = *(*__buf).__large() as *mut V8RuntimeAgentImpl_bindingCallback_Lambda;
        __invoke_r_void_Lambda_ref_fed9(func, __args);
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_579a0(
        this: *mut Self,
        __f: *mut V8ConsoleMessageStorage_addMessage_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8ConsoleMessageStorage_addMessage_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_03357);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut V8ConsoleMessageStorage_addMessage_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<V8ConsoleMessageStorage_addMessage_Lambda>())
                    as *mut V8ConsoleMessageStorage_addMessage_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_1312e(
        this: *mut Self,
        __f: *mut V8ConsoleMessageStorage_clear_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8ConsoleMessageStorage_clear_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_3d340);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut V8ConsoleMessageStorage_clear_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<V8ConsoleMessageStorage_clear_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_89bae(this: *mut Self, __f: *mut V8Console_Profile_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8Console_Profile_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_c8ea4);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut V8Console_Profile_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<V8Console_Profile_Lambda>()) as *mut V8Console_Profile_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_d1201(
        this: *mut Self,
        __f: *mut V8Console_ProfileEnd_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8Console_ProfileEnd_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_4d90c);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut V8Console_ProfileEnd_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<V8Console_ProfileEnd_Lambda>()) as *mut V8Console_ProfileEnd_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_3f6b9(this: *mut Self, __f: *mut V8Debugger_disable_Lambda) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8Debugger_disable_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_28e3a);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut V8Debugger_disable_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<V8Debugger_disable_Lambda>()) as *mut V8Debugger_disable_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_f2550(
        this: *mut Self,
        __f: *mut V8Debugger_captureStackTrace_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8Debugger_captureStackTrace_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_f3e42);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut V8Debugger_captureStackTrace_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<V8Debugger_captureStackTrace_Lambda>())
                    as *mut V8Debugger_captureStackTrace_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_5a4cb(
        this: *mut Self,
        __f: *mut V8Debugger_quitMessageLoopIfAgentsFinishedInstrumentation_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8Debugger_quitMessageLoopIfAgentsFinishedInstrumentation_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_77231);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut V8Debugger_quitMessageLoopIfAgentsFinishedInstrumentation_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<V8Debugger_quitMessageLoopIfAgentsFinishedInstrumentation_Lambda>())
                    as *mut V8Debugger_quitMessageLoopIfAgentsFinishedInstrumentation_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_1b1b7(
        this: *mut Self,
        __f: *mut V8Debugger_handleProgramBreak_Lambda_528,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8Debugger_handleProgramBreak_Lambda_528>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_76285);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut V8Debugger_handleProgramBreak_Lambda_528, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<V8Debugger_handleProgramBreak_Lambda_528>())
                    as *mut V8Debugger_handleProgramBreak_Lambda_528,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_93ef8(
        this: *mut Self,
        __f: *mut V8Debugger_handleProgramBreak_Lambda_552,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8Debugger_handleProgramBreak_Lambda_552>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_eb3ce);
        (*this).__policy_ = __policy::__function___create_Lambda_367_d6308();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut V8Debugger_handleProgramBreak_Lambda_552, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<V8Debugger_handleProgramBreak_Lambda_552>())
                    as *mut V8Debugger_handleProgramBreak_Lambda_552,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_736d9(
        this: *mut Self,
        __f: *mut V8Debugger_handleProgramBreak_Lambda_564,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8Debugger_handleProgramBreak_Lambda_564>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_f2aad);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut V8Debugger_handleProgramBreak_Lambda_564;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<V8Debugger_handleProgramBreak_Lambda_564>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_fbe7f(
        this: *mut Self,
        __f: *mut V8Debugger_handleProgramBreak_Lambda_574,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8Debugger_handleProgramBreak_Lambda_574>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_1af70);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut V8Debugger_handleProgramBreak_Lambda_574;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<V8Debugger_handleProgramBreak_Lambda_574>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_a357a(
        this: *mut Self,
        __f: *mut V8Debugger_ScriptCompiled_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8Debugger_ScriptCompiled_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_ea887);
        (*this).__policy_ = __policy::__function___create_Lambda_367_8846f();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut V8Debugger_ScriptCompiled_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<V8Debugger_ScriptCompiled_Lambda>())
                    as *mut V8Debugger_ScriptCompiled_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_e003f(
        this: *mut Self,
        __f: *mut V8Debugger_BreakOnInstrumentation_Lambda_670,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8Debugger_BreakOnInstrumentation_Lambda_670>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_e05be);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut V8Debugger_BreakOnInstrumentation_Lambda_670, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<V8Debugger_BreakOnInstrumentation_Lambda_670>())
                    as *mut V8Debugger_BreakOnInstrumentation_Lambda_670,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_98379(
        this: *mut Self,
        __f: *mut V8Debugger_BreakOnInstrumentation_Lambda_680,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8Debugger_BreakOnInstrumentation_Lambda_680>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_42073);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut V8Debugger_BreakOnInstrumentation_Lambda_680, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<V8Debugger_BreakOnInstrumentation_Lambda_680>())
                    as *mut V8Debugger_BreakOnInstrumentation_Lambda_680,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b9f85(
        this: *mut Self,
        __f: *mut V8Debugger_BreakOnInstrumentation_Lambda_699,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8Debugger_BreakOnInstrumentation_Lambda_699>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_2611d);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut V8Debugger_BreakOnInstrumentation_Lambda_699, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<V8Debugger_BreakOnInstrumentation_Lambda_699>())
                    as *mut V8Debugger_BreakOnInstrumentation_Lambda_699,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_3d0da(
        this: *mut Self,
        __f: *mut V8Debugger_IsFunctionBlackboxed_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8Debugger_IsFunctionBlackboxed_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_0444a);
        (*this).__policy_ = __policy::__function___create_Lambda_367_58fbc();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut V8Debugger_IsFunctionBlackboxed_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<V8Debugger_IsFunctionBlackboxed_Lambda>())
                    as *mut V8Debugger_IsFunctionBlackboxed_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_25b34(
        this: *mut Self,
        __f: *mut V8Debugger_ShouldBeSkipped_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8Debugger_ShouldBeSkipped_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_f21b6);
        (*this).__policy_ = __policy::__function___create_Lambda_367_b8805();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut V8Debugger_ShouldBeSkipped_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<V8Debugger_ShouldBeSkipped_Lambda>())
                    as *mut V8Debugger_ShouldBeSkipped_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_ab6b4(
        this: *mut Self,
        __f: *mut V8Debugger_ShouldEnterFunction_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8Debugger_ShouldEnterFunction_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_3ea70);
        (*this).__policy_ = __policy::__function___create_Lambda_367_ede99();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut V8Debugger_ShouldEnterFunction_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<V8Debugger_ShouldEnterFunction_Lambda>())
                    as *mut V8Debugger_ShouldEnterFunction_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_9abda(
        this: *mut Self,
        __f: *mut V8InspectorImpl_contextCreated_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8InspectorImpl_contextCreated_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_f6a9c);
        (*this).__policy_ = __policy::__function___create_Lambda_367_e56f7();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut V8InspectorImpl_contextCreated_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<V8InspectorImpl_contextCreated_Lambda>())
                    as *mut V8InspectorImpl_contextCreated_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_e22c4(
        this: *mut Self,
        __f: *mut V8InspectorImpl_contextCollected_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8InspectorImpl_contextCollected_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_a4b19);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut V8InspectorImpl_contextCollected_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<V8InspectorImpl_contextCollected_Lambda>())
                    as *mut V8InspectorImpl_contextCollected_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_569a7(
        this: *mut Self,
        __f: *mut V8InspectorImpl_resetContextGroup_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8InspectorImpl_resetContextGroup_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_c9506);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut V8InspectorImpl_resetContextGroup_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<V8InspectorImpl_resetContextGroup_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_cf8d2(
        this: *mut Self,
        __f: *mut V8RuntimeAgentImpl_bindingCallback_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const V8RuntimeAgentImpl_bindingCallback_Lambda>(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_V8InspectorSessionImpl_ptr_ae0db);
        (*this).__policy_ = __policy::__function___create_Lambda_367_cc747();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<false>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut V8RuntimeAgentImpl_bindingCallback_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<V8RuntimeAgentImpl_bindingCallback_Lambda>())
                    as *mut V8RuntimeAgentImpl_bindingCallback_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_6ef64(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_adad2 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_usize_450_25b59(
        __buf: *const __policy_storage,
        __args: usize,
    ) -> *mut rt::c_void {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut BackingStore_Allocate_Lambda;
        __invoke_r_void_ptr_Lambda_ref_usize(func, __args)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_0243b(
        this: *mut Self,
        __f: *mut BackingStore_Allocate_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const BackingStore_Allocate_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_usize_450_25b59);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut BackingStore_Allocate_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<BackingStore_Allocate_Lambda>()) as *mut BackingStore_Allocate_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_3ab07(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut CompiledWasmModule)> {
    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_86d8e(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_aa989(__f: *mut Self) -> Self {
        let this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__destroy.is_some() {
            (*__f).__policy_ = __policy::__function___create_empty_0c0a7();
            (*__f).__func_ = None;
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_e02cb(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_c08a7 {
    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_76e4e(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_8e7d0(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)> {
    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_127a0(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_083f3(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_3882b {
    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_be4a2(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_1b521(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage) -> bool> {
    #[inline]
    pub unsafe fn __function_dtor_095ed(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl rt::Destroy for __Cr_function_7c2b3<bool> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_7c2b3<bool>) { __Cr_function_7c2b3::<bool>::__Cr_dtor_4fd86(this) }
}

impl rt::Destroy for __Cr_function_8eaa9<*const i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_8eaa9<*const i8>) {
        <__Cr_function_8eaa9<*const i8>>::__Cr_dtor_04ef6(this)
    }
}

impl rt::Destroy for __Cr_function_fn_6139c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_6139c) { __Cr_function_fn_6139c::__Cr_dtor_3fb29(this) }
}

impl rt::Destroy for __Cr_function_fn_a6b8c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_a6b8c) { __Cr_function_fn_a6b8c::__Cr_dtor_ddd5a(this) }
}

impl rt::Destroy for __Cr_function_8eaa9<InstanceType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_8eaa9<InstanceType>) {
        <__Cr_function_8eaa9<InstanceType>>::__Cr_dtor_30049(this)
    }
}

impl rt::Destroy for __Cr_function_8eaa9<IsStaticFlag> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_8eaa9<IsStaticFlag>) {
        <__Cr_function_8eaa9<IsStaticFlag>>::__Cr_dtor_0d472(this)
    }
}

impl rt::Destroy for __Cr_function_8eaa9<*mut Tagged_HeapObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_8eaa9<*mut Tagged_HeapObject>) {
        <__Cr_function_8eaa9<*mut Tagged_HeapObject>>::__Cr_dtor_8fbac(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_0a5e4 {
    pub __f_: __function___policy_func_fn_9704c,
}

impl rt::Destroy for __Cr_function_fn_0a5e4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_0a5e4) { __Cr_function_fn_0a5e4::dtor(this) }
}

impl rt::Destroy for __Cr_function_8eaa9<*mut TopLevelLiveRange> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_8eaa9<*mut TopLevelLiveRange>) {
        <__Cr_function_8eaa9<*mut TopLevelLiveRange>>::__Cr_dtor_f0d19(this)
    }
}

impl rt::Destroy for __Cr_function_fn_1fac5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_1fac5) { __Cr_function_fn_1fac5::__Cr_dtor_14a8e(this) }
}

impl rt::Destroy for __Cr_function_fn_8287d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_8287d) { __Cr_function_fn_8287d::__Cr_dtor_fc267(this) }
}

impl rt::Destroy for __Cr_function_8eaa9<i32, i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_8eaa9<i32, i32>) {
        __Cr_function_8eaa9::<i32, i32>::__Cr_dtor_a2574(this)
    }
}

impl rt::Destroy for __Cr_function_8eaa9<isize, isize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_8eaa9<isize, isize>) {
        __Cr_function_8eaa9::<isize, isize>::__Cr_dtor_7da12(this)
    }
}

impl rt::Destroy for __Cr_function_fn_2cd9a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_2cd9a) { __Cr_function_fn_2cd9a::__Cr_dtor_37761(this) }
}

impl rt::Destroy for __Cr_function_fn_0a004 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_0a004) { __Cr_function_fn_0a004::__Cr_dtor_9c325(this) }
}

impl rt::Destroy for __Cr_function_fn_2711a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_2711a) { __Cr_function_fn_2711a::__Cr_dtor_d655e(this) }
}

impl rt::Destroy for __Cr_function_fn_775db {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_775db) { __Cr_function_fn_775db::__Cr_dtor_570cf(this) }
}

impl rt::Destroy for __Cr_function_fn_6c840 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_6c840) { __Cr_function_fn_6c840::__Cr_dtor_cdb9f(this) }
}

impl rt::Destroy for __Cr_function_fn_56624 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_56624) { __Cr_function_fn_56624::__Cr_dtor_14324(this) }
}

impl rt::Destroy for __Cr_function_fn_beb4f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_beb4f) { __Cr_function_fn_beb4f::__Cr_dtor_95103(this) }
}

impl rt::Destroy for __Cr_function_fn_edfd8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_edfd8) { __Cr_function_fn_edfd8::__Cr_dtor_58b98(this) }
}

impl rt::Destroy for __Cr_function_fn_a0937 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_a0937) { __Cr_function_fn_a0937::__Cr_dtor_4d042(this) }
}

impl rt::Destroy for __Cr_function_fn_d9d6f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_d9d6f) { __Cr_function_fn_d9d6f::__Cr_dtor_31512(this) }
}

impl rt::Destroy for __Cr_function_fn_d40d8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_d40d8) { __Cr_function_fn_d40d8::__Cr_dtor_95b28(this) }
}

impl rt::Destroy for __Cr_function_fn_a7b04 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_a7b04) { __Cr_function_fn_a7b04::__Cr_dtor_6fead(this) }
}

impl rt::Destroy for __Cr_function_fn_86e41 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_86e41) { __Cr_function_fn_86e41::__Cr_dtor_25b1a(this) }
}

impl rt::Destroy for __Cr_function_fn_b016a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_b016a) { __Cr_function_fn_b016a::__Cr_dtor_1dc94(this) }
}

impl rt::Destroy for __Cr_function_fn_c0bde {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_c0bde) { __Cr_function_fn_c0bde::__Cr_dtor_daa89(this) }
}

impl rt::Destroy for __Cr_function_7c2b3<usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_7c2b3<usize>) { __Cr_function_7c2b3::<usize>::__Cr_dtor_e8b6e(this) }
}

impl rt::Destroy for __Cr_function_8eaa9<usize, usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_8eaa9<usize, usize>) {
        __Cr_function_8eaa9::<usize, usize>::__Cr_dtor_85df4(this)
    }
}

impl rt::Destroy for __Cr_function_8eaa9<*mut Float32, Float32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_8eaa9<*mut Float32, Float32>) {
        __Cr_function_8eaa9::<*mut Float32, Float32>::__Cr_dtor_9f221(this)
    }
}

impl rt::Destroy for __Cr_function_8eaa9<*mut Float64, Float64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_8eaa9<*mut Float64, Float64>) {
        __Cr_function_8eaa9::<*mut Float64, Float64>::__Cr_dtor_98045(this)
    }
}

impl rt::Destroy for __Cr_function_7c2b3<Handle<Object>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_7c2b3<Handle<Object>>) {
        __Cr_function_7c2b3::<Handle<Object>>::__Cr_dtor_c0f6b(this)
    }
}

impl rt::Destroy for __Cr_function_fn_8e027 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_8e027) { __Cr_function_fn_8e027::__Cr_dtor_162b0(this) }
}

impl rt::Destroy for __Cr_function_fn_f0760 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_f0760) { __Cr_function_fn_f0760::__Cr_dtor_c442e(this) }
}

impl rt::Destroy for __Cr_function_fn_c0c0a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_c0c0a) { __Cr_function_fn_c0c0a::__Cr_dtor_ae537(this) }
}

impl rt::Destroy for __Cr_function_7c2b3<TNode<Boolean>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_7c2b3<TNode<Boolean>>) {
        __Cr_function_7c2b3::<TNode<Boolean>>::__Cr_dtor_1fddf(this)
    }
}

impl rt::Destroy for __Cr_function_fn_a4b11 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_a4b11) { __Cr_function_fn_a4b11::__Cr_dtor_6c112(this) }
}

impl rt::Destroy for __Cr_function_7c2b3<TNode<Object>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_7c2b3<TNode<Object>>) {
        __Cr_function_7c2b3::<TNode<Object>>::__Cr_dtor_25504(this)
    }
}

impl rt::Destroy for __Cr_function_7c2b3<TNode<String_>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_7c2b3<TNode<String_>>) {
        __Cr_function_7c2b3::<TNode<String_>>::__Cr_dtor_4a773(this)
    }
}

impl rt::Destroy for __Cr_function_7c2b3<TNode<UintPtrT>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_7c2b3<TNode<UintPtrT>>) {
        __Cr_function_7c2b3::<TNode<UintPtrT>>::__Cr_dtor_c958f(this)
    }
}

impl rt::Destroy for __Cr_function_7c2b3<TNode_Number> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_7c2b3<TNode_Number>) {
        __Cr_function_7c2b3::<TNode_Number>::__Cr_dtor_18b90(this)
    }
}

impl rt::Destroy for __Cr_function_8eaa9<*mut TNode_Number, TNode_Number> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_8eaa9<*mut TNode_Number, TNode_Number>) {
        __Cr_function_8eaa9::<*mut TNode_Number, TNode_Number>::__Cr_dtor_ef514(this)
    }
}

impl rt::Destroy for __Cr_function_7c2b3<TNode<Word32T>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_7c2b3<TNode<Word32T>>) {
        __Cr_function_7c2b3::<TNode<Word32T>>::__Cr_dtor_51add(this)
    }
}

impl rt::Destroy for __Cr_function_8eaa9<i32, Tagged_Smi> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_8eaa9<i32, Tagged_Smi>) {
        __Cr_function_8eaa9::<i32, Tagged_Smi>::__Cr_dtor_5869a(this)
    }
}

impl rt::Destroy for __Cr_function_8eaa9<*mut Zone, *mut CallDescriptor> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_8eaa9<*mut Zone, *mut CallDescriptor>) {
        __Cr_function_8eaa9::<*mut Zone, *mut CallDescriptor>::__Cr_dtor_a0b5a(this)
    }
}

impl rt::Destroy for __Cr_function_8eaa9<*mut OpIndex, Type> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_8eaa9<*mut OpIndex, Type>) {
        __Cr_function_8eaa9::<*mut OpIndex, Type>::__Cr_dtor_330ec(this)
    }
}

impl rt::Destroy for __Cr_function_fn_f9fd1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_f9fd1) { __Cr_function_fn_f9fd1::__Cr_dtor_f8b67(this) }
}

impl rt::Destroy for __Cr_function_7c2b3<*mut BasicBlock> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_7c2b3<*mut BasicBlock>) {
        __Cr_function_7c2b3::<*mut BasicBlock>::__Cr_dtor_72f17(this)
    }
}

impl rt::Destroy for __Cr_function_fn_7a52a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_7a52a) { __Cr_function_fn_7a52a::__Cr_dtor_3bcba(this) }
}

impl rt::Destroy for __Cr_function_703b7<*const __policy_storage, f64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_703b7<*const __policy_storage, f64>) {
        __Cr_function_703b7::<*const __policy_storage, f64>::__Cr_dtor_5b2b6(this)
    }
}

impl rt::Destroy for __Cr_function_fn_90cbb {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_90cbb) { __Cr_function_fn_90cbb::__Cr_dtor_1049c(this) }
}

impl rt::Destroy for __Cr_function_703b7<*const __policy_storage, *mut variant_5f3a> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_703b7<*const __policy_storage, *mut variant_5f3a>) {
        __Cr_function_703b7::<*const __policy_storage, *mut variant_5f3a>::__Cr_dtor_63586(this)
    }
}

impl rt::Destroy for __Cr_function_703b7<*const __policy_storage, *mut CompiledWasmModule> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_703b7<*const __policy_storage, *mut CompiledWasmModule>) {
        __Cr_function_703b7::<*const __policy_storage, *mut CompiledWasmModule>::__Cr_dtor_fc0b2(this)
    }
}

impl rt::Destroy for __Cr_function_703b7<*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __Cr_function_703b7<*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface>,
    ) {
        __Cr_function_703b7::<*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface>::__Cr_dtor_76719(this)
    }
}

impl rt::Destroy for __Cr_function_fn_06830 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_06830) { __Cr_function_fn_06830::__Cr_dtor_4a6b9(this) }
}

impl rt::Destroy for __Cr_function_fn_101aa {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_101aa) { __Cr_function_fn_101aa::__Cr_dtor_49a6a(this) }
}

impl rt::Destroy for __Cr_function_fn_1f131 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_1f131) { __Cr_function_fn_1f131::__Cr_dtor_2e379(this) }
}

impl rt::Destroy for __Cr_function_fn_15083 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_15083) { __Cr_function_fn_15083::__Cr_dtor_daf04(this) }
}

impl rt::Destroy for __Cr_function_fn_e5c12 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_e5c12) { __Cr_function_fn_e5c12::__Cr_dtor_b19a9(this) }
}

impl rt::Destroy for __Cr_function_703b7<*const __policy_storage, *mut Isolate_PromiseHandler> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_703b7<*const __policy_storage, *mut Isolate_PromiseHandler>) {
        __Cr_function_703b7::<*const __policy_storage, *mut Isolate_PromiseHandler>::__Cr_dtor_b2697(this)
    }
}

impl rt::Destroy for __Cr_function_fn_be4d5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_be4d5) { __Cr_function_fn_be4d5::__Cr_dtor_32d2c(this) }
}

impl rt::Destroy for __Cr_function_fn_b4b16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_b4b16) { __Cr_function_fn_b4b16::__Cr_dtor_2fc98(this) }
}

impl rt::Destroy for __Cr_function_703b7<*const __policy_storage, *mut TNode_Number> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_703b7<*const __policy_storage, *mut TNode_Number>) {
        __Cr_function_703b7::<*const __policy_storage, *mut TNode_Number>::__Cr_dtor_5be64(this)
    }
}

impl rt::Destroy for __Cr_function_fn_667a0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_667a0) { __Cr_function_fn_667a0::__Cr_dtor_5a4c8(this) }
}

impl rt::Destroy for __Cr_function_fn_667c0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_667c0) { __Cr_function_fn_667c0::__Cr_dtor_a8e58(this) }
}

impl rt::Destroy for __Cr_function_fn_4630d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_4630d) { __Cr_function_fn_4630d::__Cr_dtor_98a00(this) }
}

impl rt::Destroy for __Cr_function_fn_ecf85 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_ecf85) { __Cr_function_fn_ecf85::__Cr_dtor_d209c(this) }
}

impl rt::Destroy for __Cr_function_703b7<*const __policy_storage, *mut CodeAssemblerState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_703b7<*const __policy_storage, *mut CodeAssemblerState>) {
        __Cr_function_703b7::<*const __policy_storage, *mut CodeAssemblerState>::__Cr_dtor_52931(this)
    }
}

impl rt::Destroy for __Cr_function_703b7<*const __policy_storage, *mut LiveRange> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_703b7<*const __policy_storage, *mut LiveRange>) {
        __Cr_function_703b7::<*const __policy_storage, *mut LiveRange>::__Cr_dtor_fe8aa(this)
    }
}

impl rt::Destroy for __Cr_function_fn_d6905 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_d6905) { __Cr_function_fn_d6905::__Cr_dtor_e57b0(this) }
}

impl rt::Destroy for __Cr_function_fn_99a6c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_99a6c) { __Cr_function_fn_99a6c::__Cr_dtor_e91d8(this) }
}

impl rt::Destroy for __Cr_function_fn_a4d7b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_a4d7b) { __Cr_function_fn_a4d7b::__Cr_dtor_78010(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_8ffb0 {
    pub __f_: __function___policy_func_fn_5e0b1,
}

impl rt::Destroy for __Cr_function_fn_8ffb0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_8ffb0) { __Cr_function_fn_8ffb0::dtor(this) }
}

impl rt::Destroy for __Cr_function_703b7<*const __policy_storage, *mut InspectedContext> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_703b7<*const __policy_storage, *mut InspectedContext>) {
        __Cr_function_703b7::<*const __policy_storage, *mut InspectedContext>::__Cr_dtor_617f0(this)
    }
}

impl rt::Destroy for __Cr_function_703b7<*const __policy_storage, *mut V8InspectorSessionImpl> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_703b7<*const __policy_storage, *mut V8InspectorSessionImpl>) {
        __Cr_function_703b7::<*const __policy_storage, *mut V8InspectorSessionImpl>::__Cr_dtor_43fc8(this)
    }
}

impl rt::Destroy for __Cr_function_fn_52fc4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_52fc4) { __Cr_function_fn_52fc4::__Cr_dtor_7c633(this) }
}

impl rt::Destroy for __Cr_function_fn_ab8d8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_ab8d8) { __Cr_function_fn_ab8d8::__Cr_dtor_9b9ec(this) }
}

impl rt::Destroy for __Cr_function_8eaa9<usize, *mut rt::c_void> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_8eaa9<usize, *mut rt::c_void>) {
        __Cr_function_8eaa9::<usize, *mut rt::c_void>::__Cr_dtor_c5e3f(this)
    }
}

impl __Cr_function_8eaa9<i32> {
    /// construct/copy/destroy:
    #[inline]
    pub unsafe fn __Cr_new_31f15() -> Self { Self { __f_: __function___policy_func_fn_c8253::__function_new_92cd6() } }

    #[inline]
    pub unsafe fn __Cr_dtor_d0243(this: *mut Self) {
        __function___policy_func_fn_c8253::__function_dtor_0f64b(&raw mut (*this).__f_);
    }
}

impl __Cr_function_8eaa9<i32, i32> {
    #[inline]
    pub unsafe fn __Cr_new_23823() -> Self { Self { __f_: __function___policy_func_fn_500a3::__function_new_7407d() } }

    #[inline]
    pub unsafe fn __Cr_dtor_a2574(this: *mut Self) {
        __function___policy_func_fn_500a3::__function_dtor_ab652(&raw mut (*this).__f_);
    }
}

impl __Cr_function_8eaa9<isize, isize> {
    #[inline]
    pub unsafe fn __Cr_new_8d262() -> Self { Self { __f_: __function___policy_func_fn_1e86d::__function_new_e5f39() } }

    #[inline]
    pub unsafe fn __Cr_dtor_7da12(this: *mut Self) {
        __function___policy_func_fn_1e86d::__function_dtor_83a32(&raw mut (*this).__f_);
    }
}

impl __Cr_function_703b7<*mut vector_string> {
    #[inline]
    pub unsafe fn __Cr_new_268cf() -> Self {
        Self { __f_: __policy_func::<unsafe fn(*mut vector_string, *const __policy_storage)>::__function_new_64606() }
    }

    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_591e5(p1: *const Self) -> Self {
        Self { __f_: __policy_func::<unsafe fn(*mut vector_string, *const __policy_storage)>::__function_new___policy_func_fn_ref_0ba55(&raw const (*p1).__f_) }
    }

    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_2f61b(p1: *mut Self) -> Self {
        Self { __f_: __policy_func::<unsafe fn(*mut vector_string, *const __policy_storage)>::__function_new___policy_func_fn_ref_5a7a5(&raw mut (*p1).__f_) }
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_mutrtcvoid_397bd(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        __policy_func::<unsafe fn(*mut vector_string, *const __policy_storage)>::__function_op_assign_mutrtcvoid_a724a(
            &raw mut (*this).__f_,
            std::ptr::null_mut::<rt::c_void>(),
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a99a7(this: *mut Self) {
        __policy_func::<unsafe fn(*mut vector_string, *const __policy_storage)>::__function_dtor_ecec4(
            &raw mut (*this).__f_,
        );
    }
}

impl __Cr_function_7c2b3<usize> {
    #[inline]
    pub unsafe fn __Cr_new_61a81() -> Self {
        Self { __f_: __policy_func::<unsafe fn(*const __policy_storage) -> usize>::__function_new_5568c() }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e8b6e(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage) -> usize>::__function_dtor_97faf(&raw mut (*this).__f_);
    }
}

impl __Cr_function_8eaa9<usize, usize> {
    #[inline]
    pub unsafe fn __Cr_new_1d452() -> Self { Self { __f_: __function___policy_func_fn_7f598::__function_new_864c7() } }

    #[inline]
    pub unsafe fn __Cr_dtor_85df4(this: *mut Self) {
        __function___policy_func_fn_7f598::__function_dtor_4fcd5(&raw mut (*this).__f_);
    }
}

impl __Cr_function_8eaa9<*mut Float32, Float32> {
    #[inline]
    pub unsafe fn __Cr_new_a4149() -> Self { Self { __f_: __function___policy_func_fn_04e56::__function_new_01142() } }

    #[inline]
    pub unsafe fn __Cr_dtor_9f221(this: *mut Self) {
        __function___policy_func_fn_04e56::__function_dtor_d6844(&raw mut (*this).__f_);
    }
}

impl __Cr_function_8eaa9<*mut Float64, Float64> {
    #[inline]
    pub unsafe fn __Cr_new_8bfe9() -> Self { Self { __f_: __function___policy_func_fn_f5b18::__function_new_25b42() } }

    #[inline]
    pub unsafe fn __Cr_dtor_98045(this: *mut Self) {
        __function___policy_func_fn_f5b18::__function_dtor_a5d7e(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_c0c0a {
    #[inline]
    pub unsafe fn __Cr_new_d15c2() -> Self { Self { __f_: __function___policy_func_fn_f4a37::__function_new_ce2b9() } }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_37d06(
        this: *mut Self,
        mut __f: KeyedStoreIC_UpdateStoreElement_Lambda,
    ) {
        __function___policy_func_fn_f4a37::__function_ctor_Lambda_0_Lambda_ref_460_37e85(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ae537(this: *mut Self) {
        __function___policy_func_fn_f4a37::__function_dtor_4b748(&raw mut (*this).__f_);
    }
}

impl __Cr_function_7c2b3<TNode<Boolean>> {
    #[inline]
    pub unsafe fn __Cr_new_7d8fb() -> Self { Self { __f_: __function___policy_func_fn_85a1a::__function_new_89b29() } }

    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_812fb(p1: *const Self) -> Self {
        Self {
            __f_: __function___policy_func_fn_85a1a::__function_new___policy_func_fn_ref_64b25(&raw const (*p1).__f_),
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_615c8(
        this: *mut Self,
        mut __f: JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4339,
    ) {
        __function___policy_func_fn_85a1a::__function_ctor_Lambda_0_Lambda_ref_460_6b7ba(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_b8e5d(
        this: *mut Self,
        mut __f: JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4340,
    ) {
        __function___policy_func_fn_85a1a::__function_ctor_Lambda_0_Lambda_ref_460_cf2fa(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_function_fn_ref_72ba0(this: *mut Self, __f: *const Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_function_fn_ref_812fb(__f)).0, this);
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_1fddf(this: *mut Self) {
        __function___policy_func_fn_85a1a::__function_dtor_8f6cd(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_a4b11 {
    #[inline]
    pub unsafe fn __Cr_new_f3680() -> Self { Self { __f_: __function___policy_func_fn_52510::__function_new_9d452() } }

    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_47277(p1: *const Self) -> Self {
        Self {
            __f_: __function___policy_func_fn_52510::__function_new___policy_func_fn_ref_6f7f7(&raw const (*p1).__f_),
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_6f35c(
        this: *mut Self,
        mut __f: IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2120,
    ) {
        __function___policy_func_fn_52510::__function_ctor_Lambda_0_Lambda_ref_460_11d1a(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_7c383(
        this: *mut Self,
        mut __f: IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2124,
    ) {
        __function___policy_func_fn_52510::__function_ctor_Lambda_0_Lambda_ref_460_86bd7(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_ab81f(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ForZeroUntil_Lambda_305,
    ) {
        __function___policy_func_fn_52510::__function_ctor_Lambda_0_Lambda_ref_460_0cbad(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_97535(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_Forever_Lambda,
    ) {
        __function___policy_func_fn_52510::__function_ctor_Lambda_0_Lambda_ref_460_c81da(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_801b5(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_For1ZeroUntil_Lambda_389,
    ) {
        __function___policy_func_fn_52510::__function_ctor_Lambda_0_Lambda_ref_460_95cab(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_Lambda_void_Lambda_ref_675_d2109(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2120,
    ) -> *mut Self {
        {
            rt::temp!(t_1, Self);
            Self::__Cr_ctor_Lambda_void_Lambda_647_6f35c(t_1.p(), *__f);
            Self::swap(t_1.live(), this);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_Lambda_void_Lambda_ref_675_ed020(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2124,
    ) -> *mut Self {
        {
            rt::temp!(t_1, Self);
            Self::__Cr_ctor_Lambda_void_Lambda_647_7c383(t_1.p(), *__f);
            Self::swap(t_1.live(), this);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_6c112(this: *mut Self) {
        __function___policy_func_fn_52510::__function_dtor_53d92(&raw mut (*this).__f_);
    }
}

impl __Cr_function_7c2b3<TNode<Object>> {
    #[inline]
    pub unsafe fn __Cr_new_e8f03() -> Self { Self { __f_: __function___policy_func_fn_d21a3::__function_new_475d4() } }

    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_bb5b5(p1: *const Self) -> Self {
        Self {
            __f_: __function___policy_func_fn_d21a3::__function_new___policy_func_fn_ref_f6023(&raw const (*p1).__f_),
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_0852a(
        this: *mut Self,
        mut __f: JSGraphAssembler_JSCallRuntime1_Lambda,
    ) {
        __function___policy_func_fn_d21a3::__function_ctor_Lambda_0_Lambda_ref_460_0d714(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_8c1e7(
        this: *mut Self,
        mut __f: JSGraphAssembler_JSCallRuntime2_Lambda,
    ) {
        __function___policy_func_fn_d21a3::__function_ctor_Lambda_0_Lambda_ref_460_025a8(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_47bba(
        this: *mut Self,
        mut __f: IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1497,
    ) {
        __function___policy_func_fn_d21a3::__function_ctor_Lambda_0_Lambda_ref_460_b9a13(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_4066b(
        this: *mut Self,
        mut __f: IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_2011,
    ) {
        __function___policy_func_fn_d21a3::__function_ctor_Lambda_0_Lambda_ref_460_2e138(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_fa9a7(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5892,
    ) {
        __function___policy_func_fn_d21a3::__function_ctor_Lambda_0_Lambda_ref_460_979d3(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_6b25a(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ReduceJSCallWithArrayLikeOrSpreadOfEmpty_Lambda_5901,
    ) {
        __function___policy_func_fn_d21a3::__function_ctor_Lambda_0_Lambda_ref_460_747c2(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_572ce(
        this: *mut Self,
        mut __f: PromiseBuiltinReducerAssembler_CallPromiseExecutor_Lambda,
    ) {
        __function___policy_func_fn_d21a3::__function_ctor_Lambda_0_Lambda_ref_460_6dcec(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_c7128(
        this: *mut Self,
        mut __f: PromiseBuiltinReducerAssembler_CallPromiseReject_Lambda,
    ) {
        __function___policy_func_fn_d21a3::__function_ctor_Lambda_0_Lambda_ref_460_559c0(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_56549(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_JSCall2_Lambda,
    ) {
        __function___policy_func_fn_d21a3::__function_ctor_Lambda_0_Lambda_ref_460_ec02f(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_2a3a4(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_JSCall3_Lambda,
    ) {
        __function___policy_func_fn_d21a3::__function_ctor_Lambda_0_Lambda_ref_460_b719b(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_2dfa5(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_JSCall4_Lambda,
    ) {
        __function___policy_func_fn_d21a3::__function_ctor_Lambda_0_Lambda_ref_460_97754(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_1db17(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_CopyNode_Lambda,
    ) {
        __function___policy_func_fn_d21a3::__function_ctor_Lambda_0_Lambda_ref_460_624c3(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_75544(
        this: *mut Self,
        mut __f: JSTypedLowering_ReduceJSLoadContext_Lambda_1665,
    ) {
        __function___policy_func_fn_d21a3::__function_ctor_Lambda_0_Lambda_ref_460_89e4b(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_17fae(
        this: *mut Self,
        mut __f: JSTypedLowering_ReduceJSLoadContext_Lambda_1666,
    ) {
        __function___policy_func_fn_d21a3::__function_ctor_Lambda_0_Lambda_ref_460_25a4d(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_39327(
        this: *mut Self,
        mut __f: JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1670,
    ) {
        __function___policy_func_fn_d21a3::__function_ctor_Lambda_0_Lambda_ref_460_b27a2(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_25bbd(
        this: *mut Self,
        mut __f: JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1680,
    ) {
        __function___policy_func_fn_d21a3::__function_ctor_Lambda_0_Lambda_ref_460_1ee52(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_c84b2(
        this: *mut Self,
        mut __f: JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_1685,
    ) {
        __function___policy_func_fn_d21a3::__function_ctor_Lambda_0_Lambda_ref_460_96b46(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_4eb86(
        this: *mut Self,
        mut __f: JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1689,
    ) {
        __function___policy_func_fn_d21a3::__function_ctor_Lambda_0_Lambda_ref_460_a23e3(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_b8b04(
        this: *mut Self,
        mut __f: JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_call_Lambda_call_Lambda_1694,
    ) {
        __function___policy_func_fn_d21a3::__function_ctor_Lambda_0_Lambda_ref_460_e6740(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_f305c(
        this: *mut Self,
        mut __f: JSTypedLowering_ReduceJSLoadContext_Lambda_call_Lambda_1703,
    ) {
        __function___policy_func_fn_d21a3::__function_ctor_Lambda_0_Lambda_ref_460_bff20(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_function_fn_ref_63a95(this: *mut Self, __f: *const Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_function_fn_ref_bb5b5(__f)).0, this);
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_25504(this: *mut Self) {
        __function___policy_func_fn_d21a3::__function_dtor_ebf2c(&raw mut (*this).__f_);
    }
}

impl __Cr_function_7c2b3<TNode<String_>> {
    #[inline]
    pub unsafe fn __Cr_new_45e55() -> Self { Self { __f_: __function___policy_func_fn_09280::__function_new_4fd9f() } }

    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_cd8d3(p1: *const Self) -> Self {
        Self {
            __f_: __function___policy_func_fn_09280::__function_new___policy_func_fn_ref_49b9d(&raw const (*p1).__f_),
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_97ad4(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1252,
    ) {
        __function___policy_func_fn_09280::__function_ctor_Lambda_0_Lambda_ref_460_539a5(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_588fb(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_1253,
    ) {
        __function___policy_func_fn_09280::__function_ctor_Lambda_0_Lambda_ref_460_5f363(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_e4e56(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1255,
    ) {
        __function___policy_func_fn_09280::__function_ctor_Lambda_0_Lambda_ref_460_76aec(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_4241c(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ReduceStringPrototypeCharAt_Lambda_call_Lambda_1261,
    ) {
        __function___policy_func_fn_09280::__function_ctor_Lambda_0_Lambda_ref_460_35ac7(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_b7195(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1326,
    ) {
        __function___policy_func_fn_09280::__function_ctor_Lambda_0_Lambda_ref_460_12e6f(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_6a455(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1327,
    ) {
        __function___policy_func_fn_09280::__function_ctor_Lambda_0_Lambda_ref_460_0588a(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_ac414(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1368,
    ) {
        __function___policy_func_fn_09280::__function_ctor_Lambda_0_Lambda_ref_460_55a8e(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_8a402(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1369,
    ) {
        __function___policy_func_fn_09280::__function_ctor_Lambda_0_Lambda_ref_460_19222(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_function_fn_ref_d886f(this: *mut Self, __f: *const Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_function_fn_ref_cd8d3(__f)).0, this);
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4a773(this: *mut Self) {
        __function___policy_func_fn_09280::__function_dtor_0a6d3(&raw mut (*this).__f_);
    }
}

impl __Cr_function_7c2b3<TNode<UintPtrT>> {
    #[inline]
    pub unsafe fn __Cr_new_9c4c8() -> Self { Self { __f_: __function___policy_func_fn_ff567::__function_new_41a2a() } }

    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_b4660(p1: *const Self) -> Self {
        Self {
            __f_: __function___policy_func_fn_ff567::__function_new___policy_func_fn_ref_47208(&raw const (*p1).__f_),
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_81c6d(
        this: *mut Self,
        mut __f: ArrayBufferViewAccessBuilder_BuildLength_Lambda_629,
    ) {
        __function___policy_func_fn_ff567::__function_ctor_Lambda_0_Lambda_ref_460_54a43(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_a258e(
        this: *mut Self,
        mut __f: ArrayBufferViewAccessBuilder_BuildLength_Lambda_678,
    ) {
        __function___policy_func_fn_ff567::__function_ctor_Lambda_0_Lambda_ref_460_7e624(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_8869d(
        this: *mut Self,
        mut __f: ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_693,
    ) {
        __function___policy_func_fn_ff567::__function_ctor_Lambda_0_Lambda_ref_460_06065(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_f1149(
        this: *mut Self,
        mut __f: ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_694,
    ) {
        __function___policy_func_fn_ff567::__function_ctor_Lambda_0_Lambda_ref_460_2027b(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_1278c(
        this: *mut Self,
        mut __f: ArrayBufferViewAccessBuilder_BuildLength_Lambda_700,
    ) {
        __function___policy_func_fn_ff567::__function_ctor_Lambda_0_Lambda_ref_460_e12ec(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_f982b(
        this: *mut Self,
        mut __f: ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_713,
    ) {
        __function___policy_func_fn_ff567::__function_ctor_Lambda_0_Lambda_ref_460_c9799(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_244ec(
        this: *mut Self,
        mut __f: ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_718,
    ) {
        __function___policy_func_fn_ff567::__function_ctor_Lambda_0_Lambda_ref_460_770fb(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_d4622(
        this: *mut Self,
        mut __f: ArrayBufferViewAccessBuilder_BuildLength_Lambda_724,
    ) {
        __function___policy_func_fn_ff567::__function_ctor_Lambda_0_Lambda_ref_460_53abf(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_1f5e1(
        this: *mut Self,
        mut __f: ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_741,
    ) {
        __function___policy_func_fn_ff567::__function_ctor_Lambda_0_Lambda_ref_460_389f7(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_3a19f(
        this: *mut Self,
        mut __f: ArrayBufferViewAccessBuilder_BuildLength_Lambda_call_Lambda_746,
    ) {
        __function___policy_func_fn_ff567::__function_ctor_Lambda_0_Lambda_ref_460_8dfc4(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_f0f51(
        this: *mut Self,
        mut __f: ArrayBufferViewAccessBuilder_BuildLength_Lambda_752,
    ) {
        __function___policy_func_fn_ff567::__function_ctor_Lambda_0_Lambda_ref_460_a85dd(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_311f6(
        this: *mut Self,
        mut __f: ArrayBufferViewAccessBuilder_BuildLength_Lambda_758,
    ) {
        __function___policy_func_fn_ff567::__function_ctor_Lambda_0_Lambda_ref_460_fea63(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_a37a1(
        this: *mut Self,
        mut __f: ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_773,
    ) {
        __function___policy_func_fn_ff567::__function_ctor_Lambda_0_Lambda_ref_460_ad9ab(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_120aa(
        this: *mut Self,
        mut __f: ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_800,
    ) {
        __function___policy_func_fn_ff567::__function_ctor_Lambda_0_Lambda_ref_460_a047f(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_c83e9(
        this: *mut Self,
        mut __f: ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_814,
    ) {
        __function___policy_func_fn_ff567::__function_ctor_Lambda_0_Lambda_ref_460_4be6a(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_f23eb(
        this: *mut Self,
        mut __f: ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_815,
    ) {
        __function___policy_func_fn_ff567::__function_ctor_Lambda_0_Lambda_ref_460_b7557(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_1ea46(
        this: *mut Self,
        mut __f: ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_837,
    ) {
        __function___policy_func_fn_ff567::__function_ctor_Lambda_0_Lambda_ref_460_00ebd(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_54228(
        this: *mut Self,
        mut __f: ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_850,
    ) {
        __function___policy_func_fn_ff567::__function_ctor_Lambda_0_Lambda_ref_460_2a044(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_6952e(
        this: *mut Self,
        mut __f: ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_854,
    ) {
        __function___policy_func_fn_ff567::__function_ctor_Lambda_0_Lambda_ref_460_623fe(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_ae89f(
        this: *mut Self,
        mut __f: ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_860,
    ) {
        __function___policy_func_fn_ff567::__function_ctor_Lambda_0_Lambda_ref_460_1481b(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_e5daf(
        this: *mut Self,
        mut __f: ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_877,
    ) {
        __function___policy_func_fn_ff567::__function_ctor_Lambda_0_Lambda_ref_460_7b34a(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_16620(
        this: *mut Self,
        mut __f: ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_call_Lambda_881,
    ) {
        __function___policy_func_fn_ff567::__function_ctor_Lambda_0_Lambda_ref_460_d8829(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_55538(
        this: *mut Self,
        mut __f: ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_887,
    ) {
        __function___policy_func_fn_ff567::__function_ctor_Lambda_0_Lambda_ref_460_f3f5c(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_049d0(
        this: *mut Self,
        mut __f: ArrayBufferViewAccessBuilder_BuildByteLength_Lambda_893,
    ) {
        __function___policy_func_fn_ff567::__function_ctor_Lambda_0_Lambda_ref_460_c2757(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_function_fn_ref_77008(this: *mut Self, __f: *const Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_function_fn_ref_b4660(__f)).0, this);
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c958f(this: *mut Self) {
        __function___policy_func_fn_ff567::__function_dtor_c156f(&raw mut (*this).__f_);
    }
}

impl __Cr_function_7c2b3<TNode_Number> {
    #[inline]
    pub unsafe fn __Cr_new_7b1c3() -> Self {
        Self { __f_: __policy_func::<unsafe fn(*const __policy_storage) -> TNode_Number>::__function_new_8b2c7() }
    }

    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_e6d13(p1: *const Self) -> Self {
        Self { __f_: __policy_func::<unsafe fn(*const __policy_storage) -> TNode_Number>::__function_new___policy_func_fn_ref_b35bf(&raw const (*p1).__f_) }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_bd91f(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1008,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> TNode_Number>::__function_ctor_Lambda_0_Lambda_ref_460_97b52(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_d812e(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ReduceStringPrototypeSubstring_Lambda_1009,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> TNode_Number>::__function_ctor_Lambda_0_Lambda_ref_460_c5ffc(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_f81dc(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1129,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> TNode_Number>::__function_ctor_Lambda_0_Lambda_ref_460_2b62b(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_6801f(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1130,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> TNode_Number>::__function_ctor_Lambda_0_Lambda_ref_460_26ecd(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_ecf5e(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1176,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> TNode_Number>::__function_ctor_Lambda_0_Lambda_ref_460_3e7c4(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_a59ae(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1177,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> TNode_Number>::__function_ctor_Lambda_0_Lambda_ref_460_4f93b(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_adffc(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1286,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> TNode_Number>::__function_ctor_Lambda_0_Lambda_ref_460_21179(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_f024c(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_1287,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> TNode_Number>::__function_ctor_Lambda_0_Lambda_ref_460_2d859(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_4a057(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1289,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> TNode_Number>::__function_ctor_Lambda_0_Lambda_ref_460_2ef41(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_7b85e(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ReduceStringPrototypeCharCodeAt_Lambda_call_Lambda_1293,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> TNode_Number>::__function_ctor_Lambda_0_Lambda_ref_460_cf322(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_c59d8(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1341,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> TNode_Number>::__function_ctor_Lambda_0_Lambda_ref_460_a0198(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_a26b5(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1342,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> TNode_Number>::__function_ctor_Lambda_0_Lambda_ref_460_e7997(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_9c243(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1349,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> TNode_Number>::__function_ctor_Lambda_0_Lambda_ref_460_5f851(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_7aa90(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1350,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> TNode_Number>::__function_ctor_Lambda_0_Lambda_ref_460_51d80(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_d4dc4(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1359,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> TNode_Number>::__function_ctor_Lambda_0_Lambda_ref_460_619af(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_7adc2(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ReduceStringPrototypeSlice_Lambda_1360,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> TNode_Number>::__function_ctor_Lambda_0_Lambda_ref_460_07994(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_a1706(
        this: *mut Self,
        mut __f: IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1451,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> TNode_Number>::__function_ctor_Lambda_0_Lambda_ref_460_4a924(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_d12d9(
        this: *mut Self,
        mut __f: IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeAt_Lambda_1452,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> TNode_Number>::__function_ctor_Lambda_0_Lambda_ref_460_dae46(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_1d8cd(
        this: *mut Self,
        mut __f: IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2762,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> TNode_Number>::__function_ctor_Lambda_0_Lambda_ref_460_03bed(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_aa819(
        this: *mut Self,
        mut __f: IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeIndexOfIncludes_Lambda_2766,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> TNode_Number>::__function_ctor_Lambda_0_Lambda_ref_460_337be(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_514f4(
        this: *mut Self,
        mut __f: JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8729,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> TNode_Number>::__function_ctor_Lambda_0_Lambda_ref_460_62918(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_17bca(
        this: *mut Self,
        mut __f: JSCallReducer_ReduceArrayBufferViewByteLengthAccessor_Lambda_8730,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> TNode_Number>::__function_ctor_Lambda_0_Lambda_ref_460_e9206(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_792af(
        this: *mut Self,
        mut __f: JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8819,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> TNode_Number>::__function_ctor_Lambda_0_Lambda_ref_460_3650f(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_034fd(
        this: *mut Self,
        mut __f: JSCallReducer_ReduceTypedArrayPrototypeLength_Lambda_8820,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> TNode_Number>::__function_ctor_Lambda_0_Lambda_ref_460_32b8a(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_function_fn_ref_4b3de(this: *mut Self, __f: *const Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_function_fn_ref_e6d13(__f)).0, this);
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_18b90(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage) -> TNode_Number>::__function_dtor_82b6b(
            &raw mut (*this).__f_,
        );
    }
}

impl __Cr_function_8eaa9<*mut TNode_Number, TNode_Number> {
    #[inline]
    pub unsafe fn __Cr_new_4ac63() -> Self { Self { __f_: __function___policy_func_fn_de4e7::__function_new_2b2c0() } }

    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_2de90(p1: *const Self) -> Self {
        Self {
            __f_: __function___policy_func_fn_de4e7::__function_new___policy_func_fn_ref_8a513(&raw const (*p1).__f_),
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_5ba6a(
        this: *mut Self,
        mut __f: IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2119,
    ) {
        __function___policy_func_fn_de4e7::__function_ctor_Lambda_0_Lambda_ref_460_6e2c4(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_1a7cd(
        this: *mut Self,
        mut __f: IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2123,
    ) {
        __function___policy_func_fn_de4e7::__function_ctor_Lambda_0_Lambda_ref_460_2e718(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_7ed03(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ForZeroUntil_Lambda_308,
    ) {
        __function___policy_func_fn_de4e7::__function_ctor_Lambda_0_Lambda_ref_460_cab60(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_d05b3(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_For1ZeroUntil_Lambda_392,
    ) {
        __function___policy_func_fn_de4e7::__function_ctor_Lambda_0_Lambda_ref_460_d575d(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_Lambda_void_Lambda_ref_675_2f474(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2119,
    ) -> *mut Self {
        {
            rt::temp!(t_1, Self);
            Self::__Cr_ctor_Lambda_void_Lambda_647_5ba6a(t_1.p(), *__f);
            Self::swap(t_1.live(), this);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_Lambda_void_Lambda_ref_675_54672(
        this: *mut Self,
        __f: *mut IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2123,
    ) -> *mut Self {
        {
            rt::temp!(t_1, Self);
            Self::__Cr_ctor_Lambda_void_Lambda_647_1a7cd(t_1.p(), *__f);
            Self::swap(t_1.live(), this);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ef514(this: *mut Self) {
        __function___policy_func_fn_de4e7::__function_dtor_9a99b(&raw mut (*this).__f_);
    }
}

impl __Cr_function_7c2b3<TNode<Word32T>> {
    #[inline]
    pub unsafe fn __Cr_new_e951e() -> Self { Self { __f_: __function___policy_func_fn_925ff::__function_new_03a3f() } }

    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_aae57(p1: *const Self) -> Self {
        Self {
            __f_: __function___policy_func_fn_925ff::__function_new___policy_func_fn_ref_759f3(&raw const (*p1).__f_),
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_f42bc(
        this: *mut Self,
        mut __f: ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_927,
    ) {
        __function___policy_func_fn_925ff::__function_ctor_Lambda_0_Lambda_ref_460_5dd54(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_3eb86(
        this: *mut Self,
        mut __f: ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_939,
    ) {
        __function___policy_func_fn_925ff::__function_ctor_Lambda_0_Lambda_ref_460_7181f(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_6128d(
        this: *mut Self,
        mut __f: ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_958,
    ) {
        __function___policy_func_fn_925ff::__function_ctor_Lambda_0_Lambda_ref_460_2e8c8(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_6f9a9(
        this: *mut Self,
        mut __f: ArrayBufferViewAccessBuilder_BuildDetachedOrOutOfBoundsCheck_Lambda_964,
    ) {
        __function___policy_func_fn_925ff::__function_ctor_Lambda_0_Lambda_ref_460_619d9(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_function_fn_ref_79c80(this: *mut Self, __f: *const Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_function_fn_ref_aae57(__f)).0, this);
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_51add(this: *mut Self) {
        __function___policy_func_fn_925ff::__function_dtor_0cefe(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_d0930 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { __f_: __policy_func::<unsafe fn(*const __policy_storage)>::__function_new_c4bc6() }
    }

    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_31904(p1: *const Self) -> Self {
        Self {
            __f_: __policy_func::<unsafe fn(*const __policy_storage)>::__function_new___policy_func_fn_ref_b3582(
                &raw const (*p1).__f_,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_12d81(p1: *mut Self) -> Self {
        Self {
            __f_: __policy_func::<unsafe fn(*const __policy_storage)>::__function_new___policy_func_fn_ref_6ff1a(
                &raw mut (*p1).__f_,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_e8563(this: *mut Self, mut __f: CallOnce_Lambda<*mut StartupData>) {
        __policy_func::<unsafe fn(*const __policy_storage)>::__function_ctor_Lambda_0_Lambda_ref_460_5d99b(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_6cd28(this: *mut Self, mut __f: CallOnce_1bec_Lambda) {
        __policy_func::<unsafe fn(*const __policy_storage)>::__function_ctor_Lambda_0_Lambda_ref_460_c7c58(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_2f7ab(
        this: *mut Self,
        mut __f: crate::src::copies::base::once::CallOnce_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage)>::__function_ctor_Lambda_0_Lambda_ref_460_33af5(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_1b5e8(
        this: *mut Self,
        mut __f: PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2887,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage)>::__function_ctor_Lambda_0_Lambda_ref_460_ed298(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_9ba63(
        this: *mut Self,
        mut __f: PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2932,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage)>::__function_ctor_Lambda_0_Lambda_ref_460_15fae(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_b9b7a(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ThrowIfNotCallable_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage)>::__function_ctor_Lambda_0_Lambda_ref_460_60871(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_3182d(
        this: *mut Self,
        mut __f: JSTypedLowering_ReduceJSStoreContext_Lambda_1759,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage)>::__function_ctor_Lambda_0_Lambda_ref_460_86bdb(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_7204b(
        this: *mut Self,
        mut __f: JSTypedLowering_ReduceJSStoreContext_Lambda_1763,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage)>::__function_ctor_Lambda_0_Lambda_ref_460_45188(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_8a5f1(
        this: *mut Self,
        mut __f: JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1767,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage)>::__function_ctor_Lambda_0_Lambda_ref_460_37ad2(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_5b90b(
        this: *mut Self,
        mut __f: JSTypedLowering_ReduceJSStoreContext_Lambda_call_Lambda_1772,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage)>::__function_ctor_Lambda_0_Lambda_ref_460_902d0(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_1adce(
        this: *mut Self,
        mut __f: GlobalHandles_PostGarbageCollectionProcessing_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage)>::__function_ctor_Lambda_0_Lambda_ref_460_28c35(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_4aa76(
        this: *mut Self,
        mut __f: MemoryMeasurement_ScheduleReportingTask_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage)>::__function_ctor_Lambda_0_Lambda_ref_460_727f6(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_ab144(
        this: *mut Self,
        mut __f: MemoryMeasurement_ScheduleGCTask_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage)>::__function_ctor_Lambda_0_Lambda_ref_460_6c1fc(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_function_fn_ref_4f41a(this: *mut Self, __f: *const Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_function_fn_ref_31904(__f)).0, this);
        this
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        __policy_func::<unsafe fn(*const __policy_storage)>::__function_op_assign_mutrtcvoid_7e5f0(
            &raw mut (*this).__f_,
            std::ptr::null_mut::<rt::c_void>(),
        );
        this
    }

    /// function modifiers:
    #[inline]
    pub unsafe fn swap(this: *mut Self, __f: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage)>::swap(&raw mut (*this).__f_, &raw mut (*__f).__f_);
    }

    /// function capacity:
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        __policy_func::<unsafe fn(*const __policy_storage)>::to_bool(&raw const (*this).__f_)
    }
}

impl __Cr_function_fn_7a52a {
    #[inline]
    pub unsafe fn __Cr_new_4563b() -> Self { Self { __f_: __function___policy_func_fn_03cca::__function_new_cff82() } }

    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_c3a29(p1: *mut Self) -> Self {
        Self { __f_: __function___policy_func_fn_03cca::__function_new___policy_func_fn_ref_ccc2d(&raw mut (*p1).__f_) }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_0c89f(
        this: *mut Self,
        __f: *mut WasmModuleCompilation_Impl_SetMoreFunctionsCanBeSerializedCallback_Lambda,
    ) {
        __function___policy_func_fn_03cca::__function_ctor_Lambda_0_Lambda_ref_460_04df7(&raw mut (*this).__f_, __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_85f76(
        this: *mut Self,
        __f: *mut WasmStreaming_WasmStreamingImpl_SetMoreFunctionsCanBeSerializedCallback_Lambda,
    ) {
        __function___policy_func_fn_03cca::__function_ctor_Lambda_0_Lambda_ref_460_1ca6a(&raw mut (*this).__f_, __f);
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_function_fn_ref_8b806(this: *mut Self, __f: *mut Self) -> *mut Self {
        __maybe_derive_from_unary_function::op_assign(
            this as *mut __maybe_derive_from_unary_function,
            __maybe_derive_from_unary_function { _empty: 0 },
        );
        __function___policy_func_fn_03cca::__function_op_assign___policy_func_fn_ref_0d20a(
            &raw mut (*this).__f_,
            &raw mut (*__f).__f_,
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_mutrtcvoid_13af4(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        __function___policy_func_fn_03cca::__function_op_assign_mutrtcvoid_1e7c0(
            &raw mut (*this).__f_,
            std::ptr::null_mut::<rt::c_void>(),
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3bcba(this: *mut Self) {
        __function___policy_func_fn_03cca::__function_dtor_1084d(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_90cbb {
    #[inline]
    pub unsafe fn __Cr_new_0b0d5() -> Self { Self { __f_: __function___policy_func_fn_0a8ea::__function_new_ac031() } }

    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_4fbd1(p1: *mut Self) -> Self {
        Self { __f_: __function___policy_func_fn_0a8ea::__function_new___policy_func_fn_ref_6b570(&raw mut (*p1).__f_) }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        __function___policy_func_fn_0a8ea::__function_op_assign_mutrtcvoid_f20e6(
            &raw mut (*this).__f_,
            std::ptr::null_mut::<rt::c_void>(),
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_1049c(this: *mut Self) {
        __function___policy_func_fn_0a8ea::__function_dtor_63be6(&raw mut (*this).__f_);
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __f: *mut Self) {
        __function___policy_func_fn_0a8ea::swap(&raw mut (*this).__f_, &raw mut (*__f).__f_);
    }

    /// function invocation:
    #[inline]
    pub unsafe fn call_i32(
        this: *const Self,
        __args: i32,
        mut __args_2: __Cr_span_af3c9<u8, *const u8>,
        mut __args_3: __Cr_span_af3c9<u8, *const u8>,
        mut __args_4: basic_string_view<i8, char_traits_i8>,
    ) {
        __function___policy_func_fn_0a8ea::__function_call_T_T_T_T_const_7290d(
            &raw const (*this).__f_,
            __args,
            &raw mut __args_2,
            &raw mut __args_3,
            &raw mut __args_4,
        );
    }
}

impl __Cr_function_703b7<*const __policy_storage, *mut variant_5f3a> {
    #[inline]
    pub unsafe fn __Cr_new_c6cf0() -> Self {
        Self { __f_: __policy_func::<unsafe fn(*const __policy_storage, *mut variant_5f3a)>::__function_new_1b85c() }
    }

    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_bacd3(p1: *const Self) -> Self {
        Self { __f_: __policy_func::<unsafe fn(*const __policy_storage, *mut variant_5f3a)>::__function_new___policy_func_fn_ref_1febc(&raw const (*p1).__f_) }
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_function_fn_ref_0f945(this: *mut Self, __f: *const Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_function_fn_ref_bacd3(__f)).0, this);
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_63586(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut variant_5f3a)>::__function_dtor_d52ae(
            &raw mut (*this).__f_,
        );
    }
}

impl __Cr_function_703b7<*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface> {
    #[inline]
    pub unsafe fn __Cr_new_5da57() -> Self {
        Self { __f_: __policy_func::<unsafe fn(*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface)>::__function_new_9b893() }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_76719(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut WasmStreaming_ModuleCachingInterface)>::__function_dtor_640a6(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_667a0 {
    #[inline]
    pub unsafe fn __Cr_new_01e84() -> Self { Self { __f_: __function___policy_func_fn_af10c::__function_new_01ff6() } }

    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_f4010(p1: *const Self) -> Self {
        Self {
            __f_: __function___policy_func_fn_af10c::__function_new___policy_func_fn_ref_31b3a(&raw const (*p1).__f_),
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_9e3c0(
        this: *mut Self,
        mut __f: IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2168,
    ) {
        __function___policy_func_fn_af10c::__function_ctor_Lambda_0_Lambda_ref_460_97744(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_6597b(
        this: *mut Self,
        mut __f: IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFilter_Lambda,
    ) {
        __function___policy_func_fn_af10c::__function_ctor_Lambda_0_Lambda_ref_460_ce4b2(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_function_fn_ref_09d6e(this: *mut Self, __f: *const Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_function_fn_ref_f4010(__f)).0, this);
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_5a4c8(this: *mut Self) {
        __function___policy_func_fn_af10c::__function_dtor_c3064(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_4630d {
    #[inline]
    pub unsafe fn __Cr_new_becde() -> Self { Self { __f_: __function___policy_func_fn_f8c19::__function_new_83a5a() } }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_a6fd7(this: *mut Self, mut __f: InstanceSizeWithMinSlack_Lambda) {
        __function___policy_func_fn_f8c19::__function_ctor_Lambda_0_Lambda_ref_460_a0b8f(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_2618e(
        this: *mut Self,
        mut __f: MapUpdater_CompleteInobjectSlackTracking_Lambda_475,
    ) {
        __function___policy_func_fn_f8c19::__function_ctor_Lambda_0_Lambda_ref_460_96e85(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_170dd(
        this: *mut Self,
        mut __f: MapUpdater_CompleteInobjectSlackTracking_Lambda_493,
    ) {
        __function___policy_func_fn_f8c19::__function_ctor_Lambda_0_Lambda_ref_460_3fc98(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_078bc(this: *mut Self, mut __f: Map_ComputeMinObjectSlack_Lambda) {
        __function___policy_func_fn_f8c19::__function_ctor_Lambda_0_Lambda_ref_460_1acd3(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_Lambda_void_Lambda_ref_675_4f7b6(
        this: *mut Self,
        __f: *mut MapUpdater_CompleteInobjectSlackTracking_Lambda_475,
    ) -> *mut Self {
        {
            rt::temp!(t_1, Self);
            Self::__Cr_ctor_Lambda_void_Lambda_647_2618e(t_1.p(), *__f);
            Self::swap(t_1.live(), this);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_Lambda_void_Lambda_ref_675_e7251(
        this: *mut Self,
        __f: *mut MapUpdater_CompleteInobjectSlackTracking_Lambda_493,
    ) -> *mut Self {
        {
            rt::temp!(t_1, Self);
            Self::__Cr_ctor_Lambda_void_Lambda_647_170dd(t_1.p(), *__f);
            Self::swap(t_1.live(), this);
        }
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_98a00(this: *mut Self) {
        __function___policy_func_fn_f8c19::__function_dtor_aa153(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_52fc4 {
    #[inline]
    pub unsafe fn __Cr_new_b1de7() -> Self { Self { __f_: __function___policy_func_fn_829fd::__function_new_ad4e0() } }

    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_c4519(p1: *const Self) -> Self {
        Self {
            __f_: __function___policy_func_fn_829fd::__function_new___policy_func_fn_ref_a0c70(&raw const (*p1).__f_),
        }
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_function_fn_ref_c278c(this: *mut Self, __f: *const Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_function_fn_ref_c4519(__f)).0, this);
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_7c633(this: *mut Self) {
        __function___policy_func_fn_829fd::__function_dtor_e329d(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_ab8d8 {
    #[inline]
    pub unsafe fn __Cr_new_cd1fd() -> Self { Self { __f_: __function___policy_func_fn_519ec::__function_new_5dc3a() } }

    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_68528(p1: *const Self) -> Self {
        Self {
            __f_: __function___policy_func_fn_519ec::__function_new___policy_func_fn_ref_0575a(&raw const (*p1).__f_),
        }
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_function_fn_ref_ecce6(this: *mut Self, __f: *const Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_function_fn_ref_68528(__f)).0, this);
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9b9ec(this: *mut Self) {
        __function___policy_func_fn_519ec::__function_dtor_d50ce(&raw mut (*this).__f_);
    }
}

impl __Cr_function_8eaa9<*const i8> {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void) -> Self {
        Self { __f_: __function___policy_func_fn_7cd81::__function_new_6f33c() }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_82862(
        this: *mut Self,
        mut __f: AvailableNumberingSystems_Lambda_2349,
    ) {
        __function___policy_func_fn_7cd81::__function_ctor_Lambda_0_Lambda_ref_460_540e3(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_fn_void_fn_647_284a5(this: *mut Self, __f: Option<unsafe fn(*const i8) -> bool>) {
        __function___policy_func_fn_7cd81::__function_ctor_fn_0_fn_ref_460_22107(&raw mut (*this).__f_, __f);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_04ef6(this: *mut Self) {
        __function___policy_func_fn_7cd81::__function_dtor_d4e56(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_2cd9a {
    #[inline]
    pub unsafe fn __Cr_new_mutrtcvoid_aab7f(p1: *mut rt::c_void) -> Self {
        Self { __f_: __function___policy_func_fn_97b6c::__function_new_9ba9f() }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_9c70e(this: *mut Self, mut __f: AvailableCollations_Lambda) {
        __function___policy_func_fn_97b6c::__function_ctor_Lambda_0_Lambda_ref_460_d3384(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_0c60b(
        this: *mut Self,
        mut __f: AvailableNumberingSystems_Lambda_2345,
    ) {
        __function___policy_func_fn_97b6c::__function_ctor_Lambda_0_Lambda_ref_460_79d45(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_af6ea(
        this: *mut Self,
        mut __f: GetKeywordValuesFromLocale_Lambda<Collator>,
    ) {
        __function___policy_func_fn_97b6c::__function_ctor_Lambda_0_Lambda_ref_460_f17a2(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_67fb3(
        this: *mut Self,
        mut __f: GetKeywordValuesFromLocale_Lambda<Calendar>,
    ) {
        __function___policy_func_fn_97b6c::__function_ctor_Lambda_0_Lambda_ref_460_b3498(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_37761(this: *mut Self) {
        __function___policy_func_fn_97b6c::__function_dtor_d7d0d(&raw mut (*this).__f_);
    }

    #[inline]
    pub unsafe fn call_i8_ptr(ret: *mut basic_string<i8>, this: *const Self, __args: *const i8) {
        __function___policy_func_fn_97b6c::__function_call_T_const_a325f(ret, &raw const (*this).__f_, __args);
    }
}

impl __Cr_function_fn_6139c {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self {
        Self {
            __f_: __function___policy_func_fn_c5277::__function_new___policy_func_fn_ref_05c71(&raw const (*p1).__f_),
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_9b1f2(
        this: *mut Self,
        mut __f: PrintTurboshaftGraphForTurbolizer_Lambda_101,
    ) {
        __function___policy_func_fn_c5277::__function_ctor_Lambda_0_Lambda_ref_460_87e0b(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_ada76(
        this: *mut Self,
        mut __f: PrintTurboshaftGraphForTurbolizer_Lambda_74,
    ) {
        __function___policy_func_fn_c5277::__function_ctor_Lambda_0_Lambda_ref_460_17d8e(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_66c99(
        this: *mut Self,
        mut __f: PrintTurboshaftGraphForTurbolizer_Lambda_82,
    ) {
        __function___policy_func_fn_c5277::__function_ctor_Lambda_0_Lambda_ref_460_90e27(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_0b828(
        this: *mut Self,
        mut __f: PrintTurboshaftGraphForTurbolizer_Lambda_93,
    ) {
        __function___policy_func_fn_c5277::__function_ctor_Lambda_0_Lambda_ref_460_b585c(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_692b4(
        this: *mut Self,
        mut __f: TypeInferenceReducer_Analyze_Lambda<EmitProjectionReducer_511d>,
    ) {
        __function___policy_func_fn_c5277::__function_ctor_Lambda_0_Lambda_ref_460_b7eb8(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_2eb94(
        this: *mut Self,
        mut __f: TypeInferenceReducer_7c92_Analyze_Lambda,
    ) {
        __function___policy_func_fn_c5277::__function_ctor_Lambda_0_Lambda_ref_460_6ff22(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_3fb29(this: *mut Self) {
        __function___policy_func_fn_c5277::__function_dtor_66d7f(&raw mut (*this).__f_);
    }
}

impl __Cr_function_8eaa9<InstanceType> {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_7d95f(p1: *const Self) -> Self {
        Self {
            __f_: __function___policy_func_fn_88bf0::__function_new___policy_func_fn_ref_9dd03(&raw const (*p1).__f_),
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_6e3d1(
        this: *mut Self,
        mut __f: MapInference_AllOfInstanceTypesAre_Lambda,
    ) {
        __function___policy_func_fn_88bf0::__function_ctor_Lambda_0_Lambda_ref_460_913eb(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_05d12(
        this: *mut Self,
        mut __f: MapInference_AnyOfInstanceTypesAre_Lambda,
    ) {
        __function___policy_func_fn_88bf0::__function_ctor_Lambda_0_Lambda_ref_460_668a5(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_02962(this: *mut Self, mut __f: AllOfInstanceTypesAre_Lambda) {
        __function___policy_func_fn_88bf0::__function_ctor_Lambda_0_Lambda_ref_460_9a17e(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_fn_void_fn_647_62ca2(this: *mut Self, __f: Option<unsafe fn(InstanceType) -> bool>) {
        __function___policy_func_fn_88bf0::__function_ctor_fn_0_fn_ref_460_1c41d(&raw mut (*this).__f_, __f);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_30049(this: *mut Self) {
        __function___policy_func_fn_88bf0::__function_dtor_3f6a9(&raw mut (*this).__f_);
    }
}

impl __Cr_function_8eaa9<*mut Zone, *mut CallDescriptor> {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_ed6b6(p1: *const Self) -> Self {
        Self {
            __f_: __function___policy_func_fn_29f0b::__function_new___policy_func_fn_ref_bcd99(&raw const (*p1).__f_),
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_1b15b(
        this: *mut Self,
        mut __f: Pipeline_NewCSLinkageCodeStubBuiltinCompilationJob_Lambda,
    ) {
        __function___policy_func_fn_29f0b::__function_ctor_Lambda_0_Lambda_ref_460_e8569(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_3f45a(
        this: *mut Self,
        mut __f: Pipeline_NewJSLinkageCodeStubBuiltinCompilationJob_Lambda,
    ) {
        __function___policy_func_fn_29f0b::__function_ctor_Lambda_0_Lambda_ref_460_c3c10(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_ccb8e(
        this: *mut Self,
        mut __f: Pipeline_NewBytecodeHandlerCompilationJob_Lambda,
    ) {
        __function___policy_func_fn_29f0b::__function_ctor_Lambda_0_Lambda_ref_460_61d6e(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_0f66c(
        this: *mut Self,
        mut __f: Pipeline_NewBytecodeHandlerCompilationJobTSA_Lambda,
    ) {
        __function___policy_func_fn_29f0b::__function_ctor_Lambda_0_Lambda_ref_460_3155e(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a0b5a(this: *mut Self) {
        __function___policy_func_fn_29f0b::__function_dtor_4180f(&raw mut (*this).__f_);
    }
}

impl __Cr_function_8eaa9<*mut OpIndex, Type> {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_ced01(p1: *const Self) -> Self {
        Self {
            __f_: __function___policy_func_fn_9d27a::__function_new___policy_func_fn_ref_303f8(&raw const (*p1).__f_),
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_57425(
        this: *mut Self,
        mut __f: TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_414,
    ) {
        __function___policy_func_fn_9d27a::__function_ctor_Lambda_0_Lambda_ref_460_13e1d(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_8631f(
        this: *mut Self,
        mut __f: TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_245,
    ) {
        __function___policy_func_fn_9d27a::__function_ctor_Lambda_0_Lambda_ref_460_cce17(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_3147a(
        this: *mut Self,
        mut __f: TypeInferenceReducer_RefineTypesAfterBranch_Lambda_245<EmitProjectionReducer_511d>,
    ) {
        __function___policy_func_fn_9d27a::__function_ctor_Lambda_0_Lambda_ref_460_b8599(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_330ec(this: *mut Self) {
        __function___policy_func_fn_9d27a::__function_dtor_d1e36(&raw mut (*this).__f_);
    }
}

impl __Cr_function_703b7<*const __policy_storage, *mut CompiledWasmModule> {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_4e2e2(p1: *const Self) -> Self {
        Self { __f_: __policy_func::<unsafe fn(*const __policy_storage, *mut CompiledWasmModule)>::__function_new___policy_func_fn_ref_86d8e(&raw const (*p1).__f_) }
    }

    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_bc0ac(p1: *mut Self) -> Self {
        Self { __f_: __policy_func::<unsafe fn(*const __policy_storage, *mut CompiledWasmModule)>::__function_new___policy_func_fn_ref_aa989(&raw mut (*p1).__f_) }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_fc0b2(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut CompiledWasmModule)>::__function_dtor_e02cb(
            &raw mut (*this).__f_,
        );
    }
}

impl __Cr_function_fn_06830 {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_84cf4(p1: *const Self) -> Self {
        Self {
            __f_: __function___policy_func_fn_ed099::__function_new___policy_func_fn_ref_a7d1d(&raw const (*p1).__f_),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_2a9e5(p1: *mut Self) -> Self {
        Self { __f_: __function___policy_func_fn_ed099::__function_new___policy_func_fn_ref_b3339(&raw mut (*p1).__f_) }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_93aea(
        this: *mut Self,
        mut __f: MarkCompactCollector_ClearNonLiveReferences_Lambda_2835,
    ) {
        __function___policy_func_fn_ed099::__function_ctor_Lambda_0_Lambda_ref_460_e2d34(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_15d87(
        this: *mut Self,
        mut __f: MarkCompactCollector_ClearNonLiveReferences_Lambda_2864,
    ) {
        __function___policy_func_fn_ed099::__function_ctor_Lambda_0_Lambda_ref_460_57d54(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_1296a(
        this: *mut Self,
        mut __f: MarkCompactCollector_ClearNonLiveReferences_Lambda_2875,
    ) {
        __function___policy_func_fn_ed099::__function_ctor_Lambda_0_Lambda_ref_460_dd9f0(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_941a6(
        this: *mut Self,
        mut __f: MarkCompactCollector_ClearNonLiveReferences_Lambda_2896,
    ) {
        __function___policy_func_fn_ed099::__function_ctor_Lambda_0_Lambda_ref_460_18e44(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_479eb(
        this: *mut Self,
        mut __f: MarkCompactCollector_ClearNonLiveReferences_Lambda_2911,
    ) {
        __function___policy_func_fn_ed099::__function_ctor_Lambda_0_Lambda_ref_460_d1acb(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_029d6(
        this: *mut Self,
        mut __f: MarkCompactCollector_ClearNonLiveReferences_Lambda_2925,
    ) {
        __function___policy_func_fn_ed099::__function_ctor_Lambda_0_Lambda_ref_460_681ee(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_1c4c3(
        this: *mut Self,
        mut __f: MarkCompactCollector_ClearNonLiveReferences_Lambda_2968,
    ) {
        __function___policy_func_fn_ed099::__function_ctor_Lambda_0_Lambda_ref_460_b3634(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_9e625(
        this: *mut Self,
        mut __f: MarkCompactCollector_ClearNonLiveReferences_Lambda_2976,
    ) {
        __function___policy_func_fn_ed099::__function_ctor_Lambda_0_Lambda_ref_460_d47f6(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_e6b0d(
        this: *mut Self,
        mut __f: MarkCompactCollector_ClearNonLiveReferences_Lambda_2988,
    ) {
        __function___policy_func_fn_ed099::__function_ctor_Lambda_0_Lambda_ref_460_182d4(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_698fb(
        this: *mut Self,
        mut __f: MarkCompactCollector_ClearNonLiveReferences_Lambda_3000,
    ) {
        __function___policy_func_fn_ed099::__function_ctor_Lambda_0_Lambda_ref_460_4ddf3(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_d21f9(
        this: *mut Self,
        mut __f: MarkCompactCollector_ClearNonLiveReferences_Lambda_3021,
    ) {
        __function___policy_func_fn_ed099::__function_ctor_Lambda_0_Lambda_ref_460_43be5(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_88bf6(
        this: *mut Self,
        mut __f: MarkCompactCollector_ClearNonLiveReferences_Lambda_3042,
    ) {
        __function___policy_func_fn_ed099::__function_ctor_Lambda_0_Lambda_ref_460_d4e8e(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_35d86(
        this: *mut Self,
        mut __f: MarkCompactCollector_ClearNonLiveReferences_Lambda_3063,
    ) {
        __function___policy_func_fn_ed099::__function_ctor_Lambda_0_Lambda_ref_460_79613(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_fc0ce(
        this: *mut Self,
        mut __f: MarkCompactCollector_ClearNonLiveReferences_Lambda_3102,
    ) {
        __function___policy_func_fn_ed099::__function_ctor_Lambda_0_Lambda_ref_460_10414(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_d2292(
        this: *mut Self,
        mut __f: MarkCompactCollector_ClearNonLiveReferences_Lambda_3121,
    ) {
        __function___policy_func_fn_ed099::__function_ctor_Lambda_0_Lambda_ref_460_f402a(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_a675f(
        this: *mut Self,
        mut __f: MarkCompactCollector_ClearNonLiveReferences_Lambda_3130,
    ) {
        __function___policy_func_fn_ed099::__function_ctor_Lambda_0_Lambda_ref_460_2472b(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_36201(
        this: *mut Self,
        mut __f: MarkCompactCollector_ClearNonLiveReferences_Lambda_3138,
    ) {
        __function___policy_func_fn_ed099::__function_ctor_Lambda_0_Lambda_ref_460_77295(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4a6b9(this: *mut Self) {
        __function___policy_func_fn_ed099::__function_dtor_3329a(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_101aa {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_bbfc4(p1: *const Self) -> Self {
        Self {
            __f_: __function___policy_func_fn_c08a7::__function_new___policy_func_fn_ref_76e4e(&raw const (*p1).__f_),
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_49a6a(this: *mut Self) {
        __function___policy_func_fn_c08a7::__function_dtor_8e7d0(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_15083 {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_d561d(p1: *const Self) -> Self {
        Self {
            __f_: __function___policy_func_fn_77619::__function_new___policy_func_fn_ref_8057b(&raw const (*p1).__f_),
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_6848e(
        this: *mut Self,
        mut __f: V8HeapExplorer_CollectTemporaryNativeContextTags_Lambda,
    ) {
        __function___policy_func_fn_77619::__function_ctor_Lambda_0_Lambda_ref_460_431b9(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_daf04(this: *mut Self) {
        __function___policy_func_fn_77619::__function_dtor_a769c(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_667c0 {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_493ef(p1: *const Self) -> Self {
        Self {
            __f_: __function___policy_func_fn_d878b::__function_new___policy_func_fn_ref_cfcaf(&raw const (*p1).__f_),
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_98c15(
        this: *mut Self,
        mut __f: FinalizationRegistryCleanupTask_RunInternal_Lambda,
    ) {
        __function___policy_func_fn_d878b::__function_ctor_Lambda_0_Lambda_ref_460_d558d(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_40eea(
        this: *mut Self,
        mut __f: MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3301,
    ) {
        __function___policy_func_fn_d878b::__function_ctor_Lambda_0_Lambda_ref_460_10e8b(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_4233a(
        this: *mut Self,
        mut __f: MarkCompactCollector_FlushBytecodeFromSFI_Lambda_3372,
    ) {
        __function___policy_func_fn_d878b::__function_ctor_Lambda_0_Lambda_ref_460_37030(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_cde99(
        this: *mut Self,
        mut __f: MarkCompactCollector_FlushSFI_Lambda,
    ) {
        __function___policy_func_fn_d878b::__function_ctor_Lambda_0_Lambda_ref_460_2b88d(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_8df93(
        this: *mut Self,
        mut __f: MarkCompactCollector_ClearFlushedJsFunctions_Lambda,
    ) {
        __function___policy_func_fn_d878b::__function_ctor_Lambda_0_Lambda_ref_460_dc4f4(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_7837c(
        this: *mut Self,
        mut __f: MarkCompactCollector_ProcessJSWeakRefs_Lambda,
    ) {
        __function___policy_func_fn_d878b::__function_ctor_Lambda_0_Lambda_ref_460_8b47a(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_8950d(
        this: *mut Self,
        mut __f: ScavengerWeakObjectsProcessor_ProcessWeakCells_Lambda_222,
    ) {
        __function___policy_func_fn_d878b::__function_ctor_Lambda_0_Lambda_ref_460_baa79(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_8b724(this: *mut Self, mut __f: SharedFunctionInfo_Lambda) {
        __function___policy_func_fn_d878b::__function_ctor_Lambda_0_Lambda_ref_460_e5154(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_a8e58(this: *mut Self) {
        __function___policy_func_fn_d878b::__function_dtor_9b4d7(&raw mut (*this).__f_);
    }
}

impl __Cr_function_703b7<*const __policy_storage, *mut CodeAssemblerState> {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_8ca9c(p1: *const Self) -> Self {
        Self { __f_: __policy_func::<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)>::__function_new___policy_func_fn_ref_127a0(&raw const (*p1).__f_) }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_52931(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut CodeAssemblerState)>::__function_dtor_083f3(
            &raw mut (*this).__f_,
        );
    }
}

impl __Cr_function_703b7<*const __policy_storage, *mut Node> {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_e7b62(p1: *const Self) -> Self {
        Self { __f_: __policy_func::<unsafe fn(*const __policy_storage, *mut Node)>::__function_new___policy_func_fn_ref_77b94(&raw const (*p1).__f_) }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_be4a0(this: *mut Self, mut __f: JSCallReducerAssembler_ctor_Lambda) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut Node)>::__function_ctor_Lambda_0_Lambda_ref_460_2f8f5(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_18f6d(
        this: *mut Self,
        mut __f: JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4063,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut Node)>::__function_ctor_Lambda_0_Lambda_ref_460_260f2(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_7df8d(
        this: *mut Self,
        mut __f: JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4085,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut Node)>::__function_ctor_Lambda_0_Lambda_ref_460_a6136(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_868ad(
        this: *mut Self,
        mut __f: JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4169,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut Node)>::__function_ctor_Lambda_0_Lambda_ref_460_9986c(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_eae83(
        this: *mut Self,
        mut __f: JSNativeContextSpecialization_BuildElementAccessForTypedArrayOrRabGsabTypedArray_Lambda_4336,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut Node)>::__function_ctor_Lambda_0_Lambda_ref_460_94e32(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ab987(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut Node)>::__function_dtor_ebd66(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_99a6c {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_91421(p1: *const Self) -> Self {
        Self {
            __f_: __function___policy_func_fn_9ed30::__function_new___policy_func_fn_ref_2017d(&raw const (*p1).__f_),
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_8c8b8(
        this: *mut Self,
        mut __f: TypeInferenceAnalysis_RefineTypesAfterBranch_Lambda_415,
    ) {
        __function___policy_func_fn_9ed30::__function_ctor_Lambda_0_Lambda_ref_460_3fe87(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_517a3(
        this: *mut Self,
        mut __f: TypeInferenceReducer_7c92_RefineTypesAfterBranch_Lambda_246,
    ) {
        __function___policy_func_fn_9ed30::__function_ctor_Lambda_0_Lambda_ref_460_19016(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_836a5(
        this: *mut Self,
        mut __f: TypeInferenceReducer_RefineTypesAfterBranch_Lambda_246<EmitProjectionReducer_511d>,
    ) {
        __function___policy_func_fn_9ed30::__function_ctor_Lambda_0_Lambda_ref_460_39713(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e91d8(this: *mut Self) {
        __function___policy_func_fn_9ed30::__function_dtor_d02df(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_a4d7b {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_98821(p1: *const Self) -> Self {
        Self {
            __f_: __function___policy_func_fn_3882b::__function_new___policy_func_fn_ref_be4a2(&raw const (*p1).__f_),
        }
    }

    #[inline]
    pub unsafe fn __Cr_dtor_78010(this: *mut Self) {
        __function___policy_func_fn_3882b::__function_dtor_1b521(&raw mut (*this).__f_);
    }
}

impl __Cr_function_703b7<*const __policy_storage, f64> {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_ad4a7(p1: *mut Self) -> Self {
        Self {
            __f_: __policy_func::<unsafe fn(*const __policy_storage, f64)>::__function_new___policy_func_fn_ref_a0b6e(
                &raw mut (*p1).__f_,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_deda5(
        this: *mut Self,
        mut __f: LazyCompileDispatcher_ScheduleIdleTaskFromAnyThread_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, f64)>::__function_ctor_Lambda_0_Lambda_ref_460_4cb71(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_5b2b6(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage, f64)>::__function_dtor_8e108(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_d6905 {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_cfb01(p1: *mut Self) -> Self {
        Self { __f_: __function___policy_func_fn_02537::__function_new___policy_func_fn_ref_f23f9(&raw mut (*p1).__f_) }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_07eba(this: *mut Self, mut __f: EscapeAnalysis_ctor_Lambda) {
        __function___policy_func_fn_02537::__function_ctor_Lambda_0_Lambda_ref_460_21139(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_e57b0(this: *mut Self) {
        __function___policy_func_fn_02537::__function_dtor_b85ce(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_a6b8c {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_ea003(
        this: *mut Self,
        mut __f: ScopeIterator_DeclaresLocals_Lambda,
    ) {
        __function___policy_func_fn_e11aa::__function_ctor_Lambda_0_Lambda_ref_460_c4624(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_f473f(
        this: *mut Self,
        mut __f: ScopeIterator_GetVariableInfo_Lambda,
    ) {
        __function___policy_func_fn_e11aa::__function_ctor_Lambda_0_Lambda_ref_460_6b1be(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_704af(this: *mut Self, mut __f: ScopeIterator_ScopeObject_Lambda) {
        __function___policy_func_fn_e11aa::__function_ctor_Lambda_0_Lambda_ref_460_e8e4a(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_ddd5a(this: *mut Self) {
        __function___policy_func_fn_e11aa::__function_dtor_7b00f(&raw mut (*this).__f_);
    }
}

impl __Cr_function_8eaa9<IsStaticFlag> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_d3a0c(this: *mut Self, mut __f: GetPrivateMembers_Lambda_292) {
        __function___policy_func_fn_9704c::__function_ctor_Lambda_0_Lambda_ref_460_785cc(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_aa9e1(this: *mut Self, mut __f: GetPrivateMembers_Lambda_295) {
        __function___policy_func_fn_9704c::__function_ctor_Lambda_0_Lambda_ref_460_cae65(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_0d472(this: *mut Self) {
        __function___policy_func_fn_9704c::__function_dtor_22cd0(&raw mut (*this).__f_);
    }
}

impl __Cr_function_8eaa9<*mut Tagged_HeapObject> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_4aaaf(
        this: *mut Self,
        mut __f: ScavengerCollector_CollectGarbage_Lambda_1873,
    ) {
        __function___policy_func_fn_aa9b1::__function_ctor_Lambda_0_Lambda_ref_460_287cb(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_8fbac(this: *mut Self) {
        __function___policy_func_fn_aa9b1::__function_dtor_5764d(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_0a5e4 {
    #[inline]
    pub unsafe fn ctor_fn_void(this: *mut Self, __f: Option<unsafe fn(VariableMode) -> bool>) {
        __function___policy_func_fn_9704c::__function_ctor_fn_0_fn_ref_460_9907f(&raw mut (*this).__f_, __f);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __function___policy_func_fn_9704c::__function_dtor_ba15c(&raw mut (*this).__f_);
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __args: VariableMode) -> bool {
        __function___policy_func_fn_9704c::__function_call_T_const_65c6f(&raw const (*this).__f_, __args)
    }
}

impl __Cr_function_8eaa9<*mut TopLevelLiveRange> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_46af6(
        this: *mut Self,
        mut __f: LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3366,
    ) {
        __function___policy_func_fn_b87aa::__function_ctor_Lambda_0_Lambda_ref_460_37ff2(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_69666(
        this: *mut Self,
        mut __f: LinearScanAllocator_ComputeStateFromManyPredecessors_Lambda_3369,
    ) {
        __function___policy_func_fn_b87aa::__function_ctor_Lambda_0_Lambda_ref_460_b84a2(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f0d19(this: *mut Self) {
        __function___policy_func_fn_b87aa::__function_dtor_16b4f(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_1fac5 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_df0ed(this: *mut Self, mut __f: FloatOperationTyper_Add_Lambda<64>) {
        __function___policy_func_fn_b275c::__function_ctor_Lambda_0_Lambda_ref_460_f0db2(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_a4ad9(
        this: *mut Self,
        mut __f: FloatOperationTyper_Subtract_Lambda<64>,
    ) {
        __function___policy_func_fn_b275c::__function_ctor_Lambda_0_Lambda_ref_460_fde79(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_60c95(
        this: *mut Self,
        mut __f: FloatOperationTyper_Multiply_Lambda<64>,
    ) {
        __function___policy_func_fn_b275c::__function_ctor_Lambda_0_Lambda_ref_460_52afb(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_325dc(
        this: *mut Self,
        mut __f: FloatOperationTyper_Divide_Lambda<64>,
    ) {
        __function___policy_func_fn_b275c::__function_ctor_Lambda_0_Lambda_ref_460_16d82(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_3a25c(this: *mut Self, mut __f: FloatOperationTyper_Min_Lambda<64>) {
        __function___policy_func_fn_b275c::__function_ctor_Lambda_0_Lambda_ref_460_1820d(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_b6ab4(this: *mut Self, mut __f: FloatOperationTyper_Max_Lambda<64>) {
        __function___policy_func_fn_b275c::__function_ctor_Lambda_0_Lambda_ref_460_c50b0(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_224b1(
        this: *mut Self,
        mut __f: FloatOperationTyper_Power_Lambda<64>,
    ) {
        __function___policy_func_fn_b275c::__function_ctor_Lambda_0_Lambda_ref_460_aadfa(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_14a8e(this: *mut Self) {
        __function___policy_func_fn_b275c::__function_dtor_29b83(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_8287d {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_9522d(this: *mut Self, mut __f: FloatOperationTyper_Add_Lambda<32>) {
        __function___policy_func_fn_01cd6::__function_ctor_Lambda_0_Lambda_ref_460_b576e(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_25ddc(
        this: *mut Self,
        mut __f: FloatOperationTyper_Subtract_Lambda<32>,
    ) {
        __function___policy_func_fn_01cd6::__function_ctor_Lambda_0_Lambda_ref_460_511a3(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_3bbb5(
        this: *mut Self,
        mut __f: FloatOperationTyper_Multiply_Lambda<32>,
    ) {
        __function___policy_func_fn_01cd6::__function_ctor_Lambda_0_Lambda_ref_460_95523(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_146b1(
        this: *mut Self,
        mut __f: FloatOperationTyper_Divide_Lambda<32>,
    ) {
        __function___policy_func_fn_01cd6::__function_ctor_Lambda_0_Lambda_ref_460_51324(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_1545c(this: *mut Self, mut __f: FloatOperationTyper_Min_Lambda<32>) {
        __function___policy_func_fn_01cd6::__function_ctor_Lambda_0_Lambda_ref_460_f9693(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_7f9b6(this: *mut Self, mut __f: FloatOperationTyper_Max_Lambda<32>) {
        __function___policy_func_fn_01cd6::__function_ctor_Lambda_0_Lambda_ref_460_d6fca(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_f65c4(
        this: *mut Self,
        mut __f: FloatOperationTyper_Power_Lambda<32>,
    ) {
        __function___policy_func_fn_01cd6::__function_ctor_Lambda_0_Lambda_ref_460_41549(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_fc267(this: *mut Self) {
        __function___policy_func_fn_01cd6::__function_dtor_79b55(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_0a004 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_36b14(this: *mut Self, mut __f: ToTemporalDurationRust_Lambda_2305) {
        __function___policy_func_fn_b9279::__function_ctor_Lambda_0_Lambda_ref_460_e008e(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_9c325(this: *mut Self) {
        __function___policy_func_fn_b9279::__function_dtor_94793(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_2711a {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_68ab0(this: *mut Self, mut __f: ToTemporalDurationRust_Lambda_2309) {
        __function___policy_func_fn_eca2b::__function_ctor_Lambda_0_Lambda_ref_460_ff6cc(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d655e(this: *mut Self) {
        __function___policy_func_fn_eca2b::__function_dtor_ec5db(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_775db {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_aa8f6(this: *mut Self, mut __f: ToTemporalInstant_Lambda_2402) {
        __function___policy_func_fn_caa37::__function_ctor_Lambda_0_Lambda_ref_460_1b2dc(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_570cf(this: *mut Self) {
        __function___policy_func_fn_caa37::__function_dtor_23168(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_6c840 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_479f6(this: *mut Self, mut __f: ToTemporalInstant_Lambda_2406) {
        __function___policy_func_fn_59ac6::__function_ctor_Lambda_0_Lambda_ref_460_d45c7(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_cdb9f(this: *mut Self) {
        __function___policy_func_fn_59ac6::__function_dtor_1ce0f(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_56624 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_3483d(this: *mut Self, mut __f: ToTemporalDate_Lambda_2640) {
        __function___policy_func_fn_8f017::__function_ctor_Lambda_0_Lambda_ref_460_a9855(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_a5718(this: *mut Self, mut __f: ToTemporalYearMonth_Lambda_2861) {
        __function___policy_func_fn_8f017::__function_ctor_Lambda_0_Lambda_ref_460_c88d7(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_6c4af(this: *mut Self, mut __f: ToTemporalMonthDay_Lambda_3138) {
        __function___policy_func_fn_8f017::__function_ctor_Lambda_0_Lambda_ref_460_220c8(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_14324(this: *mut Self) {
        __function___policy_func_fn_8f017::__function_dtor_65801(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_beb4f {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_70ad9(this: *mut Self, mut __f: ToTemporalDate_Lambda_2644) {
        __function___policy_func_fn_9d0bc::__function_ctor_Lambda_0_Lambda_ref_460_aa22d(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_f5f2c(this: *mut Self, mut __f: ToTemporalYearMonth_Lambda_2865) {
        __function___policy_func_fn_9d0bc::__function_ctor_Lambda_0_Lambda_ref_460_b36ac(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_244b7(this: *mut Self, mut __f: ToTemporalMonthDay_Lambda_3142) {
        __function___policy_func_fn_9d0bc::__function_ctor_Lambda_0_Lambda_ref_460_f12d2(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_95103(this: *mut Self) {
        __function___policy_func_fn_9d0bc::__function_dtor_5a688(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_edfd8 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_8302f(this: *mut Self, mut __f: ToTemporalDateTime_Lambda_2760) {
        __function___policy_func_fn_c5b02::__function_ctor_Lambda_0_Lambda_ref_460_bf854(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_58b98(this: *mut Self) {
        __function___policy_func_fn_c5b02::__function_dtor_7a18e(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_a0937 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_f5188(this: *mut Self, mut __f: ToTemporalDateTime_Lambda_2764) {
        __function___policy_func_fn_5ab61::__function_ctor_Lambda_0_Lambda_ref_460_c0f55(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_4d042(this: *mut Self) {
        __function___policy_func_fn_5ab61::__function_dtor_88e00(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_d9d6f {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_155ed(
        this: *mut Self,
        mut __f: ToTemporalZonedDateTime_Lambda_3024,
    ) {
        __function___policy_func_fn_ed4a0::__function_ctor_Lambda_0_Lambda_ref_460_c6cd2(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_31512(this: *mut Self) {
        __function___policy_func_fn_ed4a0::__function_dtor_9d9cc(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_d40d8 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_929c4(
        this: *mut Self,
        mut __f: ToTemporalZonedDateTime_Lambda_3029,
    ) {
        __function___policy_func_fn_681f1::__function_ctor_Lambda_0_Lambda_ref_460_f7e73(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_95b28(this: *mut Self) {
        __function___policy_func_fn_681f1::__function_dtor_19cdf(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_a7b04 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_5678b(this: *mut Self, mut __f: ToTemporalTime_Lambda_2508) {
        __function___policy_func_fn_046b9::__function_ctor_Lambda_0_Lambda_ref_460_f20a9(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_6fead(this: *mut Self) {
        __function___policy_func_fn_046b9::__function_dtor_7204f(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_86e41 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_72f4c(this: *mut Self, mut __f: ToTemporalTime_Lambda_2512) {
        __function___policy_func_fn_814d0::__function_ctor_Lambda_0_Lambda_ref_460_ebaec(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_25b1a(this: *mut Self) {
        __function___policy_func_fn_814d0::__function_dtor_8271c(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_b016a {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_8871f(
        this: *mut Self,
        mut __f: GetTemporalRelativeToOptionHandleUndefined_Lambda_3399,
    ) {
        __function___policy_func_fn_7b132::__function_ctor_Lambda_0_Lambda_ref_460_3ee18(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_1dc94(this: *mut Self) {
        __function___policy_func_fn_7b132::__function_dtor_7f4de(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_c0bde {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_b5023(
        this: *mut Self,
        mut __f: GetTemporalRelativeToOptionHandleUndefined_Lambda_3404,
    ) {
        __function___policy_func_fn_cf594::__function_ctor_Lambda_0_Lambda_ref_460_e2af7(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_daa89(this: *mut Self) {
        __function___policy_func_fn_cf594::__function_dtor_5ac45(&raw mut (*this).__f_);
    }
}

impl __Cr_function_7c2b3<Handle<Object>> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_1cafc(
        this: *mut Self,
        mut __f: AccessInfoFactory_ComputeAccessorDescriptorAccessInfo_Lambda,
    ) {
        __function___policy_func_fn_906ab::__function_ctor_Lambda_0_Lambda_ref_460_33fa9(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c0f6b(this: *mut Self) {
        __function___policy_func_fn_906ab::__function_dtor_a16a1(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_8e027 {
    #[inline]
    pub unsafe fn __Cr_ctor_fn_void_fn_647_abc7f(
        this: *mut Self,
        __f: Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<JSArray>>,
    ) {
        __function___policy_func_fn_cb8db::__function_ctor_fn_0_fn_ref_460_d1251(&raw mut (*this).__f_, __f);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_162b0(this: *mut Self) {
        __function___policy_func_fn_cb8db::__function_dtor_fe242(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_f0760 {
    #[inline]
    pub unsafe fn __Cr_ctor_fn_void_fn_647_003b1(
        this: *mut Self,
        __f: Option<unsafe fn(*mut Isolate, *const FormattedValue) -> MaybeDirectHandle<String_>>,
    ) {
        __function___policy_func_fn_ad77b::__function_ctor_fn_0_fn_ref_460_d23a7(&raw mut (*this).__f_, __f);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c442e(this: *mut Self) {
        __function___policy_func_fn_ad77b::__function_dtor_9261e(&raw mut (*this).__f_);
    }
}

impl __Cr_function_8eaa9<i32, Tagged_Smi> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_6a27d(
        this: *mut Self,
        mut __f: DeoptimizationLiteral_Read_Lambda_142,
    ) {
        __function___policy_func_fn_c8f54::__function_ctor_Lambda_0_Lambda_ref_460_d4f3d(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_5869a(this: *mut Self) {
        __function___policy_func_fn_c8f54::__function_dtor_57037(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_f9fd1 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_32eb6(
        this: *mut Self,
        mut __f: MachineLoweringReducer_d739_ReduceNewArray_Lambda,
    ) {
        __function___policy_func_fn_434d7::__function_ctor_Lambda_0_Lambda_ref_460_0e91b(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_bd74b(
        this: *mut Self,
        mut __f: MachineLoweringReducer_d739_ReduceDoubleArrayMinMax_Lambda,
    ) {
        __function___policy_func_fn_434d7::__function_ctor_Lambda_0_Lambda_ref_460_30e2c(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_d4ae5(
        this: *mut Self,
        mut __f: MachineLoweringReducer_d739_CreateSubstring_Lambda_2904,
    ) {
        __function___policy_func_fn_434d7::__function_ctor_Lambda_0_Lambda_ref_460_7084f(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_99baa(
        this: *mut Self,
        mut __f: MachineLoweringReducer_d739_CreateSubstring_Lambda_2915,
    ) {
        __function___policy_func_fn_434d7::__function_ctor_Lambda_0_Lambda_ref_460_d7384(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_9d91e(
        this: *mut Self,
        mut __f: MachineLoweringReducer_d739_ReduceStringLocaleCompareIntl_Lambda_3259,
    ) {
        __function___policy_func_fn_434d7::__function_ctor_Lambda_0_Lambda_ref_460_66a4c(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_0a25f(
        this: *mut Self,
        mut __f: TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5818,
    ) {
        __function___policy_func_fn_434d7::__function_ctor_Lambda_0_Lambda_ref_460_932ff(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_22a2d(
        this: *mut Self,
        mut __f: TurboshaftGraphBuildingInterface_ArrayCopy_Lambda_5837,
    ) {
        __function___policy_func_fn_434d7::__function_ctor_Lambda_0_Lambda_ref_460_526bd(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_d1093(
        this: *mut Self,
        mut __f: TurboshaftGraphBuildingInterface_ArrayFillImpl_Lambda,
    ) {
        __function___policy_func_fn_434d7::__function_ctor_Lambda_0_Lambda_ref_460_a9d65(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_f8b67(this: *mut Self) {
        __function___policy_func_fn_434d7::__function_dtor_cc07b(&raw mut (*this).__f_);
    }
}

impl __Cr_function_7c2b3<*mut BasicBlock> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_021bc(
        this: *mut Self,
        mut __f: MaglevGraphBuilder_VisitJumpLoop_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> *mut BasicBlock>::__function_ctor_Lambda_0_Lambda_ref_460_f163d(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_72f17(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage) -> *mut BasicBlock>::__function_dtor_15ca5(
            &raw mut (*this).__f_,
        );
    }
}

impl __Cr_function_fn_1f131 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_258ae(this: *mut Self, mut __f: Debug_ClearAllBreakPoints_Lambda) {
        __function___policy_func_fn_41bc2::__function_ctor_Lambda_0_Lambda_ref_460_fe6f6(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_1a549(
        this: *mut Self,
        mut __f: Debug_RemoveAllCoverageInfos_Lambda,
    ) {
        __function___policy_func_fn_41bc2::__function_ctor_Lambda_0_Lambda_ref_460_fd8e8(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_15023(this: *mut Self, mut __f: Debug_ClearAllDebuggerHints_Lambda) {
        __function___policy_func_fn_41bc2::__function_ctor_Lambda_0_Lambda_ref_460_9ba26(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2e379(this: *mut Self) {
        __function___policy_func_fn_41bc2::__function_dtor_6ea99(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_e5c12 {
    #[inline]
    pub unsafe fn ctor_fn_void(this: *mut Self, __f: Option<unsafe fn(*mut Heap, usize, usize, bool)>) {
        __function___policy_func_fn_d789a::__function_ctor_fn_0_fn_ref_460_095dc(&raw mut (*this).__f_, __f);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b19a9(this: *mut Self) {
        __function___policy_func_fn_d789a::__function_dtor_4a076(&raw mut (*this).__f_);
    }
}

impl __Cr_function_703b7<*const __policy_storage, *mut Isolate_PromiseHandler> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_be29c(this: *mut Self, mut __f: Debug_OnException_Lambda) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut Isolate_PromiseHandler)>::__function_ctor_Lambda_0_Lambda_ref_460_96aea(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_b2697(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut Isolate_PromiseHandler)>::__function_dtor_1f53d(
            &raw mut (*this).__f_,
        );
    }
}

impl __Cr_function_fn_be4d5 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_27b48(
        this: *mut Self,
        mut __f: BaselineCompiler_VisitToBooleanLogicalNot_Lambda,
    ) {
        __function___policy_func_fn_5a0dd::__function_ctor_Lambda_0_Lambda_ref_460_9a9b5(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_a8be3(
        this: *mut Self,
        mut __f: BaselineCompiler_VisitLogicalNot_Lambda,
    ) {
        __function___policy_func_fn_5a0dd::__function_ctor_Lambda_0_Lambda_ref_460_4b188(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_041f1(
        this: *mut Self,
        mut __f: BaselineCompiler_TryEmitInlineSmiCompare_16_642_636_Lambda,
    ) {
        __function___policy_func_fn_5a0dd::__function_ctor_Lambda_0_Lambda_ref_460_0ded9(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_79502(
        this: *mut Self,
        mut __f: BaselineCompiler_TryEmitInlineSmiCompare_19_668_657_Lambda,
    ) {
        __function___policy_func_fn_5a0dd::__function_ctor_Lambda_0_Lambda_ref_460_eb84b(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_89acd(
        this: *mut Self,
        mut __f: BaselineCompiler_TryEmitInlineSmiCompare_18_660_655_Lambda,
    ) {
        __function___policy_func_fn_5a0dd::__function_ctor_Lambda_0_Lambda_ref_460_6f8e9(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_21efa(
        this: *mut Self,
        mut __f: BaselineCompiler_TryEmitInlineSmiCompare_21_672_658_Lambda,
    ) {
        __function___policy_func_fn_5a0dd::__function_ctor_Lambda_0_Lambda_ref_460_e05f8(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_2a47a(
        this: *mut Self,
        mut __f: BaselineCompiler_TryEmitInlineSmiCompare_17_652_645_Lambda,
    ) {
        __function___policy_func_fn_5a0dd::__function_ctor_Lambda_0_Lambda_ref_460_61df4(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_6a286(
        this: *mut Self,
        mut __f: BaselineCompiler_TryEmitInlineSmiCompare_20_664_656_Lambda,
    ) {
        __function___policy_func_fn_5a0dd::__function_ctor_Lambda_0_Lambda_ref_460_505c7(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_ed906(
        this: *mut Self,
        mut __f: BaselineCompiler_VisitTestReferenceEqual_Lambda,
    ) {
        __function___policy_func_fn_5a0dd::__function_ctor_Lambda_0_Lambda_ref_460_4e448(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_50275(
        this: *mut Self,
        mut __f: BaselineCompiler_VisitTestNull_Lambda,
    ) {
        __function___policy_func_fn_5a0dd::__function_ctor_Lambda_0_Lambda_ref_460_10d4a(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_45cef(
        this: *mut Self,
        mut __f: BaselineCompiler_VisitTestUndefined_Lambda,
    ) {
        __function___policy_func_fn_5a0dd::__function_ctor_Lambda_0_Lambda_ref_460_b08f7(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_32d2c(this: *mut Self) {
        __function___policy_func_fn_5a0dd::__function_dtor_363a0(&raw mut (*this).__f_);
    }
}

impl __Cr_function_fn_b4b16 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_cad50(
        this: *mut Self,
        mut __f: PromiseBuiltinReducerAssembler_ReducePromiseConstructor_Lambda_2934,
    ) {
        __function___policy_func_fn_ee7a8::__function_ctor_Lambda_0_Lambda_ref_460_a3307(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2fc98(this: *mut Self) {
        __function___policy_func_fn_ee7a8::__function_dtor_2e178(&raw mut (*this).__f_);
    }
}

impl __Cr_function_703b7<*const __policy_storage, *mut TNode_Number> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_90c15(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ReduceStringPrototypeStartsWith_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut TNode_Number)>::__function_ctor_Lambda_0_Lambda_ref_460_72f11(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_a3f77(
        this: *mut Self,
        mut __f: JSCallReducerAssembler_ReduceStringPrototypeEndsWith_Lambda_1190,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut TNode_Number)>::__function_ctor_Lambda_0_Lambda_ref_460_a95e4(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_f2293(
        this: *mut Self,
        mut __f: IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeForEach_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut TNode_Number)>::__function_ctor_Lambda_0_Lambda_ref_460_12b1a(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_81294(
        this: *mut Self,
        mut __f: IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1842,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut TNode_Number)>::__function_ctor_Lambda_0_Lambda_ref_460_52e3e(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_52478(
        this: *mut Self,
        mut __f: IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeSort_Lambda_1982,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut TNode_Number)>::__function_ctor_Lambda_0_Lambda_ref_460_74f5c(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_0a8e9(
        this: *mut Self,
        mut __f: IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeReduce_Lambda_2143,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut TNode_Number)>::__function_ctor_Lambda_0_Lambda_ref_460_7c359(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_fe9a3(
        this: *mut Self,
        mut __f: IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeMap_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut TNode_Number)>::__function_ctor_Lambda_0_Lambda_ref_460_8eddf(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_eed5f(
        this: *mut Self,
        mut __f: IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeFind_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut TNode_Number)>::__function_ctor_Lambda_0_Lambda_ref_460_94df3(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_cfaec(
        this: *mut Self,
        mut __f: IteratingArrayBuiltinReducerAssembler_ReduceArrayPrototypeEverySome_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut TNode_Number)>::__function_ctor_Lambda_0_Lambda_ref_460_35e38(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_5be64(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut TNode_Number)>::__function_dtor_7a3c6(
            &raw mut (*this).__f_,
        );
    }
}

impl __Cr_function_fn_ecf85 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_9863b(this: *mut Self, mut __f: GetPrivateMembers_Lambda_314) {
        __function___policy_func_fn_9687a::__function_ctor_Lambda_0_Lambda_ref_460_fd151(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_f9563(this: *mut Self, mut __f: GetPrivateMembers_Lambda_359) {
        __function___policy_func_fn_9687a::__function_ctor_Lambda_0_Lambda_ref_460_b766b(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_d209c(this: *mut Self) {
        __function___policy_func_fn_9687a::__function_dtor_d000d(&raw mut (*this).__f_);
    }

    #[inline]
    pub unsafe fn call_VariableMode(
        this: *const Self,
        __args: VariableMode,
        mut __args_2: Handle<String_>,
        mut __args_3: Handle<Object>,
    ) {
        __function___policy_func_fn_9687a::__function_call_T_T_T_const_19aef(
            &raw const (*this).__f_,
            __args,
            &raw mut __args_2,
            &raw mut __args_3,
        );
    }
}

impl __Cr_function_703b7<*const __policy_storage, *mut LiveRange> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_347bf(
        this: *mut Self,
        mut __f: LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3439,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut LiveRange)>::__function_ctor_Lambda_0_Lambda_ref_460_ac428(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_81279(
        this: *mut Self,
        mut __f: LinearScanAllocator_UpdateDeferredFixedRanges_Lambda_call_Lambda_3452,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut LiveRange)>::__function_ctor_Lambda_0_Lambda_ref_460_4b08b(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_fe8aa(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut LiveRange)>::__function_dtor_2bd96(
            &raw mut (*this).__f_,
        );
    }
}

impl __Cr_function_fn_8ffb0 {
    #[inline]
    pub unsafe fn ctor_Lambda_void(this: *mut Self, mut __f: Interpreter_Initialize_Lambda) {
        __function___policy_func_fn_5e0b1::__function_ctor_Lambda_0_Lambda_ref_460_2d8d0(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __function___policy_func_fn_5e0b1::__function_dtor_efbe3(&raw mut (*this).__f_);
    }

    #[inline]
    pub unsafe fn call(this: *const Self, __args: Bytecode, __args_2: OperandScale) {
        __function___policy_func_fn_5e0b1::__function_call_T_T_const_7fb29(&raw const (*this).__f_, __args, __args_2);
    }
}

impl __Cr_function_703b7<*const __policy_storage, *mut InspectedContext> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_6b378(
        this: *mut Self,
        mut __f: V8InspectorSessionImpl_discardInjectedScripts_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut InspectedContext)>::__function_ctor_Lambda_0_Lambda_ref_460_496aa(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_0c03d(
        this: *mut Self,
        mut __f: V8InspectorSessionImpl_releaseObjectGroup_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut InspectedContext)>::__function_ctor_Lambda_0_Lambda_ref_460_4716e(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_1ac3b(
        this: *mut Self,
        mut __f: V8InspectorSessionImpl_setCustomObjectFormatterEnabled_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut InspectedContext)>::__function_ctor_Lambda_0_Lambda_ref_460_82a68(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_beff5(
        this: *mut Self,
        mut __f: V8InspectorSessionImpl_reportAllContexts_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut InspectedContext)>::__function_ctor_Lambda_0_Lambda_ref_460_ea0ca(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_6d285(
        this: *mut Self,
        mut __f: V8RuntimeAgentImpl_addBinding_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut InspectedContext)>::__function_ctor_Lambda_0_Lambda_ref_460_accaf(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_abd10(this: *mut Self, mut __f: V8RuntimeAgentImpl_restore_Lambda) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut InspectedContext)>::__function_ctor_Lambda_0_Lambda_ref_460_f0b02(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_f8c66(this: *mut Self, mut __f: V8RuntimeAgentImpl_reset_Lambda) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut InspectedContext)>::__function_ctor_Lambda_0_Lambda_ref_460_56c70(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_617f0(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut InspectedContext)>::__function_dtor_d4f02(
            &raw mut (*this).__f_,
        );
    }
}

impl __Cr_function_703b7<*const __policy_storage, *mut V8InspectorSessionImpl> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_37991(
        this: *mut Self,
        mut __f: V8ConsoleMessageStorage_addMessage_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>::__function_ctor_Lambda_0_Lambda_ref_460_579a0(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_ab785(
        this: *mut Self,
        mut __f: V8ConsoleMessageStorage_clear_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>::__function_ctor_Lambda_0_Lambda_ref_460_1312e(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_05020(this: *mut Self, mut __f: V8Console_Profile_Lambda) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>::__function_ctor_Lambda_0_Lambda_ref_460_89bae(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_b69ce(this: *mut Self, mut __f: V8Console_ProfileEnd_Lambda) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>::__function_ctor_Lambda_0_Lambda_ref_460_d1201(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_03b0f(this: *mut Self, mut __f: V8Debugger_disable_Lambda) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>::__function_ctor_Lambda_0_Lambda_ref_460_3f6b9(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_3ecc7(
        this: *mut Self,
        mut __f: V8Debugger_captureStackTrace_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>::__function_ctor_Lambda_0_Lambda_ref_460_f2550(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_a5c2d(
        this: *mut Self,
        mut __f: V8Debugger_quitMessageLoopIfAgentsFinishedInstrumentation_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>::__function_ctor_Lambda_0_Lambda_ref_460_5a4cb(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_f6856(
        this: *mut Self,
        mut __f: V8Debugger_handleProgramBreak_Lambda_528,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>::__function_ctor_Lambda_0_Lambda_ref_460_1b1b7(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_c1e3b(
        this: *mut Self,
        mut __f: V8Debugger_handleProgramBreak_Lambda_552,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>::__function_ctor_Lambda_0_Lambda_ref_460_93ef8(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_bd440(
        this: *mut Self,
        mut __f: V8Debugger_handleProgramBreak_Lambda_564,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>::__function_ctor_Lambda_0_Lambda_ref_460_736d9(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_1da66(
        this: *mut Self,
        mut __f: V8Debugger_handleProgramBreak_Lambda_574,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>::__function_ctor_Lambda_0_Lambda_ref_460_fbe7f(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_ed747(this: *mut Self, mut __f: V8Debugger_ScriptCompiled_Lambda) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>::__function_ctor_Lambda_0_Lambda_ref_460_a357a(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_afa06(
        this: *mut Self,
        mut __f: V8Debugger_BreakOnInstrumentation_Lambda_670,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>::__function_ctor_Lambda_0_Lambda_ref_460_e003f(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_c4b59(
        this: *mut Self,
        mut __f: V8Debugger_BreakOnInstrumentation_Lambda_680,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>::__function_ctor_Lambda_0_Lambda_ref_460_98379(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_8d546(
        this: *mut Self,
        mut __f: V8Debugger_BreakOnInstrumentation_Lambda_699,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>::__function_ctor_Lambda_0_Lambda_ref_460_b9f85(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_4ab85(
        this: *mut Self,
        mut __f: V8Debugger_IsFunctionBlackboxed_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>::__function_ctor_Lambda_0_Lambda_ref_460_3d0da(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_2053c(this: *mut Self, mut __f: V8Debugger_ShouldBeSkipped_Lambda) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>::__function_ctor_Lambda_0_Lambda_ref_460_25b34(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_02704(
        this: *mut Self,
        mut __f: V8Debugger_ShouldEnterFunction_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>::__function_ctor_Lambda_0_Lambda_ref_460_ab6b4(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_629ea(
        this: *mut Self,
        mut __f: V8InspectorImpl_contextCreated_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>::__function_ctor_Lambda_0_Lambda_ref_460_9abda(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_c3d56(
        this: *mut Self,
        mut __f: V8InspectorImpl_contextCollected_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>::__function_ctor_Lambda_0_Lambda_ref_460_e22c4(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_0712c(
        this: *mut Self,
        mut __f: V8InspectorImpl_resetContextGroup_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>::__function_ctor_Lambda_0_Lambda_ref_460_569a7(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_be8f3(
        this: *mut Self,
        mut __f: V8RuntimeAgentImpl_bindingCallback_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>::__function_ctor_Lambda_0_Lambda_ref_460_cf8d2(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_43fc8(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage, *mut V8InspectorSessionImpl)>::__function_dtor_6ef64(
            &raw mut (*this).__f_,
        );
    }
}

impl __Cr_function_8eaa9<usize, *mut rt::c_void> {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_1322b(this: *mut Self, mut __f: BackingStore_Allocate_Lambda) {
        __function___policy_func_fn_adad2::__function_ctor_Lambda_0_Lambda_ref_460_0243b(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_c5e3f(this: *mut Self) {
        __function___policy_func_fn_adad2::__function_dtor_3ab07(&raw mut (*this).__f_);
    }
}

impl __Cr_function_7c2b3<bool> {
    #[inline]
    pub unsafe fn __Cr_dtor_4fd86(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage) -> bool>::__function_dtor_095ed(&raw mut (*this).__f_);
    }
}

#[inline]
pub unsafe fn swap_void_i32_37fb(__x: *mut __Cr_function_fn_90cbb, __y: *mut __Cr_function_fn_90cbb) {
    __Cr_function_fn_90cbb::swap(__x, __y);
}

#[inline]
pub unsafe fn swap_void(__x: *mut __Cr_function_fn_d0930, __y: *mut __Cr_function_fn_d0930) {
    __Cr_function_fn_d0930::swap(__x, __y);
}
