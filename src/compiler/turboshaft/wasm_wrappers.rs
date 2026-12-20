// Copyright 2024 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-wrappers-inl.h, src/compiler/turboshaft/wasm-wrappers.cc, src/compiler/turboshaft/wasm-wrappers.h

use crate::builtin_definitions::builtin;
use crate::include::v8_fast_api_calls::CFunctionInfo;
use crate::include::v8_internal::Is64;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::tuple::tuple;
use crate::src::base::bit_field::{
    BitField_bool_1_1, BitField_bool_2_1, BitField_bool_3_1, BitField_bool_5_1, BitField_bool_6_1,
};
use crate::src::base::functional::function_ref::base_FunctionRef_fn_5e21f;
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, CmpGEImpl_usize_i32, FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage,
};
use crate::src::base::small_vector::{
    SmallVector_OpIndex_1, SmallVector_OpIndex_16, SmallVector_OpIndex_8, SmallVector_RegisterRepresentation_2,
};
use crate::src::base::strong_alias::{CanThrow, JSDispatchHandle, LazyDeoptOnThrow, SharedFlag};
use crate::src::base::vector::{
    VectorOf_SmallVector_OpIndex_16_ref, VectorOf_SmallVector_OpIndex_1_ref, VectorOf_SmallVector_OpIndex_8_ref,
    VectorOf_Vector_OpIndex_ref, VectorOf_e655, Vector_OpIndex, Vector_const_OpIndex,
    base_VectorOf_OpIndex_array_ref_OpIndex_array_ref_256_dcaa9,
};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::bailout_reason::{AbortReason, abort_reason};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    CallTrampolineDescriptor, IterableToFixedArrayForWasmDescriptor, StaticCallInterfaceDescriptor_e767,
    WasmFXReturnDescriptor, WasmFloat32ToNumberDescriptor, WasmFloat64ToTaggedDescriptor,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::{
    FixedSizeSignature_MachineType, FixedSizeSignature_MachineType_1, FixedSizeSignature_MachineType_1_1,
    FixedSizeSignature_MachineType_1_2, MachineSignature, Signature_CanonicalValueType,
};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::common::globals::{
    JSParameterCount, branch_hint, kContiguousReadOnlyReservationSize, kDoubleAlignment, kPlaceholderDispatchHandle_,
    kStackLimitSlackForDeoptimizationInBytes, kSystemPointerSize, kTaggedSize, kWeakHeapObjectMask, stub_call_mode,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::stack_check_kind;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::simplified_operator::FastApiCallFunction;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_531a, AssemblerOpInterface_531a_ControlFlowHelper_IfState, AssemblerOpInterface_5af8,
    AssemblerOpInterface_5af8_ControlFlowHelper_IfState, Assembler_3cdf, Assembler_GraphVisitor_242c,
    CatchScopeImpl_10fa, ConditionWithHint, Label, LabelBase_0, LabelBase_0_HeapObject, LabelBase_0_Object,
    Label_HeapObject, Label_Object, ScopedVar_Float32_23b4, ScopedVar_Float32_5e7f, ScopedVar_Float64_1dd7,
    ScopedVar_Float64_c933, ScopedVar_Number_2c74, ScopedVar_Number_7162, ScopedVar_Object_151d, ScopedVar_Object_d565,
    ScopedVar_Word32_bfb1, ScopedVar_Word32_e058, ScopedVar_Word64_6f5f, SuppressUnusedWarning, Var_Float32_76c0,
    Var_Float32_c488, Var_Float64_2448, Var_Float64_d2c3, Var_Number_6525, Var_Number_abfe, Var_Object_84bb,
    Var_Object_a6fe, Var_Word32_1714, Var_Word32_56bb, Var_Word64_4298,
};
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{
    ConstOrV_Float32_f32, ConstOrV_Float64_f64, ConstOrV_Word32_u32, ConstOrV_Word64_usize, OpIndex, OptionalOpIndex,
    OptionalV_Any, OptionalV_EagerFrameState, OptionalV_LazyFrameState, OptionalV_WasmInternalFunction, V_Any,
    V_CallTarget, V_Context, V_EagerFrameState, V_ExposedTrustedObject, V_FixedArray, V_Float32, V_Float64,
    V_HeapNumber, V_HeapObject, V_JSArray, V_JSFunction, V_JSPrimitive, V_LazyFrameState, V_Map, V_MaybeObject,
    V_Number, V_Object, V_SharedFunctionInfo, V_Smi, V_Tuple_Word32_Any, V_Undefined, V_WasmCustomMap, V_WasmFuncRef,
    V_WasmFunctionData, V_WasmImportData, V_WasmInternalFunction, V_WasmTrustedInstanceData, V_Word32, V_Word64,
};
use crate::src::compiler::turboshaft::operations::{
    FastApiCallOp, FastApiCallParameters, LoadOp_Kind, OpEffects, SupportedOperations, TSCallDescriptor,
    convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::turboshaft::wasm_in_js_inlining_reducer::WasmInJSInliningReducer_25a5;
use crate::src::compiler::wasm_call_descriptors::WasmCallDescriptors;
use crate::src::compiler::wasm_compiler_definitions::{GetWasmCallDescriptor_CanonicalValueType, kWasmIndirectFunction};
use crate::src::compiler::write_barrier_kind::{kFullWriteBarrier, kNoWriteBarrier};
use crate::src::copies::base::flags::{Flags_Property_u8, base_Flags_Flag_u32_e813d, op_and_Flags_Property_u8_ref_Property};
use crate::src::copies::base::logging::CmpLTImpl_usize_u16;
use crate::src::copies::include::v8_internal::TrustedPointerTagRange;
use crate::src::copies::lib::__memory::allocator::allocator_OpIndex;
use crate::src::copies::lib::__optional::optional::{
    __optional_storage_base_WasmInlinedFunctionData, optional_DisallowSandboxAccess, optional_WasmInlinedFunctionData,
};
use crate::src::copies::lib::__utility::pair::{
    get_0_V_Word32_03e2, get_0_V_Word64_V_Word64, get_0_i32_i32, get_1_V_Word32_99a5, get_1_V_Word64_V_Word64,
    get_1_i32_i32, pair_V_Word32_V_ExposedTrustedObject,
};
use crate::src::copies::lib::initializer_list::{initializer_list_OpIndex, initializer_list_const_OpIndex};
use crate::src::copies::lib::tuple::{
    get_0_bool_1102, get_0_bool_V_HeapObject, get_0_bool_V_Object, get_1_bool_V_HeapObject, get_1_bool_V_Object,
    tuple_V_HeapObject, tuple_V_Object,
};
use crate::src::deoptimizer::deoptimize_reason::deoptimize_reason;
use crate::src::execution::frame_constants::TypedFrameConstants;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::isolate_field_id;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::gen_::intl_wasm::interface_descriptors::{
    WasmAllocateJSArrayDescriptor, WasmInt32ToHeapNumberDescriptor, WasmInternalFunctionCreateExternalDescriptor,
    WasmRethrowExplicitContextDescriptor, WasmTaggedNonSmiToInt32Descriptor, WasmTaggedToFloat64Descriptor,
};
use crate::src::handles::handles::{
    DirectHandle_JSReceiver, DirectHandle_WasmInternalFunction, Handle_SharedFunctionInfo, Handle_WasmInternalFunction,
};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::casting::{
    Cast_JSBoundFunction_be18, Cast_JSFunction_JSCallable_Tagged, Cast_JSFunction_JSReceiver_Tagged,
};
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::IsJSBoundFunction_Tagged_HeapObject;
use crate::src::objects::instance_type::{
    FIRST_NONSTRING_TYPE, HEAP_NUMBER_TYPE, InstanceType, WASM_ARRAY_TYPE, WASM_CUSTOM_MAP_TYPE,
    WASM_CUSTOM_MAP_WRAPPER_TYPE, WASM_FUNC_REF_TYPE, WASM_STRUCT_TYPE,
};
use crate::src::objects::js_function::{JSBoundFunction, JSFunction};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_JSFunction;
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::runtime::runtime::Runtime;
use crate::src::sandbox::trusted_pointer_tag::{
    kTrustedPointerNullTag, kWasmCapiFunctionDataTrustedPointerTag, kWasmExportedFunctionDataTrustedPointerTag,
    kWasmTrustedInstanceDataTrustedPointerTag,
};
use crate::src::wasm::canonical_types::{GetTypeCanonicalizer, TypeCanonicalizer};
use crate::src::wasm::module_instantiate::{ImportCallKind, Suspend, WrapperCompilationInfo, import_call_kind, kSuspend};
use crate::src::wasm::stacks::{
    GetBufferSizeAndAlignmentFor_CanonicalValueType, IterateWasmFXArgBuffer_CanonicalValueType, StackMemory,
};
use crate::src::wasm::turboshaft_graph_interface::{WasmGraphBuilderBase_9559, WasmGraphBuilderBase_e0c4};
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalValueType, generic_kind, kWasmExternRef, kWasmSharedExternRef, numeric_kind, ref_type_kind,
};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_constants::{
    kArgumentsBuffer, kCEntryFp, kCodeEntry, kInt31MaxValue, kInt31MinValue, kMinimumSupertypeArraySize, kObjectRef,
};
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_objects::{
    WasmCapiFunctionData, WasmCustomMap, WasmCustomMapWrapper, WasmFunctionData, WasmImportData, WasmInstanceObject,
    WasmInternalFunction, WasmSuspenderObject, WasmTypeInfo,
};
use crate::src::wasm::wasm_opcodes::IsJSCompatibleSignature;
use crate::src::wasm::wasm_subtyping::IsSubtypeOf;
use crate::src::zone::zone::Zone;
use std::mem::offset_of;

impl WasmWrapperTSGraphBuilder_f352 {
    pub unsafe fn AbortIfNot(this: *mut Self, condition: V_Word32, abort_reason: AbortReason) {
        if !FlagValues::debug_code.to_bool() {
            return;
        }
        {
            let mut state = rt::room!(AssemblerOpInterface_5af8_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_5af8::ControlFlowHelper_EndIf(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindIfNot(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(condition, branch_hint::kNone),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    let message_id = AssemblerOpInterface_5af8::NumberConstant(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        abort_reason as i32 as f64,
                    );
                    AssemblerOpInterface_5af8::WasmCallRuntime(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        Assembler_3cdf::phase_zone(WasmGraphBuilderBase_e0c4::Asm(
                            this as *mut WasmGraphBuilderBase_e0c4,
                        )),
                        Runtime::kAbort,
                        initializer_list_const_OpIndex {
                            __begin_: &[message_id.base] as *const [OpIndex; 1] as *const OpIndex,
                            __size_: 1,
                        },
                        AssemblerOpInterface_5af8::NoContextConstant(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                        ),
                        CanThrow::new(true),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_5af8::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }
}

impl WasmWrapperTSGraphBuilder_7f7d {
    pub unsafe fn BuildChangeInt32ToNumber(this: *mut Self, value: V_Word32) -> V_Number {
        // When inlining into JS, emit a "high-level" JS conversion to allow
        // further optimizations. These are lowered in the MachineLoweringPhase
        // in the JS pipeline.
        if (*this).is_inlining_into_js_ {
            return AssemblerOpInterface_531a::ConvertInt32ToNumber(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                value,
            );
        }
        // We expect most integers at runtime to be Smis, so it is important for
        // wrapper performance that Smi conversion be inlined.
        // Double value to test if value can be a Smi, and if so, to convert it.
        let add = AssemblerOpInterface_531a::Int32AddCheckOverflow(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(value),
            ConstOrV_Word32_u32::new_Word32(value),
        );
        let ovf = AssemblerOpInterface_531a::Projection_1_Word32_Word32(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            add,
        );
        let mut result = rt::room!(ScopedVar_Number_7162);
        ScopedVar_Number_7162::ctor(&raw mut result, this, V_Number::new_OpIndex(OpIndex::Invalid()));
        let _result = rt::guard(&raw mut result);
        {
            let mut state = rt::room!(AssemblerOpInterface_531a_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_531a::ControlFlowHelper_EndIf(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_531a::ControlFlowHelper_BindIfNot(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(ovf, branch_hint::kFalse),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    // If it didn't overflow, the result is {2 * value} as pointer-sized
                    // value.
                    Var_Number_abfe::op_assign(
                        &raw mut result.base,
                        V_Number::new_Smi(AssemblerOpInterface_531a::BitcastWord32ToSmi(
                            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                .base_GraphVisitor_6ba4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            AssemblerOpInterface_531a::Projection_0_Word32_Word32(
                                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                    .base_GraphVisitor_6ba4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                add,
                            ),
                        )),
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface_531a::ControlFlowHelper_BindElse(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    // Otherwise, call builtin, to convert to a HeapNumber.
                    Var_Number_abfe::op_assign(
                        &raw mut result.base,
                        V_Number::new_OpIndex(Self::CallBuiltin_aaae(
                            this,
                            builtin::WasmInt32ToHeapNumber,
                            Flags_Property_u8::new_Property(Operator::kNoProperties),
                            value,
                        )),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_531a::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        Var_Number_abfe::to_V_Number_Number(&raw const result.base)
    }
}

impl WasmWrapperTSGraphBuilder_f352 {
    pub unsafe fn BuildChangeInt32ToNumber(this: *mut Self, value: V_Word32) -> V_Number {
        // When inlining into JS, emit a "high-level" JS conversion to allow
        // further optimizations. These are lowered in the MachineLoweringPhase
        // in the JS pipeline.
        if (*this).is_inlining_into_js_ {
            return AssemblerOpInterface_5af8::ConvertInt32ToNumber(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                value,
            );
        }
        // We expect most integers at runtime to be Smis, so it is important for
        // wrapper performance that Smi conversion be inlined.
        // Double value to test if value can be a Smi, and if so, to convert it.
        let add = AssemblerOpInterface_5af8::Int32AddCheckOverflow(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(value),
            ConstOrV_Word32_u32::new_Word32(value),
        );
        let ovf = AssemblerOpInterface_5af8::Projection_1_Word32_Word32(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            add,
        );
        let mut result = rt::room!(ScopedVar_Number_2c74);
        ScopedVar_Number_2c74::ctor(&raw mut result, this, V_Number::new_OpIndex(OpIndex::Invalid()));
        let _result = rt::guard(&raw mut result);
        {
            let mut state = rt::room!(AssemblerOpInterface_5af8_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_5af8::ControlFlowHelper_EndIf(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindIfNot(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(ovf, branch_hint::kFalse),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    // If it didn't overflow, the result is {2 * value} as pointer-sized
                    // value.
                    Var_Number_6525::op_assign(
                        &raw mut result.base,
                        V_Number::new_Smi(AssemblerOpInterface_5af8::BitcastWord32ToSmi(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            AssemblerOpInterface_5af8::Projection_0_Word32_Word32(
                                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                add,
                            ),
                        )),
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindElse(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    // Otherwise, call builtin, to convert to a HeapNumber.
                    Var_Number_6525::op_assign(
                        &raw mut result.base,
                        V_Number::new_OpIndex(Self::CallBuiltin_87bd(
                            this,
                            builtin::WasmInt32ToHeapNumber,
                            Flags_Property_u8::new_Property(Operator::kNoProperties),
                            value,
                        )),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_5af8::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        Var_Number_6525::to_V_Number_Number(&raw const result.base)
    }
}

impl WasmWrapperTSGraphBuilder_7f7d {
    pub unsafe fn BuildToJSFunctionRef(this: *mut Self, ret_: V_WasmFuncRef, context: V_Context) -> V_Object {
        let internal = WasmGraphBuilderBase_9559::LoadInternalFunctionFromFuncRef(
            this as *mut WasmGraphBuilderBase_9559,
            ret_,
            LoadOp_Kind::TaggedBase().Immutable(),
        );
        let maybe_external = V_Object::new_OpIndex(AssemblerOpInterface_531a::Load(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            internal.base,
            LoadOp_Kind::TaggedBase(),
            MemoryRepresentation::TaggedPointer(),
            offset_of!(WasmInternalFunction, external_) as i32,
        ));
        let mut result = rt::room!(ScopedVar_Object_d565);
        ScopedVar_Object_d565::ctor(&raw mut result, this, V_Object::new_OpIndex(OpIndex::Invalid()));
        let _result = rt::guard(&raw mut result);
        {
            let mut state = rt::room!(AssemblerOpInterface_531a_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_531a::ControlFlowHelper_EndIf(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_531a::ControlFlowHelper_BindIf(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_531a::TaggedEqual(
                                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                    .base_GraphVisitor_6ba4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                V_MaybeObject::new_Object(maybe_external),
                                V_MaybeObject::new_Undefined(AssemblerOpInterface_531a::LoadRoot_0(
                                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                        .base_GraphVisitor_6ba4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                )),
                            ),
                            branch_hint::kNone,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    Var_Object_84bb::op_assign(
                        &raw mut result.base,
                        V_Object::new_OpIndex(Self::CallBuiltin_1864(
                            this,
                            builtin::WasmInternalFunctionCreateExternal,
                            Flags_Property_u8::new_Property(Operator::kNoProperties),
                            internal,
                            context,
                        )),
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface_531a::ControlFlowHelper_BindElse(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    Var_Object_84bb::op_assign(&raw mut result.base, maybe_external);
                }
                if bound != 0 {
                    AssemblerOpInterface_531a::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        Var_Object_84bb::to_V_Object_Object(&raw const result.base)
    }
}

impl WasmWrapperTSGraphBuilder_f352 {
    pub unsafe fn BuildToJSFunctionRef(this: *mut Self, ret_: V_WasmFuncRef, context: V_Context) -> V_Object {
        let internal = WasmGraphBuilderBase_e0c4::LoadInternalFunctionFromFuncRef(
            this as *mut WasmGraphBuilderBase_e0c4,
            ret_,
            LoadOp_Kind::TaggedBase().Immutable(),
        );
        let maybe_external = V_Object::new_OpIndex(AssemblerOpInterface_5af8::Load(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            internal.base,
            LoadOp_Kind::TaggedBase(),
            MemoryRepresentation::TaggedPointer(),
            offset_of!(WasmInternalFunction, external_) as i32,
        ));
        let mut result = rt::room!(ScopedVar_Object_151d);
        ScopedVar_Object_151d::ctor(&raw mut result, this, V_Object::new_OpIndex(OpIndex::Invalid()));
        let _result = rt::guard(&raw mut result);
        {
            let mut state = rt::room!(AssemblerOpInterface_5af8_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_5af8::ControlFlowHelper_EndIf(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindIf(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_5af8::TaggedEqual(
                                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                V_MaybeObject::new_Object(maybe_external),
                                V_MaybeObject::new_Undefined(AssemblerOpInterface_5af8::LoadRoot_0(
                                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                        .base_SelectLoweringReducer_a2e4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                )),
                            ),
                            branch_hint::kNone,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    Var_Object_a6fe::op_assign(
                        &raw mut result.base,
                        V_Object::new_OpIndex(Self::CallBuiltin_1886(
                            this,
                            builtin::WasmInternalFunctionCreateExternal,
                            Flags_Property_u8::new_Property(Operator::kNoProperties),
                            internal,
                            context,
                        )),
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindElse(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    Var_Object_a6fe::op_assign(&raw mut result.base, maybe_external);
                }
                if bound != 0 {
                    AssemblerOpInterface_5af8::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        Var_Object_a6fe::to_V_Object_Object(&raw const result.base)
    }
}

impl WasmWrapperTSGraphBuilder_7f7d {
    pub unsafe fn ToJS(this: *mut Self, ret_: OpIndex, type_: CanonicalValueType, context: V_Context) -> V_Object {
        if type_.base.is_numeric() {
            match type_.base.numeric_kind() {
                numeric_kind::kI32 => {
                    return V_Object::new_Number(Self::BuildChangeInt32ToNumber(this, V_Word32::new_OpIndex(ret_)));
                }
                numeric_kind::kI64 => {
                    return V_Object::new_BigInt(WasmGraphBuilderBase_9559::BuildChangeInt64ToBigInt(
                        this as *mut WasmGraphBuilderBase_9559,
                        V_Word64::new_OpIndex(ret_),
                        stub_call_mode::kCallBuiltinPointer,
                    ));
                }
                numeric_kind::kF32 => {
                    return V_Object::new_OpIndex(Self::CallBuiltin_0da5(
                        this,
                        builtin::WasmFloat32ToNumber,
                        Flags_Property_u8::new_Property(Operator::kNoProperties),
                        ret_,
                    ));
                }
                numeric_kind::kF64 => {
                    return V_Object::new_OpIndex(Self::CallBuiltin_19e2(
                        this,
                        builtin::WasmFloat64ToNumber,
                        Flags_Property_u8::new_Property(Operator::kNoProperties),
                        ret_,
                    ));
                }
                numeric_kind::kS128 | numeric_kind::kI8 | numeric_kind::kI16 | numeric_kind::kF16 => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
        }
        if type_.base.ref_type_kind() == ref_type_kind::kFunction {
            // Function reference. Extract the external function.
            if type_.base.is_nullable() {
                let mut result = rt::room!(ScopedVar_Object_d565);
                ScopedVar_Object_d565::ctor(&raw mut result, this, V_Object::new_OpIndex(OpIndex::Invalid()));
                let _result = rt::guard(&raw mut result);
                {
                    let mut state = rt::room!(AssemblerOpInterface_531a_ControlFlowHelper_IfState);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface_531a::ControlFlowHelper_EndIf(
                                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                    .base_GraphVisitor_6ba4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterface_531a::ControlFlowHelper_BindIf(
                                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                    .base_GraphVisitor_6ba4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConditionWithHint::new(
                                    AssemblerOpInterface_531a::TaggedEqual(
                                        &raw mut (*WasmGraphBuilderBase_9559::Asm(
                                            this as *mut WasmGraphBuilderBase_9559,
                                        ))
                                        .base_GraphVisitor_6ba4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                        V_MaybeObject::new_OpIndex(ret_),
                                        V_MaybeObject::new_WasmNull(AssemblerOpInterface_531a::LoadRoot_204(
                                            &raw mut (*WasmGraphBuilderBase_9559::Asm(
                                                this as *mut WasmGraphBuilderBase_9559,
                                            ))
                                            .base_GraphVisitor_6ba4
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        )),
                                    ),
                                    branch_hint::kNone,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            Var_Object_84bb::op_assign(
                                &raw mut result.base,
                                V_Object::new_Null(AssemblerOpInterface_531a::LoadRoot_2(
                                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                        .base_GraphVisitor_6ba4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                )),
                            );
                        } else if iteration == 1 && {
                            bound = AssemblerOpInterface_531a::ControlFlowHelper_BindElse(
                                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                    .base_GraphVisitor_6ba4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            Var_Object_84bb::op_assign(
                                &raw mut result.base,
                                Self::BuildToJSFunctionRef(this, V_WasmFuncRef::Cast(ret_), context),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface_531a::ControlFlowHelper_FinishIfBlock(
                                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                    .base_GraphVisitor_6ba4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                return Var_Object_84bb::to_V_Object_Object(&raw const result.base);
            } else {
                // Non-nullable funcref.
                return Self::BuildToJSFunctionRef(this, V_WasmFuncRef::Cast(ret_), context);
            }
        }
        // Always null.
        if type_.base.is_none_type() {
            return V_Object::new_Null(AssemblerOpInterface_531a::LoadRoot_2(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
            ));
        }
        rt::large!(done, Label_Object);
        Label_Object::ctor_fe41(
            done,
            WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559),
            LabelBase_0_Object::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        rt::large!(runtime, Label);
        Label::ctor_3c35(
            runtime,
            WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559),
            LabelBase_0::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _runtime = rt::guard(runtime);
        let is_abs: bool = type_.base.is_abstract_ref();
        let is_any: bool = is_abs && type_.base.generic_kind() == generic_kind::kAny;
        let is_eq: bool = is_abs && type_.base.generic_kind() == generic_kind::kEq;
        let is_i31: bool = is_abs && type_.base.generic_kind() == generic_kind::kI31;
        let is_struct: bool = is_abs && type_.base.generic_kind() == generic_kind::kStruct;
        let is_extern: bool = is_abs && type_.base.generic_kind() == generic_kind::kExtern;
        let can_be_smi: bool = is_any || is_eq || is_i31 || is_extern;
        let can_be_shared_string: bool = IsSubtypeOf(type_, kWasmSharedExternRef.base.to_CanonicalValueType())
            || (*SharedFlag::to_bool_ref(&type_.base.is_shared()) && is_any);
        let must_be_descriptor: bool =
            type_.base.has_index() && TypeCanonicalizer::is_descriptor(GetTypeCanonicalizer(), type_.ref_index());
        let can_be_descriptor: bool = must_be_descriptor || is_any || is_eq || is_struct;
        if can_be_smi {
            AssemblerOpInterface_531a::ControlFlowHelper_GotoIf_Label_Object(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConditionWithHint::new(
                    AssemblerOpInterface_531a::IsSmi(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        V_Object::new_OpIndex(ret_),
                    ),
                    branch_hint::kNone,
                ),
                done,
                &tuple_V_Object::new_OpIndex_ref_0(ret_),
            );
        }
        if type_.base.is_nullable() && type_.base.use_wasm_null() {
            AssemblerOpInterface_531a::ControlFlowHelper_GotoIf_Label_Object(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConditionWithHint::new(
                    AssemblerOpInterface_531a::TaggedEqual(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        V_MaybeObject::new_OpIndex(ret_),
                        V_MaybeObject::new_WasmNull(AssemblerOpInterface_531a::LoadRoot_204(
                            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                .base_GraphVisitor_6ba4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                        )),
                    ),
                    branch_hint::kNone,
                ),
                done,
                &tuple_V_Object::new_V_Null_0(AssemblerOpInterface_531a::LoadRoot_2(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                )),
            );
        }
        // If we don't need the instance type, the load will be eliminated.
        let instance_type = AssemblerOpInterface_531a::LoadInstanceTypeField(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            AssemblerOpInterface_531a::LoadMapField(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V_Object::new_OpIndex(ret_),
                SharedFlag::base_new_bool_ref_758fd(false),
            ),
        );
        // We have to unshare shared strings before passing them to JS.
        if can_be_shared_string {
            let is_string = AssemblerOpInterface_531a::Uint32LessThan(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(instance_type),
                ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_531a::Word32Constant(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    FIRST_NONSTRING_TYPE as i32,
                )),
            );
            AssemblerOpInterface_531a::ControlFlowHelper_GotoIf_Label(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConditionWithHint::new(is_string, branch_hint::kNone),
                runtime,
                rt::zeroed!(tuple),
            );
        }
        // Indexed and generic types that could be a descriptor struct have to
        // check for {ret} being a descriptor, and load its JS wrapper if so.
        if (*v8_flags.p()).wasm_merged_descriptors.to_bool() && can_be_descriptor {
            if !must_be_descriptor {
                AssemblerOpInterface_531a::ControlFlowHelper_GotoIfNot_Label_Object(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_531a::Word32Equal(
                            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                .base_GraphVisitor_6ba4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word32_u32::new_Word32(instance_type),
                            ConstOrV_Word32_u32::new(WASM_CUSTOM_MAP_TYPE as u32),
                        ),
                        branch_hint::kNone,
                    ),
                    done,
                    &tuple_V_Object::new_OpIndex_ref_0(ret_),
                );
            }
            // At this point, it's guaranteed that {ret} is a WasmCustomMap.
            let maybe_wrapper = V_HeapObject::new_OpIndex(AssemblerOpInterface_531a::Load(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ret_,
                LoadOp_Kind::TaggedBase(),
                MemoryRepresentation::TaggedPointer(),
                offset_of!(WasmCustomMap, js_wrapper_) as i32,
            ));
            // The wrapper is lazily created on first use.
            let no_wrapper = AssemblerOpInterface_531a::TaggedEqual(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V_MaybeObject::new_HeapObject(maybe_wrapper),
                V_MaybeObject::new_Null(AssemblerOpInterface_531a::LoadRoot_2(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                )),
            );
            AssemblerOpInterface_531a::ControlFlowHelper_GotoIf_Label(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConditionWithHint::new(no_wrapper, branch_hint::kFalse),
                runtime,
                rt::zeroed!(tuple),
            );
            AssemblerOpInterface_531a::ControlFlowHelper_Goto_Label_Object(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                done,
                &tuple_V_Object::new_V_HeapObject_ref_0(maybe_wrapper),
            );
        } else {
            AssemblerOpInterface_531a::ControlFlowHelper_Goto_Label_Object(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                done,
                &tuple_V_Object::new_OpIndex_ref_0(ret_),
            );
        }
        let mut parts = AssemblerOpInterface_531a::ControlFlowHelper_Bind_Label(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            runtime,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_205: *mut bool = get_0_bool_1102(&raw mut parts);
        AssemblerOpInterface_531a::ControlFlowHelper_Goto_Label_Object(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            done,
            &tuple_V_Object::new_OpIndex_0(AssemblerOpInterface_531a::WasmCallRuntime(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                Assembler_GraphVisitor_242c::phase_zone(WasmGraphBuilderBase_9559::Asm(
                    this as *mut WasmGraphBuilderBase_9559,
                )),
                Runtime::kWasmWasmToJSObject,
                initializer_list_const_OpIndex {
                    __begin_: &[ret_] as *const [OpIndex; 1] as *const OpIndex,
                    __size_: 1,
                },
                AssemblerOpInterface_531a::NoContextConstant(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                ),
                CanThrow::new(true),
            )),
        );
        let mut parts_2 = AssemblerOpInterface_531a::ControlFlowHelper_Bind_Label_Object(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            done,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_209: *mut bool = get_0_bool_V_Object(&raw mut parts_2);
        let mut result: *mut V_Object = get_1_bool_V_Object(&raw mut parts_2);
        *result
    }
}

impl WasmWrapperTSGraphBuilder_f352 {
    pub unsafe fn ToJS(this: *mut Self, ret_: OpIndex, type_: CanonicalValueType, context: V_Context) -> V_Object {
        if type_.base.is_numeric() {
            match type_.base.numeric_kind() {
                numeric_kind::kI32 => {
                    return V_Object::new_Number(Self::BuildChangeInt32ToNumber(this, V_Word32::new_OpIndex(ret_)));
                }
                numeric_kind::kI64 => {
                    return V_Object::new_BigInt(WasmGraphBuilderBase_e0c4::BuildChangeInt64ToBigInt(
                        this as *mut WasmGraphBuilderBase_e0c4,
                        V_Word64::new_OpIndex(ret_),
                        stub_call_mode::kCallBuiltinPointer,
                    ));
                }
                numeric_kind::kF32 => {
                    return V_Object::new_OpIndex(Self::CallBuiltin_3c16(
                        this,
                        builtin::WasmFloat32ToNumber,
                        Flags_Property_u8::new_Property(Operator::kNoProperties),
                        ret_,
                    ));
                }
                numeric_kind::kF64 => {
                    return V_Object::new_OpIndex(Self::CallBuiltin_2a86(
                        this,
                        builtin::WasmFloat64ToNumber,
                        Flags_Property_u8::new_Property(Operator::kNoProperties),
                        ret_,
                    ));
                }
                numeric_kind::kS128 | numeric_kind::kI8 | numeric_kind::kI16 | numeric_kind::kF16 => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
        }
        if type_.base.ref_type_kind() == ref_type_kind::kFunction {
            // Function reference. Extract the external function.
            if type_.base.is_nullable() {
                let mut result = rt::room!(ScopedVar_Object_151d);
                ScopedVar_Object_151d::ctor(&raw mut result, this, V_Object::new_OpIndex(OpIndex::Invalid()));
                let _result = rt::guard(&raw mut result);
                {
                    let mut state = rt::room!(AssemblerOpInterface_5af8_ControlFlowHelper_IfState);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface_5af8::ControlFlowHelper_EndIf(
                                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindIf(
                                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConditionWithHint::new(
                                    AssemblerOpInterface_5af8::TaggedEqual(
                                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(
                                            this as *mut WasmGraphBuilderBase_e0c4,
                                        ))
                                        .base_SelectLoweringReducer_a2e4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                        V_MaybeObject::new_OpIndex(ret_),
                                        V_MaybeObject::new_WasmNull(AssemblerOpInterface_5af8::LoadRoot_204(
                                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(
                                                this as *mut WasmGraphBuilderBase_e0c4,
                                            ))
                                            .base_SelectLoweringReducer_a2e4
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base
                                            .base,
                                        )),
                                    ),
                                    branch_hint::kNone,
                                ),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            Var_Object_a6fe::op_assign(
                                &raw mut result.base,
                                V_Object::new_Null(AssemblerOpInterface_5af8::LoadRoot_2(
                                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                        .base_SelectLoweringReducer_a2e4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                )),
                            );
                        } else if iteration == 1 && {
                            bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindElse(
                                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            Var_Object_a6fe::op_assign(
                                &raw mut result.base,
                                Self::BuildToJSFunctionRef(this, V_WasmFuncRef::Cast(ret_), context),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface_5af8::ControlFlowHelper_FinishIfBlock(
                                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                return Var_Object_a6fe::to_V_Object_Object(&raw const result.base);
            } else {
                // Non-nullable funcref.
                return Self::BuildToJSFunctionRef(this, V_WasmFuncRef::Cast(ret_), context);
            }
        }
        // Always null.
        if type_.base.is_none_type() {
            return V_Object::new_Null(AssemblerOpInterface_5af8::LoadRoot_2(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
            ));
        }
        rt::large!(done, Label_Object);
        Label_Object::ctor_fecf(
            done,
            WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4),
            LabelBase_0_Object::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        rt::large!(runtime, Label);
        Label::ctor_eae7(
            runtime,
            WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4),
            LabelBase_0::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _runtime = rt::guard(runtime);
        let is_abs: bool = type_.base.is_abstract_ref();
        let is_any: bool = is_abs && type_.base.generic_kind() == generic_kind::kAny;
        let is_eq: bool = is_abs && type_.base.generic_kind() == generic_kind::kEq;
        let is_i31: bool = is_abs && type_.base.generic_kind() == generic_kind::kI31;
        let is_struct: bool = is_abs && type_.base.generic_kind() == generic_kind::kStruct;
        let is_extern: bool = is_abs && type_.base.generic_kind() == generic_kind::kExtern;
        let can_be_smi: bool = is_any || is_eq || is_i31 || is_extern;
        let can_be_shared_string: bool = IsSubtypeOf(type_, kWasmSharedExternRef.base.to_CanonicalValueType())
            || (*SharedFlag::to_bool_ref(&type_.base.is_shared()) && is_any);
        let must_be_descriptor: bool =
            type_.base.has_index() && TypeCanonicalizer::is_descriptor(GetTypeCanonicalizer(), type_.ref_index());
        let can_be_descriptor: bool = must_be_descriptor || is_any || is_eq || is_struct;
        if can_be_smi {
            AssemblerOpInterface_5af8::ControlFlowHelper_GotoIf_Label_Object(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConditionWithHint::new(
                    AssemblerOpInterface_5af8::IsSmi(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        V_Object::new_OpIndex(ret_),
                    ),
                    branch_hint::kNone,
                ),
                done,
                &tuple_V_Object::new_OpIndex_ref_0(ret_),
            );
        }
        if type_.base.is_nullable() && type_.base.use_wasm_null() {
            AssemblerOpInterface_5af8::ControlFlowHelper_GotoIf_Label_Object(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConditionWithHint::new(
                    AssemblerOpInterface_5af8::TaggedEqual(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        V_MaybeObject::new_OpIndex(ret_),
                        V_MaybeObject::new_WasmNull(AssemblerOpInterface_5af8::LoadRoot_204(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                        )),
                    ),
                    branch_hint::kNone,
                ),
                done,
                &tuple_V_Object::new_V_Null_0(AssemblerOpInterface_5af8::LoadRoot_2(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                )),
            );
        }
        // If we don't need the instance type, the load will be eliminated.
        let instance_type = AssemblerOpInterface_5af8::LoadInstanceTypeField(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            AssemblerOpInterface_5af8::LoadMapField(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V_Object::new_OpIndex(ret_),
                SharedFlag::base_new_bool_ref_758fd(false),
            ),
        );
        // We have to unshare shared strings before passing them to JS.
        if can_be_shared_string {
            let is_string = AssemblerOpInterface_5af8::Uint32LessThan(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(instance_type),
                ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_5af8::Word32Constant(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    FIRST_NONSTRING_TYPE as i32,
                )),
            );
            AssemblerOpInterface_5af8::ControlFlowHelper_GotoIf_Label(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConditionWithHint::new(is_string, branch_hint::kNone),
                runtime,
                rt::zeroed!(tuple),
            );
        }
        // Indexed and generic types that could be a descriptor struct have to
        // check for {ret} being a descriptor, and load its JS wrapper if so.
        if (*v8_flags.p()).wasm_merged_descriptors.to_bool() && can_be_descriptor {
            if !must_be_descriptor {
                AssemblerOpInterface_5af8::ControlFlowHelper_GotoIfNot_Label_Object(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_5af8::Word32Equal(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word32_u32::new_Word32(instance_type),
                            ConstOrV_Word32_u32::new(WASM_CUSTOM_MAP_TYPE as u32),
                        ),
                        branch_hint::kNone,
                    ),
                    done,
                    &tuple_V_Object::new_OpIndex_ref_0(ret_),
                );
            }
            // At this point, it's guaranteed that {ret} is a WasmCustomMap.
            let maybe_wrapper = V_HeapObject::new_OpIndex(AssemblerOpInterface_5af8::Load(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ret_,
                LoadOp_Kind::TaggedBase(),
                MemoryRepresentation::TaggedPointer(),
                offset_of!(WasmCustomMap, js_wrapper_) as i32,
            ));
            // The wrapper is lazily created on first use.
            let no_wrapper = AssemblerOpInterface_5af8::TaggedEqual(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V_MaybeObject::new_HeapObject(maybe_wrapper),
                V_MaybeObject::new_Null(AssemblerOpInterface_5af8::LoadRoot_2(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                )),
            );
            AssemblerOpInterface_5af8::ControlFlowHelper_GotoIf_Label(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConditionWithHint::new(no_wrapper, branch_hint::kFalse),
                runtime,
                rt::zeroed!(tuple),
            );
            AssemblerOpInterface_5af8::ControlFlowHelper_Goto_Label_Object(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                done,
                &tuple_V_Object::new_V_HeapObject_ref_0(maybe_wrapper),
            );
        } else {
            AssemblerOpInterface_5af8::ControlFlowHelper_Goto_Label_Object(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                done,
                &tuple_V_Object::new_OpIndex_ref_0(ret_),
            );
        }
        let mut parts = AssemblerOpInterface_5af8::ControlFlowHelper_Bind_Label(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            runtime,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_205: *mut bool = get_0_bool_1102(&raw mut parts);
        AssemblerOpInterface_5af8::ControlFlowHelper_Goto_Label_Object(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            done,
            &tuple_V_Object::new_OpIndex_0(AssemblerOpInterface_5af8::WasmCallRuntime(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                Assembler_3cdf::phase_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
                Runtime::kWasmWasmToJSObject,
                initializer_list_const_OpIndex {
                    __begin_: &[ret_] as *const [OpIndex; 1] as *const OpIndex,
                    __size_: 1,
                },
                AssemblerOpInterface_5af8::NoContextConstant(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                ),
                CanThrow::new(true),
            )),
        );
        let mut parts_2 = AssemblerOpInterface_5af8::ControlFlowHelper_Bind_Label_Object(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            done,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_209: *mut bool = get_0_bool_V_Object(&raw mut parts_2);
        let mut result: *mut V_Object = get_1_bool_V_Object(&raw mut parts_2);
        *result
    }
}

impl WasmWrapperTSGraphBuilder_7f7d {
    pub unsafe fn BuildCallWasmFromWrapper(
        this: *mut Self,
        zone: *mut Zone,
        sig: *const CanonicalSig,
        callee: V_Word32,
        args: Vector_OpIndex,
        returns: Vector_OpIndex,
        frame_state: OptionalV_LazyFrameState,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) {
        let needs_frame_state: bool = frame_state.base.base.valid();
        let descriptor = TSCallDescriptor::Create(
            GetWasmCallDescriptor_CanonicalValueType(
                Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase_9559::Asm(
                    this as *mut WasmGraphBuilderBase_9559,
                )),
                sig as *const Signature_CanonicalValueType,
                kWasmIndirectFunction,
                needs_frame_state,
            ),
            CanThrow::new(true),
            lazy_deopt_on_throw,
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase_9559::Asm(
                this as *mut WasmGraphBuilderBase_9559,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call = AssemblerOpInterface_531a::Call_AnyOrNone_OptionalV_LazyFrameState(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_CallTarget::new_Word32(callee),
            frame_state,
            VectorOf_Vector_OpIndex_ref(args).to_Vector_const_OpIndex_OpIndex(),
            descriptor,
            OpEffects::new().CanCallAnything(),
        )
        .base;
        if Signature_CanonicalValueType::return_count(sig as *const Signature_CanonicalValueType) == 1 {
            *returns.op_index(0) = call;
        } else if Signature_CanonicalValueType::return_count(sig as *const Signature_CanonicalValueType) > 1 {
            let mut i: u32 = 0;
            while (i as usize) < Signature_CanonicalValueType::return_count(sig as *const Signature_CanonicalValueType)
            {
                let type_ =
                    Signature_CanonicalValueType::GetReturn(sig as *const Signature_CanonicalValueType, i as usize);
                *returns.op_index(i as usize) = AssemblerOpInterface_531a::Projection(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    V_Any::new_OpIndex(call),
                    i as u16,
                    WasmGraphBuilderBase_9559::RepresentationFor(this as *mut WasmGraphBuilderBase_9559, type_.base),
                )
                .base;
                i = i.wrapping_add(1);
            }
        }
    }
}

impl WasmWrapperTSGraphBuilder_f352 {
    pub unsafe fn BuildCallWasmFromWrapper(
        this: *mut Self,
        zone: *mut Zone,
        sig: *const CanonicalSig,
        callee: V_Word32,
        args: Vector_OpIndex,
        returns: Vector_OpIndex,
        frame_state: OptionalV_LazyFrameState,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) {
        let needs_frame_state: bool = frame_state.base.base.valid();
        let descriptor = TSCallDescriptor::Create(
            GetWasmCallDescriptor_CanonicalValueType(
                Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
                sig as *const Signature_CanonicalValueType,
                kWasmIndirectFunction,
                needs_frame_state,
            ),
            CanThrow::new(true),
            lazy_deopt_on_throw,
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call = AssemblerOpInterface_5af8::Call_AnyOrNone_OptionalV_LazyFrameState(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_CallTarget::new_Word32(callee),
            frame_state,
            VectorOf_Vector_OpIndex_ref(args).to_Vector_const_OpIndex_OpIndex(),
            descriptor,
            OpEffects::new().CanCallAnything(),
        )
        .base;
        if Signature_CanonicalValueType::return_count(sig as *const Signature_CanonicalValueType) == 1 {
            *returns.op_index(0) = call;
        } else if Signature_CanonicalValueType::return_count(sig as *const Signature_CanonicalValueType) > 1 {
            let mut i: u32 = 0;
            while (i as usize) < Signature_CanonicalValueType::return_count(sig as *const Signature_CanonicalValueType)
            {
                let type_ =
                    Signature_CanonicalValueType::GetReturn(sig as *const Signature_CanonicalValueType, i as usize);
                *returns.op_index(i as usize) = AssemblerOpInterface_5af8::Projection(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    V_Any::new_OpIndex(call),
                    i as u16,
                    WasmGraphBuilderBase_e0c4::RepresentationFor(this as *mut WasmGraphBuilderBase_e0c4, type_.base),
                )
                .base;
                i = i.wrapping_add(1);
            }
        }
    }
}

impl WasmWrapperTSGraphBuilder_7f7d {
    pub unsafe fn ConvertWasmResultsToJS(this: *mut Self, returns: Vector_OpIndex, js_context: V_Context) -> V_Object {
        if Signature_CanonicalValueType::return_count((*this).sig_ as *const Signature_CanonicalValueType) == 0 {
            V_Object::new_Undefined(AssemblerOpInterface_531a::LoadRoot_0(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
            ))
        } else if Signature_CanonicalValueType::return_count((*this).sig_ as *const Signature_CanonicalValueType) == 1 {
            Self::ToJS(
                this,
                *returns.op_index(0),
                Signature_CanonicalValueType::GetReturn((*this).sig_ as *const Signature_CanonicalValueType, 0),
                js_context,
            )
        } else {
            let return_count =
                Signature_CanonicalValueType::return_count((*this).sig_ as *const Signature_CanonicalValueType) as i32;
            let size = AssemblerOpInterface_531a::SmiConstant(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                Smi::FromInt(return_count),
            );
            let jsval = V_Object::new_JSArray(Self::BuildCallAllocateJSArray(
                this,
                V_Number::new_Smi(size),
                V_Object::new_Context(js_context),
            ));
            let fixed_array = V_FixedArray::new_OpIndex(AssemblerOpInterface_531a::Load(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                jsval.base,
                LoadOp_Kind::TaggedBase(),
                MemoryRepresentation::TaggedPointer(),
                offset_of!(JSObject, elements_) as i32,
            ));
            for i in 0..return_count {
                let value = Self::ToJS(
                    this,
                    *returns.op_index(i as usize),
                    Signature_CanonicalValueType::GetReturn(
                        (*this).sig_ as *const Signature_CanonicalValueType,
                        i as usize,
                    ),
                    js_context,
                );
                AssemblerOpInterface_531a::StoreFixedArrayElement(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    fixed_array,
                    i,
                    value,
                    kFullWriteBarrier,
                    false,
                );
            }
            jsval
        }
    }
}

impl WasmWrapperTSGraphBuilder_f352 {
    pub unsafe fn ConvertWasmResultsToJS(this: *mut Self, returns: Vector_OpIndex, js_context: V_Context) -> V_Object {
        if Signature_CanonicalValueType::return_count((*this).sig_ as *const Signature_CanonicalValueType) == 0 {
            V_Object::new_Undefined(AssemblerOpInterface_5af8::LoadRoot_0(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
            ))
        } else if Signature_CanonicalValueType::return_count((*this).sig_ as *const Signature_CanonicalValueType) == 1 {
            Self::ToJS(
                this,
                *returns.op_index(0),
                Signature_CanonicalValueType::GetReturn((*this).sig_ as *const Signature_CanonicalValueType, 0),
                js_context,
            )
        } else {
            let return_count =
                Signature_CanonicalValueType::return_count((*this).sig_ as *const Signature_CanonicalValueType) as i32;
            let size = AssemblerOpInterface_5af8::SmiConstant(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                Smi::FromInt(return_count),
            );
            let jsval = V_Object::new_JSArray(Self::BuildCallAllocateJSArray(
                this,
                V_Number::new_Smi(size),
                V_Object::new_Context(js_context),
            ));
            let fixed_array = V_FixedArray::new_OpIndex(AssemblerOpInterface_5af8::Load(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                jsval.base,
                LoadOp_Kind::TaggedBase(),
                MemoryRepresentation::TaggedPointer(),
                offset_of!(JSObject, elements_) as i32,
            ));
            for i in 0..return_count {
                let value = Self::ToJS(
                    this,
                    *returns.op_index(i as usize),
                    Signature_CanonicalValueType::GetReturn(
                        (*this).sig_ as *const Signature_CanonicalValueType,
                        i as usize,
                    ),
                    js_context,
                );
                AssemblerOpInterface_5af8::StoreFixedArrayElement(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    fixed_array,
                    i,
                    value,
                    kFullWriteBarrier,
                    false,
                );
            }
            jsval
        }
    }
}

impl WasmWrapperTSGraphBuilder_7f7d {
    pub unsafe fn BuildJSToWasmWrapper(
        this: *mut Self,
        inlined_internal_function: Handle_WasmInternalFunction,
        mut js_context: V_Context,
        arguments: Vector_const_OpIndex,
        lazy_frame_state: OptionalV_LazyFrameState,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_frame_state: OptionalV_EagerFrameState,
    ) -> V_Any {
        // We only need a `caller_frame_state` if there actually are arguments to
        // convert.
        let wasm_param_count =
            Signature_CanonicalValueType::parameter_count((*this).sig_ as *const Signature_CanonicalValueType) as i32;
        let _cmp = CmpEQImpl_bool_bool(
            (*this).is_inlining_into_js_ && wasm_param_count > 0,
            caller_frame_state.base.base.valid(),
        );
        rt::check!(_cmp, V8_Fatal, c"is_inlining_into_js_ && wasm_param_count > 0 == caller_frame_state.valid()");
        Assembler_GraphVisitor_242c::Bind(
            WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559),
            Assembler_GraphVisitor_242c::NewBlock(WasmGraphBuilderBase_9559::Asm(
                this as *mut WasmGraphBuilderBase_9559,
            )),
            SourceLocation::CurrentIfDebug(),
        );
        let mut js_closure = V_JSFunction::new_OpIndex(OpIndex::Invalid());
        rt::large!(params, SmallVector_OpIndex_16);
        SmallVector_OpIndex_16::ctor_usize(params, wasm_param_count as usize, rt::zeroed!(allocator_OpIndex));
        let _params = rt::guard(params);
        let param_offset: i32 = 1;
        if (*this).is_inlining_into_js_ {
            let _cmp = CmpGEImpl_usize_i32(arguments.size(), wasm_param_count.wrapping_add(param_offset));
            rt::check!(_cmp, V8_Fatal, c"arguments.size() >= wasm_param_count + param_offset");
            // Prepare Param() nodes. Param() nodes can only be created once, so we
            // need to use the same nodes along all possible transformation paths.
            for i in 0..wasm_param_count {
                *SmallVector_OpIndex_16::op_index(params, i as usize) =
                    *arguments.op_index(i.wrapping_add(param_offset) as usize);
            }
        } else {
            // Create the js_closure and js_context parameters.
            js_closure = V_JSFunction::new_OpIndex(AssemblerOpInterface_531a::Parameter(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                Linkage::kJSCallClosureParamIndex,
                RegisterRepresentation::Tagged(),
                std::ptr::null::<i8>(),
            ));
            js_context = V_Context::new_OpIndex(AssemblerOpInterface_531a::Parameter(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                Linkage::GetJSCallContextParamIndex(wasm_param_count.wrapping_add(1)),
                RegisterRepresentation::Tagged(),
                std::ptr::null::<i8>(),
            ));
            // Prepare Param() nodes.
            for i in 0..wasm_param_count {
                *SmallVector_OpIndex_16::op_index(params, i as usize) = AssemblerOpInterface_531a::Parameter(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    i.wrapping_add(param_offset),
                    RegisterRepresentation::Tagged(),
                    std::ptr::null::<i8>(),
                );
            }
        }
        if !IsJSCompatibleSignature((*this).sig_) {
            AssemblerOpInterface_531a::WasmCallRuntime(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                Assembler_GraphVisitor_242c::phase_zone(WasmGraphBuilderBase_9559::Asm(
                    this as *mut WasmGraphBuilderBase_9559,
                )),
                Runtime::kWasmThrowJSTypeError,
                initializer_list_const_OpIndex::new(),
                js_context,
                CanThrow::new(true),
            );
            AssemblerOpInterface_531a::Unreachable(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
            );
            return V_Any::new_OpIndex(OpIndex::Invalid());
        }
        // For standalone wrappers (shared across all exported functions with the same
        // signature), resolve `WasmInternalFunction` through `js_closure`
        // (`js_closure -> SharedFunctionInfo -> WasmExportedFunctionData ->
        // WasmInternalFunction`) before converting JS parameters. Emitting this
        // dependent load chain (including the `TrustedPointerTable` lookup) before
        // parameter conversion lets its latency overlap with conversion work while
        // keeping only a single `internal` pointer live across conversion builtin
        // calls (whereas hoisting `(target, implicit_arg)` would spill two values per
        // builtin call). All loaded fields are write-once, so hoisting across user JS
        // (`valueOf` / `toString`) is safe.
        let mut internal = OptionalV_WasmInternalFunction::new();
        if !(*this).is_inlining_into_js_ {
            let sfi = Self::LoadSharedFunctionInfo(this, V_Object::new_JSFunction(js_closure));
            let function_data = V_WasmFunctionData::Cast_Object(AssemblerOpInterface_531a::LoadTrustedPointer(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V_HeapObject::new_SharedFunctionInfo(sfi),
                LoadOp_Kind::TaggedBase().Immutable(),
                TrustedPointerTagRange::new(kWasmExportedFunctionDataTrustedPointerTag),
                offset_of!(SharedFunctionInfo, trusted_function_data_) as i32,
            ));
            internal = OptionalV_WasmInternalFunction::new_WasmInternalFunction(V_WasmInternalFunction::Cast_Object(
                AssemblerOpInterface_531a::LoadProtectedPointerField(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    V_Object::new_WasmFunctionData(function_data),
                    LoadOp_Kind::TaggedBase().Immutable(),
                    offset_of!(WasmFunctionData, protected_internal_) as i32,
                ),
            ));
        }
        // Convert JS parameters to Wasm values.
        let args_count: i32 = wasm_param_count.wrapping_add(1);
        rt::large!(args, SmallVector_OpIndex_16);
        SmallVector_OpIndex_16::ctor_usize(args, args_count as usize, rt::zeroed!(allocator_OpIndex));
        let _args = rt::guard(args);
        for i in 0..wasm_param_count {
            let arg = Self::FromJS(
                this,
                V_Object::new_OpIndex(*SmallVector_OpIndex_16::op_index(params, i as usize)),
                js_context,
                Signature_CanonicalValueType::GetParam((*this).sig_ as *const Signature_CanonicalValueType, i as usize),
                caller_frame_state,
            );
            if !arg.has_value() {
                return V_Any::new_OpIndex(OpIndex::Invalid());
            }
            *SmallVector_OpIndex_16::op_index(args, i.wrapping_add(1) as usize) = arg.value();
        }
        // Inline the Wasm function body, if possible.
        let mut returns = rt::room!(SmallVector_OpIndex_1);
        SmallVector_OpIndex_1::ctor(
            &raw mut returns,
            Signature_CanonicalValueType::return_count((*this).sig_ as *const Signature_CanonicalValueType),
            rt::zeroed!(allocator_OpIndex),
        );
        let _returns = rt::guard(&raw mut returns);
        let mut inlining_result = WasmBodyInliningResult::new();
        if __optional_storage_base_WasmInlinedFunctionData::has_value(
            &raw const (*this).inlined_function_data_.base.base.base.base.base,
        ) {
            rt::check!(
                (*v8_flags.p()).wasm_in_js_inlining_body.to_bool(),
                V8_Fatal,
                c"v8_flags.wasm_in_js_inlining_body"
            );
            *SmallVector_OpIndex_16::op_index(args, 0) = AssemblerOpInterface_531a::WasmInstanceData(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
            )
            .base;
            inlining_result = WasmInJSInliningReducer_25a5::TryInlineWasmBody(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base,
                optional_WasmInlinedFunctionData::value(&raw mut (*this).inlined_function_data_),
                VectorOf_SmallVector_OpIndex_16_ref(args).to_Vector_const_OpIndex_OpIndex(),
                lazy_deopt_on_throw,
            );
            // If the body inlining traps unconditionally (e.g., due to an
            // unreachable) no need to produce/convert a result.
            if Assembler_GraphVisitor_242c::generating_unreachable_operations(WasmGraphBuilderBase_9559::Asm(
                this as *mut WasmGraphBuilderBase_9559,
            )) {
                return V_Any::new_OpIndex(OpIndex::Invalid());
            } else if inlining_result.result.base.base.valid() {
                *SmallVector_OpIndex_1::op_index(&raw mut returns, 0) = inlining_result.result.value().base;
            }
        }
        // If the Wasm function was not inlined, we need to call it. Even when we
        // don't inline the Wasm body, we may be inlining the wrapper. In that case,
        // the target Wasm function is statically known, so we can bake in its call
        // target and `implicit_arg` as constants instead of loading them through the
        // JS closure at runtime.
        if !inlining_result.success {
            let mut parts: pair_V_Word32_V_ExposedTrustedObject = if (*this).is_inlining_into_js_ {
                WasmGraphBuilderBase_9559::BuildFunctionTargetAndImplicitArg_DirectHandle_WasmInternalFunction(
                    this as *mut WasmGraphBuilderBase_9559,
                    DirectHandle_WasmInternalFunction::new_WasmInternalFunction(inlined_internal_function),
                )
            } else {
                WasmGraphBuilderBase_9559::BuildFunctionTargetAndImplicitArg(
                    this as *mut WasmGraphBuilderBase_9559,
                    internal.value(),
                )
            };
            let target: *mut V_Word32 = get_0_V_Word32_03e2(&raw mut parts);
            let implicit_arg: *mut V_ExposedTrustedObject = get_1_V_Word32_99a5(&raw mut parts);
            *SmallVector_OpIndex_16::op_index(args, 0) = (*implicit_arg).base;
            Self::BuildCallWasmFromWrapper(
                this,
                Assembler_GraphVisitor_242c::phase_zone(WasmGraphBuilderBase_9559::Asm(
                    this as *mut WasmGraphBuilderBase_9559,
                )),
                (*this).sig_,
                *target,
                VectorOf_SmallVector_OpIndex_16_ref(args),
                VectorOf_SmallVector_OpIndex_1_ref(&raw mut returns),
                lazy_frame_state,
                lazy_deopt_on_throw,
            );
        }
        // In either case (Wasm body was inlined or not), we need to convert the
        // result(s) to JavaScript value(s).
        V_Any::new_Object(Self::ConvertWasmResultsToJS(
            this,
            VectorOf_SmallVector_OpIndex_1_ref(&raw mut returns),
            js_context,
        ))
    }
}

impl WasmWrapperTSGraphBuilder_f352 {
    pub unsafe fn BuildJSToWasmWrapper_Handle_WasmInternalFunction(
        this: *mut Self,
        inlined_internal_function: Handle_WasmInternalFunction,
        mut js_context: V_Context,
        arguments: Vector_const_OpIndex,
        lazy_frame_state: OptionalV_LazyFrameState,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
        caller_frame_state: OptionalV_EagerFrameState,
    ) -> V_Any {
        // We only need a `caller_frame_state` if there actually are arguments to
        // convert.
        let wasm_param_count =
            Signature_CanonicalValueType::parameter_count((*this).sig_ as *const Signature_CanonicalValueType) as i32;
        let _cmp = CmpEQImpl_bool_bool(
            (*this).is_inlining_into_js_ && wasm_param_count > 0,
            caller_frame_state.base.base.valid(),
        );
        rt::check!(_cmp, V8_Fatal, c"is_inlining_into_js_ && wasm_param_count > 0 == caller_frame_state.valid()");
        Assembler_3cdf::Bind(
            WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4),
            Assembler_3cdf::NewBlock(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            SourceLocation::CurrentIfDebug(),
        );
        let mut js_closure = V_JSFunction::new_OpIndex(OpIndex::Invalid());
        rt::large!(params, SmallVector_OpIndex_16);
        SmallVector_OpIndex_16::ctor_usize(params, wasm_param_count as usize, rt::zeroed!(allocator_OpIndex));
        let _params = rt::guard(params);
        let param_offset: i32 = 1;
        if (*this).is_inlining_into_js_ {
            let _cmp = CmpGEImpl_usize_i32(arguments.size(), wasm_param_count.wrapping_add(param_offset));
            rt::check!(_cmp, V8_Fatal, c"arguments.size() >= wasm_param_count + param_offset");
            // Prepare Param() nodes. Param() nodes can only be created once, so we
            // need to use the same nodes along all possible transformation paths.
            for i in 0..wasm_param_count {
                *SmallVector_OpIndex_16::op_index(params, i as usize) =
                    *arguments.op_index(i.wrapping_add(param_offset) as usize);
            }
        } else {
            // Create the js_closure and js_context parameters.
            js_closure = V_JSFunction::new_OpIndex(AssemblerOpInterface_5af8::Parameter(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                Linkage::kJSCallClosureParamIndex,
                RegisterRepresentation::Tagged(),
                std::ptr::null::<i8>(),
            ));
            js_context = V_Context::new_OpIndex(AssemblerOpInterface_5af8::Parameter(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                Linkage::GetJSCallContextParamIndex(wasm_param_count.wrapping_add(1)),
                RegisterRepresentation::Tagged(),
                std::ptr::null::<i8>(),
            ));
            // Prepare Param() nodes.
            for i in 0..wasm_param_count {
                *SmallVector_OpIndex_16::op_index(params, i as usize) = AssemblerOpInterface_5af8::Parameter(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    i.wrapping_add(param_offset),
                    RegisterRepresentation::Tagged(),
                    std::ptr::null::<i8>(),
                );
            }
        }
        if !IsJSCompatibleSignature((*this).sig_) {
            AssemblerOpInterface_5af8::WasmCallRuntime(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                Assembler_3cdf::phase_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
                Runtime::kWasmThrowJSTypeError,
                initializer_list_const_OpIndex::new(),
                js_context,
                CanThrow::new(true),
            );
            AssemblerOpInterface_5af8::Unreachable(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
            );
            return V_Any::new_OpIndex(OpIndex::Invalid());
        }
        // For standalone wrappers (shared across all exported functions with the same
        // signature), resolve `WasmInternalFunction` through `js_closure`
        // (`js_closure -> SharedFunctionInfo -> WasmExportedFunctionData ->
        // WasmInternalFunction`) before converting JS parameters. Emitting this
        // dependent load chain (including the `TrustedPointerTable` lookup) before
        // parameter conversion lets its latency overlap with conversion work while
        // keeping only a single `internal` pointer live across conversion builtin
        // calls (whereas hoisting `(target, implicit_arg)` would spill two values per
        // builtin call). All loaded fields are write-once, so hoisting across user JS
        // (`valueOf` / `toString`) is safe.
        let mut internal = OptionalV_WasmInternalFunction::new();
        if !(*this).is_inlining_into_js_ {
            let sfi = Self::LoadSharedFunctionInfo(this, V_Object::new_JSFunction(js_closure));
            let function_data = V_WasmFunctionData::Cast_Object(AssemblerOpInterface_5af8::LoadTrustedPointer(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V_HeapObject::new_SharedFunctionInfo(sfi),
                LoadOp_Kind::TaggedBase().Immutable(),
                TrustedPointerTagRange::new(kWasmExportedFunctionDataTrustedPointerTag),
                offset_of!(SharedFunctionInfo, trusted_function_data_) as i32,
            ));
            internal = OptionalV_WasmInternalFunction::new_WasmInternalFunction(V_WasmInternalFunction::Cast_Object(
                AssemblerOpInterface_5af8::LoadProtectedPointerField(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    V_Object::new_WasmFunctionData(function_data),
                    LoadOp_Kind::TaggedBase().Immutable(),
                    offset_of!(WasmFunctionData, protected_internal_) as i32,
                ),
            ));
        }
        // Convert JS parameters to Wasm values.
        let args_count: i32 = wasm_param_count.wrapping_add(1);
        rt::large!(args, SmallVector_OpIndex_16);
        SmallVector_OpIndex_16::ctor_usize(args, args_count as usize, rt::zeroed!(allocator_OpIndex));
        let _args = rt::guard(args);
        for i in 0..wasm_param_count {
            let arg = Self::FromJS(
                this,
                V_Object::new_OpIndex(*SmallVector_OpIndex_16::op_index(params, i as usize)),
                js_context,
                Signature_CanonicalValueType::GetParam((*this).sig_ as *const Signature_CanonicalValueType, i as usize),
                caller_frame_state,
            );
            if !arg.has_value() {
                return V_Any::new_OpIndex(OpIndex::Invalid());
            }
            *SmallVector_OpIndex_16::op_index(args, i.wrapping_add(1) as usize) = arg.value();
        }
        // Inline the Wasm function body, if possible.
        let mut returns = rt::room!(SmallVector_OpIndex_1);
        SmallVector_OpIndex_1::ctor(
            &raw mut returns,
            Signature_CanonicalValueType::return_count((*this).sig_ as *const Signature_CanonicalValueType),
            rt::zeroed!(allocator_OpIndex),
        );
        let _returns = rt::guard(&raw mut returns);
        let inlining_result = WasmBodyInliningResult::new();
        // If the Wasm function was not inlined, we need to call it. Even when we
        // don't inline the Wasm body, we may be inlining the wrapper. In that case,
        // the target Wasm function is statically known, so we can bake in its call
        // target and `implicit_arg` as constants instead of loading them through the
        // JS closure at runtime.
        if !inlining_result.success {
            let mut parts: pair_V_Word32_V_ExposedTrustedObject = if (*this).is_inlining_into_js_ {
                WasmGraphBuilderBase_e0c4::BuildFunctionTargetAndImplicitArg_DirectHandle_WasmInternalFunction(
                    this as *mut WasmGraphBuilderBase_e0c4,
                    DirectHandle_WasmInternalFunction::new_WasmInternalFunction(inlined_internal_function),
                )
            } else {
                WasmGraphBuilderBase_e0c4::BuildFunctionTargetAndImplicitArg(
                    this as *mut WasmGraphBuilderBase_e0c4,
                    internal.value(),
                )
            };
            let target: *mut V_Word32 = get_0_V_Word32_03e2(&raw mut parts);
            let implicit_arg: *mut V_ExposedTrustedObject = get_1_V_Word32_99a5(&raw mut parts);
            *SmallVector_OpIndex_16::op_index(args, 0) = (*implicit_arg).base;
            Self::BuildCallWasmFromWrapper(
                this,
                Assembler_3cdf::phase_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
                (*this).sig_,
                *target,
                VectorOf_SmallVector_OpIndex_16_ref(args),
                VectorOf_SmallVector_OpIndex_1_ref(&raw mut returns),
                lazy_frame_state,
                lazy_deopt_on_throw,
            );
        }
        // In either case (Wasm body was inlined or not), we need to convert the
        // result(s) to JavaScript value(s).
        V_Any::new_Object(Self::ConvertWasmResultsToJS(
            this,
            VectorOf_SmallVector_OpIndex_1_ref(&raw mut returns),
            js_context,
        ))
    }

    pub unsafe fn BuildJSToWasmWrapper(this: *mut Self) {
        let result = Self::BuildJSToWasmWrapper_Handle_WasmInternalFunction(
            this,
            Handle_WasmInternalFunction::new(),
            V_Context::new_OpIndex(OpIndex::Invalid()),
            Vector_const_OpIndex::new(),
            OptionalV_LazyFrameState::new(),
            LazyDeoptOnThrow::new(false),
            OptionalV_EagerFrameState::new_OpIndex(OpIndex::Invalid()),
        );
        if result.base.valid() {
            AssemblerOpInterface_5af8::Return(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                result.base,
            );
        }
    }

    pub unsafe fn BuildWasmToJSWrapper(this: *mut Self, kind: ImportCallKind, expected_arity: i32, suspend: Suspend) {
        let wasm_count =
            Signature_CanonicalValueType::parameter_count((*this).sig_ as *const Signature_CanonicalValueType) as i32;
        Assembler_3cdf::Bind(
            WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4),
            Assembler_3cdf::NewBlock(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            SourceLocation::CurrentIfDebug(),
        );
        rt::large!(wasm_params, SmallVector_OpIndex_16);
        SmallVector_OpIndex_16::ctor_usize(wasm_params, wasm_count as usize, rt::zeroed!(allocator_OpIndex));
        let _wasm_params = rt::guard(wasm_params);
        let ref_ = AssemblerOpInterface_5af8::Parameter(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            0,
            RegisterRepresentation::Tagged(),
            std::ptr::null::<i8>(),
        );
        for i in 0..wasm_count {
            let rep = WasmGraphBuilderBase_e0c4::RepresentationFor(
                this as *mut WasmGraphBuilderBase_e0c4,
                Signature_CanonicalValueType::GetParam((*this).sig_ as *const Signature_CanonicalValueType, i as usize)
                    .base,
            );
            *SmallVector_OpIndex_16::op_index(wasm_params, i as usize) = AssemblerOpInterface_5af8::Parameter(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                1i32.wrapping_add(i),
                rep,
                std::ptr::null::<i8>(),
            );
        }
        let native_context = V_Context::new_OpIndex(AssemblerOpInterface_5af8::Load(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ref_,
            LoadOp_Kind::TaggedBase(),
            MemoryRepresentation::TaggedPointer(),
            offset_of!(WasmImportData, native_context_) as i32,
        ));
        if kind == import_call_kind::kRuntimeTypeError {
            AssemblerOpInterface_5af8::WasmCallRuntime(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                (*this).base.zone_,
                Runtime::kWasmThrowJSTypeError,
                initializer_list_const_OpIndex::new(),
                native_context,
                CanThrow::new(true),
            );
            AssemblerOpInterface_5af8::Unreachable(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
            );
            return;
        }
        let mut parts =
            WasmGraphBuilderBase_e0c4::BuildSwitchToTheCentralStackIfNeeded(this as *mut WasmGraphBuilderBase_e0c4);
        let old_sp: *mut V_Word64 = get_0_V_Word64_V_Word64(&raw mut parts);
        let old_limit: *mut V_Word64 = get_1_V_Word64_V_Word64(&raw mut parts);
        let mut suspender = OpIndex::Invalid();
        if suspend == kSuspend {
            suspender = AssemblerOpInterface_5af8::Load(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                AssemblerOpInterface_5af8::IsolateField(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    isolate_field_id::kActiveSuspender,
                ),
                LoadOp_Kind::RawAligned(),
                MemoryRepresentation::AnyUncompressedTagged(),
                0,
            );
            if (*v8_flags.p()).stress_wasm_stack_switching.to_bool() {
                let for_stress_testing = AssemblerOpInterface_5af8::TaggedEqual(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    V_MaybeObject::new_Object(AssemblerOpInterface_5af8::LoadTaggedField_Object(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        V_Object::new_OpIndex(suspender),
                        offset_of!(WasmSuspenderObject, resume_) as i32,
                    )),
                    V_MaybeObject::new_Undefined(AssemblerOpInterface_5af8::LoadRoot_0(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                    )),
                );
                {
                    let mut state = rt::room!(AssemblerOpInterface_5af8_ControlFlowHelper_IfState);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface_5af8::ControlFlowHelper_EndIf(
                                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindIf(
                                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConditionWithHint::new(for_stress_testing, branch_hint::kNone),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterface_5af8::WasmCallRuntime(
                                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                Assembler_3cdf::phase_zone(WasmGraphBuilderBase_e0c4::Asm(
                                    this as *mut WasmGraphBuilderBase_e0c4,
                                )),
                                Runtime::kThrowWasmJSPISuspendError,
                                initializer_list_const_OpIndex::new(),
                                native_context,
                                CanThrow::new(true),
                            );
                            AssemblerOpInterface_5af8::Unreachable(
                                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface_5af8::ControlFlowHelper_FinishIfBlock(
                                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
            }
            // If {old_sp} is null, it must be that we were on the central stack
            // before entering the wasm-to-js wrapper, which means that there are JS
            // frames in the current suspender. JS frames cannot be suspended, so
            // trap.
            let active_stack_has_js_frames = AssemblerOpInterface_5af8::WordPtrEqual(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_5af8::IntPtrConstant(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    0,
                )),
                ConstOrV_Word64_usize::new_Word64(*old_sp),
            )
            .base;
            {
                let mut state = rt::room!(AssemblerOpInterface_5af8_ControlFlowHelper_IfState);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface_5af8::ControlFlowHelper_EndIf(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            &raw mut state,
                        );
                    } else if iteration == 0 && {
                        bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindIf(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConditionWithHint::new_OpIndex(active_stack_has_js_frames, branch_hint::kNone),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        AssemblerOpInterface_5af8::WasmCallRuntime(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            Assembler_3cdf::phase_zone(WasmGraphBuilderBase_e0c4::Asm(
                                this as *mut WasmGraphBuilderBase_e0c4,
                            )),
                            Runtime::kThrowWasmJSPISuspendError,
                            initializer_list_const_OpIndex::new(),
                            native_context,
                            CanThrow::new(true),
                        );
                        AssemblerOpInterface_5af8::Unreachable(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterface_5af8::ControlFlowHelper_FinishIfBlock(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            &raw mut state,
                        );
                    }
                    bound = false as i32;
                    iteration = iteration.wrapping_add(1);
                }
            }
            if (*v8_flags.p()).wasm_wasmfx.to_bool() {
                // Also check that potential inactive WasmFX stacks don't contain host
                // frames.
                let isolate = AssemblerOpInterface_5af8::IsolateField(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    isolate_field_id::kIsolateAddress,
                );
                let mut sig = rt::room!(FixedSizeSignature_MachineType_1_1);
                {
                    let mut t_1 = rt::room!(FixedSizeSignature_MachineType_1);
                    FixedSizeSignature_MachineType::Returns_MachineType(&raw mut t_1, MachineType::Int32());
                    FixedSizeSignature_MachineType_1::Params_MachineType(
                        &raw mut sig,
                        &raw mut t_1,
                        MachineType::Pointer(),
                    );
                }
                let has_js_frames = WasmGraphBuilderBase_e0c4::CallC_ExternalReference(
                    this as *mut WasmGraphBuilderBase_e0c4,
                    &raw mut sig as *const MachineSignature,
                    ExternalReference::wasm_suspender_has_js_frames(),
                    initializer_list_OpIndex {
                        __begin_: &[isolate] as *const [OpIndex; 1] as *const OpIndex,
                        __size_: 1,
                    },
                );
                {
                    let mut state = rt::room!(AssemblerOpInterface_5af8_ControlFlowHelper_IfState);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface_5af8::ControlFlowHelper_EndIf(
                                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                &raw mut state,
                            );
                        } else if iteration == 0 && {
                            bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindIf(
                                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConditionWithHint::new_OpIndex(has_js_frames, branch_hint::kNone),
                                &raw mut state,
                            ) as i32;
                            bound
                        } != 0
                        {
                            AssemblerOpInterface_5af8::WasmCallRuntime(
                                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                Assembler_3cdf::phase_zone(WasmGraphBuilderBase_e0c4::Asm(
                                    this as *mut WasmGraphBuilderBase_e0c4,
                                )),
                                Runtime::kThrowWasmJSPISuspendError,
                                initializer_list_const_OpIndex::new(),
                                native_context,
                                CanThrow::new(true),
                            );
                            AssemblerOpInterface_5af8::Unreachable(
                                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface_5af8::ControlFlowHelper_FinishIfBlock(
                                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                &raw mut state,
                            );
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
            }
        }
        let pushed_count: i32 = expected_arity.max(wasm_count);
        // Check that the central stack has enough space for the outgoing parameters
        // when they exceed the deoptimization stack limit slack (otherwise the JS
        // callee's entry stack check is sufficient).
        if (pushed_count.wrapping_add(1) as isize).wrapping_mul(kSystemPointerSize as isize)
            > kStackLimitSlackForDeoptimizationInBytes as isize
        {
            let stack_limit = V_Word64::new_OpIndex(AssemblerOpInterface_5af8::Load(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                AssemblerOpInterface_5af8::IsolateField(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    isolate_field_id::kRealJsLimit,
                ),
                LoadOp_Kind::NotLoadEliminable(&mut LoadOp_Kind::RawAligned()),
                MemoryRepresentation::UintPtr(),
                0,
            ));
            {
                let mut state = rt::room!(AssemblerOpInterface_5af8_ControlFlowHelper_IfState);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface_5af8::ControlFlowHelper_EndIf(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            &raw mut state,
                        );
                    } else if iteration == 0 && {
                        bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindIfNot(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConditionWithHint::new(
                                AssemblerOpInterface_5af8::StackPointerGreaterThan(
                                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                        .base_SelectLoweringReducer_a2e4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    stack_limit,
                                    stack_check_kind::kWasm,
                                ),
                                branch_hint::kTrue,
                            ),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        AssemblerOpInterface_5af8::WasmCallRuntime(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            Assembler_3cdf::phase_zone(WasmGraphBuilderBase_e0c4::Asm(
                                this as *mut WasmGraphBuilderBase_e0c4,
                            )),
                            Runtime::kThrowStackOverflow,
                            initializer_list_const_OpIndex::new(),
                            native_context,
                            CanThrow::new(true),
                        );
                        AssemblerOpInterface_5af8::Unreachable(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterface_5af8::ControlFlowHelper_FinishIfBlock(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            &raw mut state,
                        );
                    }
                    bound = false as i32;
                    iteration = iteration.wrapping_add(1);
                }
            }
        }
        let undefined_node = AssemblerOpInterface_5af8::LoadRoot_0(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
        );
        // 5 extra arguments: receiver, new target, arg count, dispatch handle and
        // context.
        let has_dispatch_handle: bool = if kind == import_call_kind::kUseCallBuiltin { false } else { true };
        rt::large!(args, SmallVector_OpIndex_16);
        SmallVector_OpIndex_16::ctor_usize(
            args,
            pushed_count.wrapping_add(4).wrapping_add(if has_dispatch_handle { 1 } else { 0 }) as usize,
            rt::zeroed!(allocator_OpIndex),
        );
        let _args = rt::guard(args);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        let _cmp = CmpLTImpl_usize_u16(SmallVector_OpIndex_16::size(args), u16::MAX);
        rt::check!(
            _cmp,
            V8_Fatal,
            c"args.size() < std::numeric_limits< decltype(compiler::turboshaft::Operation::input_count)>::max()"
        );
        // Position of the first wasm argument in the JS arguments.
        let mut pos: i32 = if kind == import_call_kind::kUseCallBuiltin { 3 } else { 1 };
        {
            rt::large_temp!(t_2, SmallVector_OpIndex_16);
            pos = Self::AddArgumentNodes(
                this,
                VectorOf_SmallVector_OpIndex_16_ref(args),
                pos,
                {
                    SmallVector_OpIndex_16::ctor_SmallVector_OpIndex_16_ref(t_2.p(), wasm_params);
                    t_2.live()
                },
                (*this).sig_,
                native_context,
            );
        }
        for _ in wasm_count..expected_arity {
            *SmallVector_OpIndex_16::op_index(args, pos as usize) = undefined_node.base;
            pos = pos.wrapping_add(1);
        }
        let callable_node = V_JSFunction::new_OpIndex(AssemblerOpInterface_5af8::Load(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ref_,
            LoadOp_Kind::TaggedBase(),
            MemoryRepresentation::TaggedPointer(),
            offset_of!(WasmImportData, callable_) as i32,
        ));
        let mut call = OpIndex::Invalid();
        match kind {
            import_call_kind::kJSFunction => {
                let call_descriptor = Linkage::GetJSCallDescriptor_u16(
                    Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
                    false,
                    pushed_count.wrapping_add(1),
                    JSParameterCount(expected_arity) as u16,
                    base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
                    Flags_Property_u8::new_Property(Operator::kNoProperties),
                );
                let ts_call_descriptor = TSCallDescriptor::Create(
                    call_descriptor,
                    CanThrow::new(true),
                    LazyDeoptOnThrow::new(false),
                    Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
                    std::ptr::null::<JSWasmCallParameters>(),
                );
                let callee_context = Self::LoadContextFromJSFunction(this, callable_node);
                // Determine receiver at runtime.
                *SmallVector_OpIndex_16::op_index(args, 0) =
                    Self::BuildReceiverNode(this, callable_node, callee_context, undefined_node).base;
                *SmallVector_OpIndex_16::op_index(args, pos as usize) = undefined_node.base;
                pos = pos.wrapping_add(1);
                *SmallVector_OpIndex_16::op_index(args, pos as usize) = AssemblerOpInterface_5af8::Word32Constant(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    JSParameterCount(wasm_count),
                )
                .base;
                pos = pos.wrapping_add(1);
                *SmallVector_OpIndex_16::op_index(args, pos as usize) = AssemblerOpInterface_5af8::Word32Constant_u32(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    *JSDispatchHandle::value_const(kPlaceholderDispatchHandle_.p()),
                )
                .base;
                pos = pos.wrapping_add(1);
                *SmallVector_OpIndex_16::op_index(args, pos as usize) = callee_context.base;
                pos = pos.wrapping_add(1);
                call = AssemblerOpInterface_5af8::Call_AnyOrNone_OptionalV_LazyFrameState(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    V_CallTarget::new_JSFunction(callable_node),
                    OptionalV_LazyFrameState::new_OpIndex(OpIndex::Invalid()),
                    VectorOf_SmallVector_OpIndex_16_ref(args).to_Vector_const_OpIndex_OpIndex(),
                    ts_call_descriptor,
                    OpEffects::new().CanCallAnything(),
                )
                .base;
            }
            import_call_kind::kUseCallBuiltin => {
                let target = WasmGraphBuilderBase_e0c4::GetBuiltinPointerTarget(
                    this as *mut WasmGraphBuilderBase_e0c4,
                    builtin::Call_ReceiverIsAny,
                );
                *SmallVector_OpIndex_16::op_index(args, 0) = callable_node.base;
                *SmallVector_OpIndex_16::op_index(args, 1) = AssemblerOpInterface_5af8::Word32Constant(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    JSParameterCount(wasm_count),
                )
                .base;
                *SmallVector_OpIndex_16::op_index(args, 2) = undefined_node.base;
                let call_descriptor = Linkage::GetStubCallDescriptor(
                    Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
                    &CallTrampolineDescriptor::new().base.base,
                    wasm_count.wrapping_add(1),
                    base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
                    Flags_Property_u8::new_Property(Operator::kNoProperties),
                    stub_call_mode::kCallBuiltinPointer,
                );
                let ts_call_descriptor = TSCallDescriptor::Create(
                    call_descriptor,
                    CanThrow::new(true),
                    LazyDeoptOnThrow::new(false),
                    Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
                    std::ptr::null::<JSWasmCallParameters>(),
                );
                // The native_context is sufficient here, because all kind of callables
                // which depend on the context provide their own context. The context
                // here is only needed if the target is a constructor to throw a
                // TypeError, if the target is a native function, or if the target is a
                // callable JSObject, which can only be constructed by the runtime.
                *SmallVector_OpIndex_16::op_index(args, pos as usize) = native_context.base;
                pos = pos.wrapping_add(1);
                call = AssemblerOpInterface_5af8::Call_AnyOrNone_OptionalV_LazyFrameState(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    V_CallTarget::new_OpIndex(target),
                    OptionalV_LazyFrameState::new_OpIndex(OpIndex::Invalid()),
                    VectorOf_SmallVector_OpIndex_16_ref(args).to_Vector_const_OpIndex_OpIndex(),
                    ts_call_descriptor,
                    OpEffects::new().CanCallAnything(),
                )
                .base;
            }
            _ => {
                FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!());
            }
        }
        if suspend == kSuspend {
            call = Self::BuildSuspend(
                this,
                V_Object::new_OpIndex(call),
                V_Object::new_OpIndex(ref_),
                V_Object::new_OpIndex(suspender),
                old_sp,
                *old_limit,
            )
            .base;
        }
        // Convert the return value(s) back.
        let mut val = OpIndex::new();
        rt::large!(wasm_values, SmallVector_OpIndex_8);
        SmallVector_OpIndex_8::ctor(wasm_values);
        let _wasm_values = rt::guard(wasm_values);
        if Signature_CanonicalValueType::return_count((*this).sig_ as *const Signature_CanonicalValueType) == 0 {
            val = AssemblerOpInterface_5af8::Word32Constant(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                0,
            )
            .base;
        } else if Signature_CanonicalValueType::return_count((*this).sig_ as *const Signature_CanonicalValueType) == 1 {
            let from_js_val = Self::FromJS(
                this,
                V_Object::new_OpIndex(call),
                native_context,
                Signature_CanonicalValueType::GetReturn((*this).sig_ as *const Signature_CanonicalValueType, 0),
                OptionalV_EagerFrameState::new(),
            );
            if !from_js_val.has_value() {
                return;
            }
            val = from_js_val.value();
        } else {
            let fixed_array = Self::BuildMultiReturnFixedArrayFromIterable(this, call, native_context);
            SmallVector_OpIndex_8::resize(
                wasm_values,
                Signature_CanonicalValueType::return_count((*this).sig_ as *const Signature_CanonicalValueType),
            );
            let mut i: u32 = 0;
            while (i as usize)
                < Signature_CanonicalValueType::return_count((*this).sig_ as *const Signature_CanonicalValueType)
            {
                let from_js_val = Self::FromJS(
                    this,
                    AssemblerOpInterface_5af8::LoadFixedArrayElement(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        fixed_array,
                        i as i32,
                    ),
                    native_context,
                    Signature_CanonicalValueType::GetReturn(
                        (*this).sig_ as *const Signature_CanonicalValueType,
                        i as usize,
                    ),
                    OptionalV_EagerFrameState::new(),
                );
                if !from_js_val.has_value() {
                    return;
                }
                *SmallVector_OpIndex_8::op_index(wasm_values, i as usize) = from_js_val.value();
                i = i.wrapping_add(1);
            }
        }
        WasmGraphBuilderBase_e0c4::BuildSwitchBackFromCentralStack(
            this as *mut WasmGraphBuilderBase_e0c4,
            *old_sp,
            *old_limit,
        );
        if Signature_CanonicalValueType::return_count((*this).sig_ as *const Signature_CanonicalValueType) <= 1 {
            AssemblerOpInterface_5af8::Return(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                val,
            );
        } else {
            AssemblerOpInterface_5af8::Return_V_Word32(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                AssemblerOpInterface_5af8::Word32Constant(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    0,
                ),
                VectorOf_SmallVector_OpIndex_8_ref(wasm_values).to_Vector_const_OpIndex_OpIndex(),
            );
        }
    }

    pub unsafe fn BuildWasmStackEntryWrapper(this: *mut Self) {
        Assembler_3cdf::Bind(
            WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4),
            Assembler_3cdf::NewBlock(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            SourceLocation::CurrentIfDebug(),
        );
        let stack_metadata = V_Word64::new_OpIndex(AssemblerOpInterface_5af8::Parameter(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            0,
            RegisterRepresentation::WordPtr(),
            std::ptr::null::<i8>(),
        ));
        let mut arg_buffer = V_Word64::new_OpIndex(AssemblerOpInterface_5af8::Parameter(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            1,
            RegisterRepresentation::WordPtr(),
            std::ptr::null::<i8>(),
        ));
        let func_ref = V_WasmFuncRef::new_OpIndex(AssemblerOpInterface_5af8::Load(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            stack_metadata.base,
            LoadOp_Kind::RawAligned(),
            MemoryRepresentation::UncompressedTaggedPointer(),
            StackMemory::func_ref_offset(),
        ));
        // A a shared wasm object could flow here, but we don't need to mark it as
        // shared for TSAN purposes, because we already did so when it flowed into JS.
        Self::AbortIfNot(
            this,
            AssemblerOpInterface_5af8::HasInstanceType(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V_Object::new_WasmFuncRef(func_ref),
                WASM_FUNC_REF_TYPE,
                SharedFlag::base_new_bool_ref_758fd(false),
            ),
            abort_reason::kUnexpectedInstanceType,
        );
        let mut parts = WasmGraphBuilderBase_e0c4::BuildFunctionTargetAndImplicitArg(
            this as *mut WasmGraphBuilderBase_e0c4,
            WasmGraphBuilderBase_e0c4::LoadInternalFunctionFromFuncRef(
                this as *mut WasmGraphBuilderBase_e0c4,
                func_ref,
                LoadOp_Kind::TaggedBase().Immutable(),
            ),
        );
        let target: *mut V_Word32 = get_0_V_Word32_03e2(&raw mut parts);
        let instance: *mut V_ExposedTrustedObject = get_1_V_Word32_99a5(&raw mut parts);
        let mut args = Zone::AllocateVector_OpIndex_OpIndex_array(
            Assembler_3cdf::phase_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            1usize.wrapping_add(Signature_CanonicalValueType::parameter_count(
                (*this).sig_ as *const Signature_CanonicalValueType,
            )),
        );
        *args.op_index(0) = (*instance).base;
        // Unpack continuation params.
        IterateWasmFXArgBuffer_CanonicalValueType(
            Signature_CanonicalValueType::parameters((*this).sig_ as *const Signature_CanonicalValueType),
            base_FunctionRef_fn_5e21f::base_new_Lambda_Lambda_ref_102_ac45b(
                &WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_675 {
                    this_: this,
                    args: &raw mut args,
                    arg_buffer: &raw mut arg_buffer,
                },
            ),
        );
        let mut returns = Zone::AllocateVector_OpIndex_OpIndex_array(
            Assembler_3cdf::phase_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            Signature_CanonicalValueType::return_count((*this).sig_ as *const Signature_CanonicalValueType),
        );
        Self::BuildCallWasmFromWrapper(
            this,
            Assembler_3cdf::phase_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            (*this).sig_,
            *target,
            args,
            returns,
            OptionalV_LazyFrameState::new(),
            LazyDeoptOnThrow::new(false),
        );
        let mut parts_2 = GetBufferSizeAndAlignmentFor_CanonicalValueType(Signature_CanonicalValueType::returns(
            (*this).sig_ as *const Signature_CanonicalValueType,
        ));
        let size: *mut i32 = get_0_i32_i32(&raw mut parts_2);
        let alignment: *mut i32 = get_1_i32_i32(&raw mut parts_2);
        // The stack is not freed immediately on return, so the pointer stays valid
        // until its use in the parent stack.
        let mut result_buffer = AssemblerOpInterface_5af8::StackSlot(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            *size,
            (2 * kSystemPointerSize).max(*alignment),
            false,
        )
        .base;
        IterateWasmFXArgBuffer_CanonicalValueType(
            Signature_CanonicalValueType::returns((*this).sig_ as *const Signature_CanonicalValueType),
            base_FunctionRef_fn_5e21f::base_new_Lambda_Lambda_ref_102_38c98(
                &WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_695 {
                    this_: this,
                    result_buffer: &raw mut result_buffer,
                    returns: &raw mut returns,
                },
            ),
        );
        Self::CallBuiltin_WasmFXReturnDescriptor_OpIndex(
            this,
            builtin::WasmFXReturn,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            result_buffer,
        );
        AssemblerOpInterface_5af8::Unreachable(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_675 {
    pub this_: *mut WasmWrapperTSGraphBuilder_f352,
    pub args: *mut Vector_OpIndex,
    pub arg_buffer: *mut V_Word64,
}

impl WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_675 {
    #[inline]
    pub unsafe fn call(this: *const Self, index: usize, offset: i32) {
        let type_ =
            Signature_CanonicalValueType::GetParam((*(*this).this_).sig_ as *const Signature_CanonicalValueType, index);
        // On-stack refs are uncompressed.
        let rep: MemoryRepresentation = if type_.base.is_ref() {
            MemoryRepresentation::AnyUncompressedTagged()
        } else {
            MemoryRepresentation::FromMachineType(type_.base.machine_type())
        };
        *(*(*this).args).op_index(index.wrapping_add(1)) = AssemblerOpInterface_5af8::LoadOffHeap(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm((*this).this_ as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            (*(*this).arg_buffer).base,
            offset,
            rep,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_695 {
    pub this_: *mut WasmWrapperTSGraphBuilder_f352,
    pub result_buffer: *mut OpIndex,
    pub returns: *mut Vector_OpIndex,
}

impl WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_695 {
    #[inline]
    pub unsafe fn call(this: *const Self, index: usize, offset: i32) {
        let type_ = Signature_CanonicalValueType::GetReturn(
            (*(*this).this_).sig_ as *const Signature_CanonicalValueType,
            index,
        );
        // On-stack refs are uncompressed.
        let rep: MemoryRepresentation = if type_.base.is_ref() {
            MemoryRepresentation::AnyUncompressedTagged()
        } else {
            MemoryRepresentation::FromMachineType(type_.base.machine_type())
        };
        AssemblerOpInterface_5af8::StoreOffHeap(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm((*this).this_ as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            *(*this).result_buffer,
            *(*(*this).returns).op_index(index),
            rep,
            offset,
        );
    }
}

impl WasmWrapperTSGraphBuilder_f352 {
    pub unsafe fn BuildCapiCallWrapper(this: *mut Self) {
        Assembler_3cdf::Bind(
            WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4),
            Assembler_3cdf::NewBlock(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            SourceLocation::CurrentIfDebug(),
        );
        rt::large!(incoming_params, SmallVector_OpIndex_8);
        SmallVector_OpIndex_8::ctor(incoming_params);
        let _incoming_params = rt::guard(incoming_params);
        // Instance.
        SmallVector_OpIndex_8::push_back(
            incoming_params,
            AssemblerOpInterface_5af8::Parameter(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                0,
                RegisterRepresentation::Tagged(),
                std::ptr::null::<i8>(),
            ),
        );
        // Wasm parameters.
        let mut i: i32 = 0;
        while i < Signature_CanonicalValueType::parameter_count((*this).sig_ as *const Signature_CanonicalValueType)
            as i32
        {
            SmallVector_OpIndex_8::push_back(
                incoming_params,
                AssemblerOpInterface_5af8::Parameter(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    i.wrapping_add(1),
                    WasmGraphBuilderBase_e0c4::RepresentationFor(
                        this as *mut WasmGraphBuilderBase_e0c4,
                        Signature_CanonicalValueType::GetParam(
                            (*this).sig_ as *const Signature_CanonicalValueType,
                            i as usize,
                        )
                        .base,
                    ),
                    std::ptr::null::<i8>(),
                ),
            );
            i = i.wrapping_add(1);
        }
        // Store arguments on our stack, then align the stack for calling to C.
        let mut param_bytes: i32 = 0;
        let range_1 = Signature_CanonicalValueType::parameters((*this).sig_ as *const Signature_CanonicalValueType);
        for type_ in rt::values(range_1.begin(), range_1.end()) {
            param_bytes = param_bytes.wrapping_add(type_.base.value_kind_full_size());
        }
        let mut return_bytes: i32 = 0;
        let range_2 = Signature_CanonicalValueType::returns((*this).sig_ as *const Signature_CanonicalValueType);
        for type_ in rt::values(range_2.begin(), range_2.end()) {
            return_bytes = return_bytes.wrapping_add(type_.base.value_kind_full_size());
        }
        let stack_slot_bytes: i32 = param_bytes.max(return_bytes);
        let values = (if stack_slot_bytes == 0 {
            AssemblerOpInterface_5af8::IntPtrConstant(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                0,
            )
        } else {
            AssemblerOpInterface_5af8::StackSlot(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                stack_slot_bytes,
                kDoubleAlignment as i32,
                false,
            )
        })
        .base;
        let mut offset: i32 = 0;
        let mut i: usize = 0;
        while i < Signature_CanonicalValueType::parameter_count((*this).sig_ as *const Signature_CanonicalValueType) {
            let type_ = Signature_CanonicalValueType::GetParam((*this).sig_ as *const Signature_CanonicalValueType, i);
            // Start from the parameter with index 1 to drop the instance_node.
            Self::SafeStore(
                this,
                offset,
                type_,
                values,
                *SmallVector_OpIndex_8::op_index(incoming_params, i.wrapping_add(1)),
            );
            offset = offset.wrapping_add(type_.base.value_kind_full_size());
            i = i.wrapping_add(1);
        }
        let function_node = AssemblerOpInterface_5af8::LoadTaggedField_Object(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_Object::new_OpIndex(*SmallVector_OpIndex_8::op_index(incoming_params, 0)),
            offset_of!(WasmImportData, callable_) as i32,
        );
        let shared = V_HeapObject::new_SharedFunctionInfo(Self::LoadSharedFunctionInfo(this, function_node));
        let function_data = V_WasmFunctionData::Cast_Object(AssemblerOpInterface_5af8::LoadTrustedPointer(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            shared,
            LoadOp_Kind::TaggedBase(),
            TrustedPointerTagRange::new(kWasmCapiFunctionDataTrustedPointerTag),
            offset_of!(SharedFunctionInfo, trusted_function_data_) as i32,
        ));
        let host_data_foreign = AssemblerOpInterface_5af8::LoadTaggedField_Object(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_Object::new_WasmFunctionData(function_data),
            offset_of!(WasmCapiFunctionData, embedder_data_) as i32,
        );
        let c_entry_fp = V_Word64::new_OpIndex(AssemblerOpInterface_5af8::IsolateField(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            isolate_field_id::kCEntryFP,
        ));
        let fp_value = AssemblerOpInterface_5af8::FramePointer(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
        )
        .base;
        AssemblerOpInterface_5af8::Store(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            c_entry_fp.base,
            fp_value,
            LoadOp_Kind::RawAligned(),
            MemoryRepresentation::UintPtr(),
            kNoWriteBarrier,
            0,
            false,
            kTrustedPointerNullTag,
        );
        let call_target = Self::BuildLoadCallTargetFromExportedFunctionData(this, function_data);
        // Parameters: Address host_data_foreign, Address arguments.
        let mut host_sig = rt::room!(FixedSizeSignature_MachineType_1_2);
        {
            let mut t_1 = rt::room!(FixedSizeSignature_MachineType_1);
            FixedSizeSignature_MachineType::Returns_MachineType(&raw mut t_1, MachineType::Pointer());
            FixedSizeSignature_MachineType_1::Params_MachineType_MachineType(
                &raw mut host_sig,
                &raw mut t_1,
                MachineType::AnyTagged(),
                MachineType::Pointer(),
            );
        }
        let return_value = WasmGraphBuilderBase_e0c4::CallC(
            this as *mut WasmGraphBuilderBase_e0c4,
            &raw mut host_sig as *const MachineSignature,
            call_target.base,
            initializer_list_OpIndex {
                __begin_: &[host_data_foreign.base, values] as *const [OpIndex; 2] as *const OpIndex,
                __size_: 2,
            },
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_5af8_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_5af8::ControlFlowHelper_EndIf(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindIfNot(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_5af8::WordPtrEqual(
                                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word64_usize::new_OpIndex(return_value),
                                ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_5af8::IntPtrConstant(
                                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                        .base_SelectLoweringReducer_a2e4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    0,
                                )),
                            ),
                            branch_hint::kNone,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    let interface_descriptor = WasmRethrowExplicitContextDescriptor::new();
                    let call_descriptor = Linkage::GetStubCallDescriptor(
                        Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(
                            this as *mut WasmGraphBuilderBase_e0c4,
                        )),
                        &raw const interface_descriptor.base.base,
                        StaticCallInterfaceDescriptor_e767::GetStackParameterCount(),
                        base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
                        Flags_Property_u8::new_Property(Operator::kNoProperties),
                        stub_call_mode::kCallBuiltinPointer,
                    );
                    let ts_call_descriptor = TSCallDescriptor::Create(
                        call_descriptor,
                        CanThrow::new(true),
                        LazyDeoptOnThrow::new(false),
                        Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(
                            this as *mut WasmGraphBuilderBase_e0c4,
                        )),
                        std::ptr::null::<JSWasmCallParameters>(),
                    );
                    let rethrow_call_target =
                        Self::GetTargetForBuiltinCall(this, builtin::WasmRethrowExplicitContext).base;
                    let context = V_Context::new_OpIndex(AssemblerOpInterface_5af8::Load(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        *SmallVector_OpIndex_8::op_index(incoming_params, 0),
                        LoadOp_Kind::TaggedBase(),
                        MemoryRepresentation::TaggedPointer(),
                        offset_of!(WasmImportData, native_context_) as i32,
                    ));
                    AssemblerOpInterface_5af8::Call_AnyOrNone(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        V_CallTarget::new_OpIndex(rethrow_call_target),
                        initializer_list_OpIndex {
                            __begin_: &[return_value, context.base] as *const [OpIndex; 2] as *const OpIndex,
                            __size_: 2,
                        },
                        ts_call_descriptor,
                        OpEffects::new().CanCallAnything(),
                    );
                    AssemblerOpInterface_5af8::Unreachable(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_5af8::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        let return_count =
            Signature_CanonicalValueType::return_count((*this).sig_ as *const Signature_CanonicalValueType);
        if return_count == 0 {
            AssemblerOpInterface_5af8::Return(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                AssemblerOpInterface_5af8::Word32Constant(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    0,
                )
                .base,
            );
        } else {
            rt::large!(returns, SmallVector_OpIndex_8);
            SmallVector_OpIndex_8::ctor_usize(returns, return_count, rt::zeroed!(allocator_OpIndex));
            let _returns = rt::guard(returns);
            offset = 0;
            for i in 0..return_count {
                let type_ =
                    Signature_CanonicalValueType::GetReturn((*this).sig_ as *const Signature_CanonicalValueType, i);
                let val = Self::SafeLoad(this, values, offset, type_);
                *SmallVector_OpIndex_8::op_index(returns, i) = val;
                offset = offset.wrapping_add(type_.base.value_kind_full_size());
            }
            AssemblerOpInterface_5af8::Return_V_Word32(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                AssemblerOpInterface_5af8::Word32Constant(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    0,
                ),
                VectorOf_SmallVector_OpIndex_8_ref(returns).to_Vector_const_OpIndex_OpIndex(),
            );
        }
    }

    pub unsafe fn BuildCWasmEntryWrapper(this: *mut Self) {
        Assembler_3cdf::Bind(
            WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4),
            Assembler_3cdf::NewBlock(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            SourceLocation::CurrentIfDebug(),
        );
        let code_entry = V_Word32::new_OpIndex(AssemblerOpInterface_5af8::Parameter(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            kCodeEntry as i32,
            RegisterRepresentation::Word32(),
            std::ptr::null::<i8>(),
        ));
        let object_ref = V_Object::new_OpIndex(AssemblerOpInterface_5af8::Parameter(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            kObjectRef as i32,
            RegisterRepresentation::Tagged(),
            std::ptr::null::<i8>(),
        ));
        let arg_buffer = V_Word64::new_OpIndex(AssemblerOpInterface_5af8::Parameter(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            kArgumentsBuffer as i32,
            RegisterRepresentation::WordPtr(),
            std::ptr::null::<i8>(),
        ));
        let c_entry_fp = V_Word64::new_OpIndex(AssemblerOpInterface_5af8::Parameter(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            kCEntryFp as i32,
            RegisterRepresentation::WordPtr(),
            std::ptr::null::<i8>(),
        ));
        let fp_value = AssemblerOpInterface_5af8::FramePointer(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
        );
        AssemblerOpInterface_5af8::Store(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            fp_value.base,
            c_entry_fp.base,
            LoadOp_Kind::RawAligned(),
            MemoryRepresentation::UintPtr(),
            kNoWriteBarrier,
            TypedFrameConstants::kFirstPushedFrameValueOffset,
            false,
            kTrustedPointerNullTag,
        );
        let wasm_arg_count =
            Signature_CanonicalValueType::parameter_count((*this).sig_ as *const Signature_CanonicalValueType);
        rt::large!(args, SmallVector_OpIndex_16);
        SmallVector_OpIndex_16::ctor_usize(args, wasm_arg_count.wrapping_add(1), rt::zeroed!(allocator_OpIndex));
        let _args = rt::guard(args);
        let mut pos: usize = 0;
        let instance_data = V_WasmTrustedInstanceData::Cast_Object(AssemblerOpInterface_5af8::LoadTrustedPointer(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_HeapObject::Cast_Object(object_ref),
            LoadOp_Kind::TaggedBase().Immutable(),
            TrustedPointerTagRange::new(kWasmTrustedInstanceDataTrustedPointerTag),
            offset_of!(WasmInstanceObject, trusted_data_) as i32,
        ));
        *SmallVector_OpIndex_16::op_index(args, pos) = instance_data.base;
        pos = pos.wrapping_add(1);
        let mut offset: i32 = 0;
        let range_1 = Signature_CanonicalValueType::parameters((*this).sig_ as *const Signature_CanonicalValueType);
        for type_ in rt::values(range_1.begin(), range_1.end()) {
            *SmallVector_OpIndex_16::op_index(args, pos) = Self::SafeLoad(this, arg_buffer.base, offset, type_);
            pos = pos.wrapping_add(1);
            offset = offset.wrapping_add(type_.base.value_kind_full_size());
        }
        let descriptor = TSCallDescriptor::Create(
            GetWasmCallDescriptor_CanonicalValueType(
                Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
                (*this).sig_ as *const Signature_CanonicalValueType,
                kWasmIndirectFunction,
                false,
            ),
            CanThrow::new(true),
            LazyDeoptOnThrow::new(false),
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let catch_block =
            Assembler_3cdf::NewBlock(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4));
        let mut call = OpIndex::new();
        {
            let _scope = rt::scoped(CatchScopeImpl_10fa::new(
                WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4),
                catch_block,
            ));
            let frame_state = OptionalV_LazyFrameState::Nullopt();
            call = AssemblerOpInterface_5af8::Call_AnyOrNone_OptionalV_LazyFrameState(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V_CallTarget::new_Word32(code_entry),
                frame_state,
                VectorOf_SmallVector_OpIndex_16_ref(args).to_Vector_const_OpIndex_OpIndex(),
                descriptor,
                OpEffects::new().CanCallAnything(),
            )
            .base;
        }
        // Handle success: store the return value(s).
        let return_count =
            Signature_CanonicalValueType::return_count((*this).sig_ as *const Signature_CanonicalValueType);
        if return_count == 1 {
            Self::SafeStore(
                this,
                0,
                Signature_CanonicalValueType::GetReturn((*this).sig_ as *const Signature_CanonicalValueType, 0),
                arg_buffer.base,
                call,
            );
        } else if return_count > 1 {
            offset = 0;
            for i in 0..return_count {
                let type_ =
                    Signature_CanonicalValueType::GetReturn((*this).sig_ as *const Signature_CanonicalValueType, i);
                let val = AssemblerOpInterface_5af8::Projection(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    V_Any::new_OpIndex(call),
                    i as u16,
                    WasmGraphBuilderBase_e0c4::RepresentationFor(this as *mut WasmGraphBuilderBase_e0c4, type_.base),
                )
                .base;
                Self::SafeStore(this, offset, type_, arg_buffer.base, val);
                offset = offset.wrapping_add(type_.base.value_kind_full_size());
            }
        }
        AssemblerOpInterface_5af8::Return(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            AssemblerOpInterface_5af8::IntPtrConstant(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                0,
            )
            .base,
        );
        Assembler_3cdf::Bind(
            WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4),
            catch_block,
            SourceLocation::CurrentIfDebug(),
        );
        let exception = AssemblerOpInterface_5af8::CatchBlockBegin(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
        );
        AssemblerOpInterface_5af8::Return(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            exception.base,
        );
    }

    pub unsafe fn BuildJSFastApiCallWrapper(this: *mut Self, callable: DirectHandle_JSReceiver) {
        Assembler_3cdf::Bind(
            WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4),
            Assembler_3cdf::NewBlock(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            SourceLocation::CurrentIfDebug(),
        );
        let import_data = V_WasmImportData::new_OpIndex(AssemblerOpInterface_5af8::Parameter(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            0,
            RegisterRepresentation::Tagged(),
            std::ptr::null::<i8>(),
        ));
        rt::large!(wasm_params, SmallVector_OpIndex_16);
        SmallVector_OpIndex_16::ctor(wasm_params);
        let _wasm_params = rt::guard(wasm_params);
        let mut i: usize = 0;
        while i < Signature_CanonicalValueType::parameter_count((*this).sig_ as *const Signature_CanonicalValueType) {
            SmallVector_OpIndex_16::push_back(
                wasm_params,
                AssemblerOpInterface_5af8::Parameter(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    i.wrapping_add(1) as i32,
                    WasmGraphBuilderBase_e0c4::RepresentationFor(
                        this as *mut WasmGraphBuilderBase_e0c4,
                        Signature_CanonicalValueType::GetParam((*this).sig_ as *const Signature_CanonicalValueType, i)
                            .base,
                    ),
                    std::ptr::null::<i8>(),
                ),
            );
            i = i.wrapping_add(1);
        }
        let native_context = AssemblerOpInterface_5af8::LoadTaggedField_NativeContext(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_Object::new_WasmImportData(import_data),
            offset_of!(WasmImportData, native_context_) as i32,
        );
        let context_address = V_Word64::new_OpIndex(AssemblerOpInterface_5af8::IsolateField(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            isolate_field_id::kContext,
        ));
        AssemblerOpInterface_5af8::StoreOffHeap(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            context_address.base,
            AssemblerOpInterface_5af8::BitcastHeapObjectToWordPtr(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V_HeapObject::new_NativeContext(native_context),
            )
            .base,
            MemoryRepresentation::UintPtr(),
            0,
        );
        let mut target = Tagged_JSFunction::new();
        let mut target_node = V_JSFunction::new();
        let mut receiver_node = V_Object::new();
        let callable_node = AssemblerOpInterface_5af8::LoadTaggedField_JSReceiver(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_Object::new_WasmImportData(import_data),
            offset_of!(WasmImportData, callable_) as i32,
        );
        if IsJSBoundFunction_Tagged_HeapObject(callable.op_deref().base) {
            target = Cast_JSFunction_JSCallable_Tagged(
                JSBoundFunction::bound_target_function(
                    Cast_JSBoundFunction_be18(callable, SourceLocation::CurrentIfDebug())
                        .op_arrow()
                        .op_arrow()
                        .op_arrow(),
                ),
                SourceLocation::CurrentIfDebug(),
            );
            target_node = AssemblerOpInterface_5af8::LoadTaggedField_JSFunction(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V_Object::new_JSReceiver(callable_node),
                offset_of!(JSBoundFunction, bound_target_function_) as i32,
            );
            receiver_node = AssemblerOpInterface_5af8::LoadTaggedField_Object(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V_Object::new_JSReceiver(callable_node),
                offset_of!(JSBoundFunction, bound_this_) as i32,
            );
        } else {
            target = Cast_JSFunction_JSReceiver_Tagged(callable.op_deref(), SourceLocation::CurrentIfDebug());
            target_node = V_JSFunction::Cast_JSReceiver(callable_node);
            receiver_node = V_Object::new_Undefined(AssemblerOpInterface_5af8::LoadRoot_0(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
            ));
        }
        let shared = JSFunction::shared(target.op_arrow());
        let api_func_data = SharedFunctionInfo::api_func_data(shared.op_arrow());
        rt::check!(
            (*v8_flags.p()).wasm_unsafe_fast_api_wrapper.to_bool(),
            V8_Fatal,
            c"v8_flags.wasm_unsafe_fast_api_wrapper"
        );
        let c_function = FunctionTemplateInfo::GetCFunction(api_func_data.op_arrow(), 0);
        let shared_function_info = Self::LoadSharedFunctionInfo(this, V_Object::new_JSFunction(target_node));
        let function_template_info = AssemblerOpInterface_5af8::LoadTaggedField_FunctionTemplateInfo(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_Object::new_SharedFunctionInfo(shared_function_info),
            offset_of!(SharedFunctionInfo, untrusted_function_data_) as i32,
        );
        let api_data_argument = AssemblerOpInterface_5af8::LoadTaggedField_Object(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_Object::new_FunctionTemplateInfo(function_template_info),
            offset_of!(FunctionTemplateInfo, callback_data_) as i32,
        );
        let call_function = FastApiCallFunction { address: c_function.address, signature: c_function.signature };
        let mut parts =
            WasmGraphBuilderBase_e0c4::BuildSwitchToTheCentralStackIfNeeded(this as *mut WasmGraphBuilderBase_e0c4);
        let old_sp: *mut V_Word64 = get_0_V_Word64_V_Word64(&raw mut parts);
        let old_limit: *mut V_Word64 = get_1_V_Word64_V_Word64(&raw mut parts);
        rt::large!(args, SmallVector_OpIndex_16);
        SmallVector_OpIndex_16::ctor(args);
        let _args = rt::guard(args);
        let mut i: u32 = 0;
        while i < (*c_function.signature).ArgumentCount() {
            if i == 0 {
                SmallVector_OpIndex_16::push_back(args, receiver_node.base);
            } else {
                SmallVector_OpIndex_16::push_back(
                    args,
                    *SmallVector_OpIndex_16::op_index(wasm_params, i.wrapping_sub(1) as usize),
                );
            }
            i = i.wrapping_add(1);
        }
        let params = FastApiCallParameters::Create(
            call_function,
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
        );
        // It doesn't really matter what we put into {out_reps}, because we have the
        // FastApiCallLoweringReducer in the assembler stack, and it lowers the node
        // on the fly while ignoring the {out_reps} parameter.
        let mut out_reps = rt::room!(SmallVector_RegisterRepresentation_2);
        SmallVector_RegisterRepresentation_2::ctor(&raw mut out_reps);
        let _out_reps = rt::guard(&raw mut out_reps);
        SmallVector_RegisterRepresentation_2::push_back(&raw mut out_reps, RegisterRepresentation::Word32());
        let return_type = *CFunctionInfo::ReturnInfo(c_function.signature);
        SmallVector_RegisterRepresentation_2::push_back(
            &raw mut out_reps,
            RegisterRepresentation::FromCTypeInfo(return_type, (*(*params).c_signature()).GetInt64Representation()),
        );
        let fast_call_result = V_Tuple_Word32_Any::new_OpIndex(AssemblerOpInterface_5af8::FastApiCall(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_LazyFrameState::new_OpIndex(OpIndex::Invalid()),
            api_data_argument,
            V_Context::new_NativeContext(native_context),
            VectorOf_SmallVector_OpIndex_16_ref(args).to_Vector_const_OpIndex_OpIndex(),
            params,
            VectorOf_e655(&raw mut out_reps).to_Vector_const_RegisterRepresentation_RegisterRepresentation(),
        ));
        // Projection<0> indicates parameter conversion errors. For Wasm, we only
        // choose to use Fast API Calls when parameter conversion cannot fail, so
        // we don't need to check for that here.
        if FlagValues::debug_code.to_bool() {
            let success = AssemblerOpInterface_5af8::Projection_0_Word32_Any(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                fast_call_result,
            );
            let kFailure: u32 = FastApiCallOp::kFailureValue;
            {
                let mut state = rt::room!(AssemblerOpInterface_5af8_ControlFlowHelper_IfState);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface_5af8::ControlFlowHelper_EndIf(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            &raw mut state,
                        );
                    } else if iteration == 0 && {
                        bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindIf(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConditionWithHint::new(
                                AssemblerOpInterface_5af8::Word32Equal(
                                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                        .base_SelectLoweringReducer_a2e4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    ConstOrV_Word32_u32::new_Word32(success),
                                    ConstOrV_Word32_u32::new(kFailure),
                                ),
                                branch_hint::kFalse,
                            ),
                            &raw mut state,
                        ) as i32;
                        bound
                    } != 0
                    {
                        AssemblerOpInterface_5af8::Unreachable(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                        );
                    }
                    if bound != 0 {
                        AssemblerOpInterface_5af8::ControlFlowHelper_FinishIfBlock(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            &raw mut state,
                        );
                    }
                    bound = false as i32;
                    iteration = iteration.wrapping_add(1);
                }
            }
        }
        let value = AssemblerOpInterface_5af8::Projection_1_Word32_Any(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            fast_call_result,
            *SmallVector_RegisterRepresentation_2::back(&raw mut out_reps),
        )
        .base;
        WasmGraphBuilderBase_e0c4::BuildSwitchBackFromCentralStack(
            this as *mut WasmGraphBuilderBase_e0c4,
            *old_sp,
            *old_limit,
        );
        AssemblerOpInterface_5af8::Return(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            value,
        );
    }
}

pub unsafe fn GetBuiltinCallDescriptor(name: Builtin, zone: *mut Zone) -> *const TSCallDescriptor {
    let interface_descriptor = Builtins::CallInterfaceDescriptorFor(name);
    let call_desc = Linkage::GetStubCallDescriptor(
        zone,
        &raw const interface_descriptor,
        interface_descriptor.GetStackParameterCount(),
        base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
        Flags_Property_u8::new_Property(Operator::kNoProperties),
        stub_call_mode::kCallBuiltinPointer,
    );
    TSCallDescriptor::Create(
        call_desc,
        CanThrow::new(false),
        LazyDeoptOnThrow::new(false),
        zone,
        std::ptr::null::<JSWasmCallParameters>(),
    )
}

pub unsafe fn BuildWasmWrapper(
    data: *mut PipelineData,
    graph: *mut Graph,
    sig: *const CanonicalSig,
    wrapper_info: WrapperCompilationInfo,
    callable: DirectHandle_JSReceiver,
) {
    let mut zone = rt::room!(Zone);
    Zone::ctor(&raw mut zone, PipelineData::allocator(data), c"BuildWasmWrapper".as_ptr());
    let _zone = rt::guard(&raw mut zone);
    rt::large!(assembler, Assembler_3cdf);
    Assembler_3cdf::ctor(assembler, data, graph, graph, &raw mut zone);
    let _assembler = rt::guard(assembler);
    let mut builder = rt::room!(WasmWrapperTSGraphBuilder_f352);
    WasmWrapperTSGraphBuilder_f352::ctor(
        &raw mut builder,
        &raw mut zone,
        assembler,
        sig,
        false,
        optional_WasmInlinedFunctionData::new(),
    );
    match wrapper_info.code_kind {
        code_kind::JS_TO_WASM_FUNCTION => {
            WasmWrapperTSGraphBuilder_f352::BuildJSToWasmWrapper(&raw mut builder);
        }
        code_kind::WASM_TO_JS_FUNCTION => {
            if wrapper_info.import_kind == import_call_kind::kWasmToJSFastApi {
                WasmWrapperTSGraphBuilder_f352::BuildJSFastApiCallWrapper(&raw mut builder, callable);
                return;
            }
            WasmWrapperTSGraphBuilder_f352::BuildWasmToJSWrapper(
                &raw mut builder,
                wrapper_info.import_kind,
                wrapper_info.expected_arity,
                wrapper_info.suspend,
            );
        }
        code_kind::WASM_TO_CAPI_FUNCTION => {
            WasmWrapperTSGraphBuilder_f352::BuildCapiCallWrapper(&raw mut builder);
        }
        code_kind::C_WASM_ENTRY => {
            WasmWrapperTSGraphBuilder_f352::BuildCWasmEntryWrapper(&raw mut builder);
        }
        code_kind::WASM_STACK_ENTRY => {
            WasmWrapperTSGraphBuilder_f352::BuildWasmStackEntryWrapper(&raw mut builder);
        }
        _ => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmInlinedFunctionData {
    pub native_module: *mut NativeModule,
    pub function_index: u32,
    pub js_caller_frame_state: V_EagerFrameState,
    pub shared_fct_info: Handle_SharedFunctionInfo,
    pub call_pos: SourcePosition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBodyInliningResult {
    pub success: bool,
    pub result: OptionalV_Any,
}

impl WasmBodyInliningResult {
    #[inline]
    pub unsafe fn new() -> Self { Self { success: false, result: OptionalV_Any::Nullopt() } }

    #[inline]
    pub unsafe fn Failed() -> Self { Self { success: false, result: OptionalV_Any::Nullopt() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperTSGraphBuilder_7f7d {
    pub base: WasmGraphBuilderBase_9559,
    pub is_inlining_into_js_: bool,
    pub sig_: *const CanonicalSig,
    pub inlined_function_data_: optional_WasmInlinedFunctionData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperTSGraphBuilder_f352 {
    pub base: WasmGraphBuilderBase_e0c4,
    pub is_inlining_into_js_: bool,
    pub sig_: *const CanonicalSig,
    pub inlined_function_data_: optional_WasmInlinedFunctionData,
}

impl WasmWrapperTSGraphBuilder_7f7d {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        assembler: *mut Assembler_GraphVisitor_242c,
        sig: *const CanonicalSig,
        is_inlining_into_js: bool,
        inlined_function_data: optional_WasmInlinedFunctionData,
    ) {
        *(this as *mut WasmGraphBuilderBase_9559) = WasmGraphBuilderBase_9559::new(zone, assembler);
        (*this).is_inlining_into_js_ = is_inlining_into_js;
        (*this).sig_ = sig;
        (*this).inlined_function_data_ = inlined_function_data;
    }
}

impl WasmWrapperTSGraphBuilder_f352 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        assembler: *mut Assembler_3cdf,
        sig: *const CanonicalSig,
        is_inlining_into_js: bool,
        inlined_function_data: optional_WasmInlinedFunctionData,
    ) {
        *(this as *mut WasmGraphBuilderBase_e0c4) = WasmGraphBuilderBase_e0c4::new(zone, assembler);
        (*this).is_inlining_into_js_ = is_inlining_into_js;
        (*this).sig_ = sig;
        (*this).inlined_function_data_ = inlined_function_data;
    }
}

impl WasmWrapperTSGraphBuilder_7f7d {
    #[inline]
    pub unsafe fn GetTargetForBuiltinCall(this: *mut Self, builtin: Builtin) -> V_Word64 {
        WasmGraphBuilderBase_9559::GetTargetForBuiltinCall(
            this as *mut WasmGraphBuilderBase_9559,
            builtin,
            stub_call_mode::kCallBuiltinPointer,
        )
    }
}

impl WasmWrapperTSGraphBuilder_f352 {
    #[inline]
    pub unsafe fn GetTargetForBuiltinCall(this: *mut Self, builtin: Builtin) -> V_Word64 {
        WasmGraphBuilderBase_e0c4::GetTargetForBuiltinCall(
            this as *mut WasmGraphBuilderBase_e0c4,
            builtin,
            stub_call_mode::kCallBuiltinPointer,
        )
    }
}

impl WasmWrapperTSGraphBuilder_7f7d {
    #[inline]
    pub unsafe fn CallBuiltin_d1fa(
        this: *mut Self,
        name: Builtin,
        properties: Flags_Property_u8,
        args: V_Number,
        args_4: V_Object,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase_9559::Asm(
                this as *mut WasmGraphBuilderBase_9559,
            )),
            &WasmAllocateJSArrayDescriptor::new().base.base,
            0,
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: CanThrow = if op_and_Flags_Property_u8_ref_Property(properties, Operator::kNoThrow).to_u8() != 0
        {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase_9559::Asm(
                this as *mut WasmGraphBuilderBase_9559,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::GetTargetForBuiltinCall(this, name);
        AssemblerOpInterface_531a::Call_AnyOrNone(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_CallTarget::new_Word64(call_target),
            initializer_list_OpIndex {
                __begin_: &[args.base, args_4.base] as *const [OpIndex; 2] as *const OpIndex,
                __size_: 2,
            },
            ts_call_descriptor,
            OpEffects::new().CanCallAnything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn CallBuiltin_0da5(
        this: *mut Self,
        name: Builtin,
        properties: Flags_Property_u8,
        args: OpIndex,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase_9559::Asm(
                this as *mut WasmGraphBuilderBase_9559,
            )),
            &WasmFloat32ToNumberDescriptor::new().base.base,
            0,
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: CanThrow = if op_and_Flags_Property_u8_ref_Property(properties, Operator::kNoThrow).to_u8() != 0
        {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase_9559::Asm(
                this as *mut WasmGraphBuilderBase_9559,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::GetTargetForBuiltinCall(this, name);
        AssemblerOpInterface_531a::Call_AnyOrNone(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_CallTarget::new_Word64(call_target),
            initializer_list_OpIndex { __begin_: &[args] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 },
            ts_call_descriptor,
            OpEffects::new().CanCallAnything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn CallBuiltin_19e2(
        this: *mut Self,
        name: Builtin,
        properties: Flags_Property_u8,
        args: OpIndex,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase_9559::Asm(
                this as *mut WasmGraphBuilderBase_9559,
            )),
            &WasmFloat64ToTaggedDescriptor::new().base.base,
            0,
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: CanThrow = if op_and_Flags_Property_u8_ref_Property(properties, Operator::kNoThrow).to_u8() != 0
        {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase_9559::Asm(
                this as *mut WasmGraphBuilderBase_9559,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::GetTargetForBuiltinCall(this, name);
        AssemblerOpInterface_531a::Call_AnyOrNone(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_CallTarget::new_Word64(call_target),
            initializer_list_OpIndex { __begin_: &[args] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 },
            ts_call_descriptor,
            OpEffects::new().CanCallAnything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn CallBuiltin_aaae(
        this: *mut Self,
        name: Builtin,
        properties: Flags_Property_u8,
        args: V_Word32,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase_9559::Asm(
                this as *mut WasmGraphBuilderBase_9559,
            )),
            &WasmInt32ToHeapNumberDescriptor::new().base.base,
            0,
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: CanThrow = if op_and_Flags_Property_u8_ref_Property(properties, Operator::kNoThrow).to_u8() != 0
        {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase_9559::Asm(
                this as *mut WasmGraphBuilderBase_9559,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::GetTargetForBuiltinCall(this, name);
        AssemblerOpInterface_531a::Call_AnyOrNone(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_CallTarget::new_Word64(call_target),
            initializer_list_OpIndex { __begin_: &[args.base] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 },
            ts_call_descriptor,
            OpEffects::new().CanCallAnything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn CallBuiltin_1864(
        this: *mut Self,
        name: Builtin,
        properties: Flags_Property_u8,
        args: V_WasmInternalFunction,
        args_4: V_Context,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase_9559::Asm(
                this as *mut WasmGraphBuilderBase_9559,
            )),
            &WasmInternalFunctionCreateExternalDescriptor::new().base.base,
            0,
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: CanThrow = if op_and_Flags_Property_u8_ref_Property(properties, Operator::kNoThrow).to_u8() != 0
        {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase_9559::Asm(
                this as *mut WasmGraphBuilderBase_9559,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::GetTargetForBuiltinCall(this, name);
        AssemblerOpInterface_531a::Call_AnyOrNone(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_CallTarget::new_Word64(call_target),
            initializer_list_OpIndex {
                __begin_: &[args.base, args_4.base] as *const [OpIndex; 2] as *const OpIndex,
                __size_: 2,
            },
            ts_call_descriptor,
            OpEffects::new().CanCallAnything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn CallBuiltin_07ed(
        this: *mut Self,
        name: Builtin,
        properties: Flags_Property_u8,
        args: V_Object,
        args_4: V_Context,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase_9559::Asm(
                this as *mut WasmGraphBuilderBase_9559,
            )),
            &WasmTaggedNonSmiToInt32Descriptor::new().base.base,
            0,
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: CanThrow = if op_and_Flags_Property_u8_ref_Property(properties, Operator::kNoThrow).to_u8() != 0
        {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase_9559::Asm(
                this as *mut WasmGraphBuilderBase_9559,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::GetTargetForBuiltinCall(this, name);
        AssemblerOpInterface_531a::Call_AnyOrNone(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_CallTarget::new_Word64(call_target),
            initializer_list_OpIndex {
                __begin_: &[args.base, args_4.base] as *const [OpIndex; 2] as *const OpIndex,
                __size_: 2,
            },
            ts_call_descriptor,
            OpEffects::new().CanCallAnything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn CallBuiltin_950d(
        this: *mut Self,
        name: Builtin,
        properties: Flags_Property_u8,
        args: V_Object,
        args_4: V_Context,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase_9559::Asm(
                this as *mut WasmGraphBuilderBase_9559,
            )),
            &WasmTaggedToFloat64Descriptor::new().base.base,
            0,
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: CanThrow = if op_and_Flags_Property_u8_ref_Property(properties, Operator::kNoThrow).to_u8() != 0
        {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase_9559::Asm(
                this as *mut WasmGraphBuilderBase_9559,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::GetTargetForBuiltinCall(this, name);
        AssemblerOpInterface_531a::Call_AnyOrNone(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_CallTarget::new_Word64(call_target),
            initializer_list_OpIndex {
                __begin_: &[args.base, args_4.base] as *const [OpIndex; 2] as *const OpIndex,
                __size_: 2,
            },
            ts_call_descriptor,
            OpEffects::new().CanCallAnything(),
        )
        .base
    }
}

impl WasmWrapperTSGraphBuilder_f352 {
    #[inline]
    pub unsafe fn CallBuiltin_ec62(
        this: *mut Self,
        name: Builtin,
        properties: Flags_Property_u8,
        args: OpIndex,
        args_4: V_Smi,
        args_5: V_Context,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            &IterableToFixedArrayForWasmDescriptor::new().base.base,
            0,
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: CanThrow = if op_and_Flags_Property_u8_ref_Property(properties, Operator::kNoThrow).to_u8() != 0
        {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::GetTargetForBuiltinCall(this, name);
        AssemblerOpInterface_5af8::Call_AnyOrNone(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_CallTarget::new_Word64(call_target),
            initializer_list_OpIndex {
                __begin_: &[args, args_4.base, args_5.base] as *const [OpIndex; 3] as *const OpIndex,
                __size_: 3,
            },
            ts_call_descriptor,
            OpEffects::new().CanCallAnything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn CallBuiltin_8f04(
        this: *mut Self,
        name: Builtin,
        properties: Flags_Property_u8,
        args: V_Number,
        args_4: V_Object,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            &WasmAllocateJSArrayDescriptor::new().base.base,
            0,
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: CanThrow = if op_and_Flags_Property_u8_ref_Property(properties, Operator::kNoThrow).to_u8() != 0
        {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::GetTargetForBuiltinCall(this, name);
        AssemblerOpInterface_5af8::Call_AnyOrNone(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_CallTarget::new_Word64(call_target),
            initializer_list_OpIndex {
                __begin_: &[args.base, args_4.base] as *const [OpIndex; 2] as *const OpIndex,
                __size_: 2,
            },
            ts_call_descriptor,
            OpEffects::new().CanCallAnything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn CallBuiltin_WasmFXReturnDescriptor_OpIndex(
        this: *mut Self,
        name: Builtin,
        properties: Flags_Property_u8,
        args: OpIndex,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            &WasmFXReturnDescriptor::new().base.base,
            0,
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: CanThrow = if op_and_Flags_Property_u8_ref_Property(properties, Operator::kNoThrow).to_u8() != 0
        {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::GetTargetForBuiltinCall(this, name);
        AssemblerOpInterface_5af8::Call_AnyOrNone(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_CallTarget::new_Word64(call_target),
            initializer_list_OpIndex { __begin_: &[args] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 },
            ts_call_descriptor,
            OpEffects::new().CanCallAnything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn CallBuiltin_3c16(
        this: *mut Self,
        name: Builtin,
        properties: Flags_Property_u8,
        args: OpIndex,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            &WasmFloat32ToNumberDescriptor::new().base.base,
            0,
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: CanThrow = if op_and_Flags_Property_u8_ref_Property(properties, Operator::kNoThrow).to_u8() != 0
        {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::GetTargetForBuiltinCall(this, name);
        AssemblerOpInterface_5af8::Call_AnyOrNone(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_CallTarget::new_Word64(call_target),
            initializer_list_OpIndex { __begin_: &[args] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 },
            ts_call_descriptor,
            OpEffects::new().CanCallAnything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn CallBuiltin_2a86(
        this: *mut Self,
        name: Builtin,
        properties: Flags_Property_u8,
        args: OpIndex,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            &WasmFloat64ToTaggedDescriptor::new().base.base,
            0,
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: CanThrow = if op_and_Flags_Property_u8_ref_Property(properties, Operator::kNoThrow).to_u8() != 0
        {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::GetTargetForBuiltinCall(this, name);
        AssemblerOpInterface_5af8::Call_AnyOrNone(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_CallTarget::new_Word64(call_target),
            initializer_list_OpIndex { __begin_: &[args] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 },
            ts_call_descriptor,
            OpEffects::new().CanCallAnything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn CallBuiltin_87bd(
        this: *mut Self,
        name: Builtin,
        properties: Flags_Property_u8,
        args: V_Word32,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            &WasmInt32ToHeapNumberDescriptor::new().base.base,
            0,
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: CanThrow = if op_and_Flags_Property_u8_ref_Property(properties, Operator::kNoThrow).to_u8() != 0
        {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::GetTargetForBuiltinCall(this, name);
        AssemblerOpInterface_5af8::Call_AnyOrNone(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_CallTarget::new_Word64(call_target),
            initializer_list_OpIndex { __begin_: &[args.base] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 },
            ts_call_descriptor,
            OpEffects::new().CanCallAnything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn CallBuiltin_1886(
        this: *mut Self,
        name: Builtin,
        properties: Flags_Property_u8,
        args: V_WasmInternalFunction,
        args_4: V_Context,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            &WasmInternalFunctionCreateExternalDescriptor::new().base.base,
            0,
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: CanThrow = if op_and_Flags_Property_u8_ref_Property(properties, Operator::kNoThrow).to_u8() != 0
        {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::GetTargetForBuiltinCall(this, name);
        AssemblerOpInterface_5af8::Call_AnyOrNone(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_CallTarget::new_Word64(call_target),
            initializer_list_OpIndex {
                __begin_: &[args.base, args_4.base] as *const [OpIndex; 2] as *const OpIndex,
                __size_: 2,
            },
            ts_call_descriptor,
            OpEffects::new().CanCallAnything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn CallBuiltin_c720(
        this: *mut Self,
        name: Builtin,
        properties: Flags_Property_u8,
        args: V_Object,
        args_4: V_Context,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            &WasmTaggedNonSmiToInt32Descriptor::new().base.base,
            0,
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: CanThrow = if op_and_Flags_Property_u8_ref_Property(properties, Operator::kNoThrow).to_u8() != 0
        {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::GetTargetForBuiltinCall(this, name);
        AssemblerOpInterface_5af8::Call_AnyOrNone(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_CallTarget::new_Word64(call_target),
            initializer_list_OpIndex {
                __begin_: &[args.base, args_4.base] as *const [OpIndex; 2] as *const OpIndex,
                __size_: 2,
            },
            ts_call_descriptor,
            OpEffects::new().CanCallAnything(),
        )
        .base
    }

    #[inline]
    pub unsafe fn CallBuiltin_41ac(
        this: *mut Self,
        name: Builtin,
        properties: Flags_Property_u8,
        args: V_Object,
        args_4: V_Context,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            &WasmTaggedToFloat64Descriptor::new().base.base,
            0,
            base_Flags_Flag_u32_e813d::new_Flag(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: CanThrow = if op_and_Flags_Property_u8_ref_Property(properties, Operator::kNoThrow).to_u8() != 0
        {
            CanThrow::new(false)
        } else {
            CanThrow::new(true)
        };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            LazyDeoptOnThrow::new(false),
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::GetTargetForBuiltinCall(this, name);
        AssemblerOpInterface_5af8::Call_AnyOrNone(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_CallTarget::new_Word64(call_target),
            initializer_list_OpIndex {
                __begin_: &[args.base, args_4.base] as *const [OpIndex; 2] as *const OpIndex,
                __size_: 2,
            },
            ts_call_descriptor,
            OpEffects::new().CanCallAnything(),
        )
        .base
    }
}

impl WasmWrapperTSGraphBuilder_7f7d {
    // Generate a call to the AllocateJSArray builtin.
    #[inline]
    pub unsafe fn BuildCallAllocateJSArray(this: *mut Self, array_length: V_Number, context: V_Object) -> V_JSArray {
        // Since we don't check that args will fit in an array,
        // we make sure this is true based on statically known limits.
        V_JSArray::new_OpIndex(Self::CallBuiltin_d1fa(
            this,
            builtin::WasmAllocateJSArray,
            Flags_Property_u8::new_Property(Operator::kEliminatable),
            array_length,
            context,
        ))
    }
}

impl WasmWrapperTSGraphBuilder_f352 {
    #[inline]
    pub unsafe fn BuildCallAllocateJSArray(this: *mut Self, array_length: V_Number, context: V_Object) -> V_JSArray {
        // Since we don't check that args will fit in an array,
        // we make sure this is true based on statically known limits.
        V_JSArray::new_OpIndex(Self::CallBuiltin_8f04(
            this,
            builtin::WasmAllocateJSArray,
            Flags_Property_u8::new_Property(Operator::kEliminatable),
            array_length,
            context,
        ))
    }
}

impl WasmWrapperTSGraphBuilder_7f7d {
    #[inline]
    pub unsafe fn HeapNumberToFloat64(this: *mut Self, input: V_HeapNumber) -> V_Float64 {
        AssemblerOpInterface_531a::LoadField_Float64(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_Object::new_HeapNumber(input),
            &AccessBuilder::ForHeapNumberValue(),
        )
    }
}

impl WasmWrapperTSGraphBuilder_f352 {
    #[inline]
    pub unsafe fn HeapNumberToFloat64(this: *mut Self, input: V_HeapNumber) -> V_Float64 {
        AssemblerOpInterface_5af8::LoadField_Float64(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_Object::new_HeapNumber(input),
            &AccessBuilder::ForHeapNumberValue(),
        )
    }
}

impl WasmWrapperTSGraphBuilder_7f7d {
    // Jumps to `done` with the Smi value equal to `input` if `input` is in i31
    // range, otherwise falls through.
    #[inline]
    pub unsafe fn CanonicalizeHeapNumber(this: *mut Self, input: V_HeapNumber, done: *mut Label_Object) {
        rt::large!(not_i31, Label);
        Label::ctor_3c35(
            not_i31,
            WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559),
            LabelBase_0::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _not_i31 = rt::guard(not_i31);
        // The heap number might be shared, but we already checked its map, so no
        // need to mark the Load as shared here.
        let float_value = AssemblerOpInterface_531a::LoadHeapNumberValue(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            input,
        );
        // Check if value is integral.
        let int_value = AssemblerOpInterface_531a::TruncateFloat64ToInt32OverflowUndefined(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Float64_f64::new_Float64(float_value),
        );
        let is_integral = AssemblerOpInterface_531a::Float64Equal(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Float64_f64::new_Float64(float_value),
            ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface_531a::ChangeInt32ToFloat64(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(int_value),
            )),
        );
        AssemblerOpInterface_531a::ControlFlowHelper_GotoIfNot_Label(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConditionWithHint::new(is_integral, branch_hint::kNone),
            not_i31,
            rt::zeroed!(tuple),
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_531a_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_531a::ControlFlowHelper_EndIf(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_531a::ControlFlowHelper_BindIf(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_531a::Word32Equal(
                                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                    .base_GraphVisitor_6ba4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new_Word32(int_value),
                                ConstOrV_Word32_u32::new(0),
                            ),
                            branch_hint::kNone,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    let is_minus_zero = AssemblerOpInterface_531a::Int32LessThan(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_531a::Float64ExtractHighWord32(
                            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                .base_GraphVisitor_6ba4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Float64_f64::new_Float64(float_value),
                        )),
                        ConstOrV_Word32_u32::new(0),
                    );
                    AssemblerOpInterface_531a::ControlFlowHelper_GotoIf_Label(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(is_minus_zero, branch_hint::kNone),
                        not_i31,
                        rt::zeroed!(tuple),
                    );
                    AssemblerOpInterface_531a::ControlFlowHelper_Goto_Label_Object(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        done,
                        &tuple_V_Object::new_V_Smi_0(AssemblerOpInterface_531a::TagSmi(
                            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                .base_GraphVisitor_6ba4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word32_u32::new_Word32(int_value),
                        )),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_531a::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        AssemblerOpInterface_531a::ControlFlowHelper_GotoIfNot_Label(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConditionWithHint::new(
                AssemblerOpInterface_531a::Int32LessThanOrEqual(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new(kInt31MinValue as u32),
                    ConstOrV_Word32_u32::new_Word32(int_value),
                ),
                branch_hint::kNone,
            ),
            not_i31,
            rt::zeroed!(tuple),
        );
        AssemblerOpInterface_531a::ControlFlowHelper_GotoIfNot_Label(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConditionWithHint::new(
                AssemblerOpInterface_531a::Int32LessThanOrEqual(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_Word32(int_value),
                    ConstOrV_Word32_u32::new(kInt31MaxValue as u32),
                ),
                branch_hint::kNone,
            ),
            not_i31,
            rt::zeroed!(tuple),
        );
        AssemblerOpInterface_531a::ControlFlowHelper_Goto_Label_Object(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            done,
            &tuple_V_Object::new_V_Smi_0(AssemblerOpInterface_531a::TagSmi(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(int_value),
            )),
        );
        let mut parts = AssemblerOpInterface_531a::ControlFlowHelper_Bind_Label(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            not_i31,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_183: *mut bool = get_0_bool_1102(&raw mut parts);
    }
}

impl WasmWrapperTSGraphBuilder_f352 {
    #[inline]
    pub unsafe fn CanonicalizeHeapNumber(this: *mut Self, input: V_HeapNumber, done: *mut Label_Object) {
        rt::large!(not_i31, Label);
        Label::ctor_eae7(
            not_i31,
            WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4),
            LabelBase_0::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _not_i31 = rt::guard(not_i31);
        // The heap number might be shared, but we already checked its map, so no
        // need to mark the Load as shared here.
        let float_value = AssemblerOpInterface_5af8::LoadHeapNumberValue(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            input,
        );
        // Check if value is integral.
        let int_value = AssemblerOpInterface_5af8::TruncateFloat64ToInt32OverflowUndefined(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Float64_f64::new_Float64(float_value),
        );
        let is_integral = AssemblerOpInterface_5af8::Float64Equal(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Float64_f64::new_Float64(float_value),
            ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface_5af8::ChangeInt32ToFloat64(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(int_value),
            )),
        );
        AssemblerOpInterface_5af8::ControlFlowHelper_GotoIfNot_Label(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConditionWithHint::new(is_integral, branch_hint::kNone),
            not_i31,
            rt::zeroed!(tuple),
        );
        {
            let mut state = rt::room!(AssemblerOpInterface_5af8_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_5af8::ControlFlowHelper_EndIf(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindIf(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_5af8::Word32Equal(
                                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Word32_u32::new_Word32(int_value),
                                ConstOrV_Word32_u32::new(0),
                            ),
                            branch_hint::kNone,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    let is_minus_zero = AssemblerOpInterface_5af8::Int32LessThan(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_5af8::Float64ExtractHighWord32(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Float64_f64::new_Float64(float_value),
                        )),
                        ConstOrV_Word32_u32::new(0),
                    );
                    AssemblerOpInterface_5af8::ControlFlowHelper_GotoIf_Label(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(is_minus_zero, branch_hint::kNone),
                        not_i31,
                        rt::zeroed!(tuple),
                    );
                    AssemblerOpInterface_5af8::ControlFlowHelper_Goto_Label_Object(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        done,
                        &tuple_V_Object::new_V_Smi_0(AssemblerOpInterface_5af8::TagSmi(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word32_u32::new_Word32(int_value),
                        )),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_5af8::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        AssemblerOpInterface_5af8::ControlFlowHelper_GotoIfNot_Label(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConditionWithHint::new(
                AssemblerOpInterface_5af8::Int32LessThanOrEqual(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new(kInt31MinValue as u32),
                    ConstOrV_Word32_u32::new_Word32(int_value),
                ),
                branch_hint::kNone,
            ),
            not_i31,
            rt::zeroed!(tuple),
        );
        AssemblerOpInterface_5af8::ControlFlowHelper_GotoIfNot_Label(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConditionWithHint::new(
                AssemblerOpInterface_5af8::Int32LessThanOrEqual(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_Word32(int_value),
                    ConstOrV_Word32_u32::new(kInt31MaxValue as u32),
                ),
                branch_hint::kNone,
            ),
            not_i31,
            rt::zeroed!(tuple),
        );
        AssemblerOpInterface_5af8::ControlFlowHelper_Goto_Label_Object(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            done,
            &tuple_V_Object::new_V_Smi_0(AssemblerOpInterface_5af8::TagSmi(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word32_u32::new_Word32(int_value),
            )),
        );
        let mut parts = AssemblerOpInterface_5af8::ControlFlowHelper_Bind_Label(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            not_i31,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_183: *mut bool = get_0_bool_1102(&raw mut parts);
    }
}

impl WasmWrapperTSGraphBuilder_7f7d {
    // If the object is shared, jumps to `done` with `input`, otherwise falls back
    // to `fallback`.
    #[inline]
    pub unsafe fn EnsureObjectSharedness(
        this: *mut Self,
        input: V_HeapObject,
        done: *mut Label_Object,
        fallback: *mut Label,
    ) {
        // Bail out for read-only objects.
        let lower32 = AssemblerOpInterface_531a::TruncateWordPtrToWord32(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_531a::BitcastTaggedToWordPtr(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V_Object::new_HeapObject(input),
            )),
        );
        AssemblerOpInterface_531a::ControlFlowHelper_GotoIf_Label_Object(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConditionWithHint::new(
                AssemblerOpInterface_531a::Uint32LessThan(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_Word32(lower32),
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_531a::Word32Constant_u32(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        kContiguousReadOnlyReservationSize as u32,
                    )),
                ),
                branch_hint::kNone,
            ),
            done,
            &tuple_V_Object::new_V_HeapObject_ref_0(input),
        );
        // Bail out for already-shared objects.
        let flags = AssemblerOpInterface_531a::LoadPageFlags(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            input,
        );
        let page_flags = AssemblerOpInterface_531a::WordPtrBitwiseAnd(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word64_usize::new_Word64(flags),
            ConstOrV_Word64_usize::new(MemoryChunk::kInSharedHeap.to_usize()),
        );
        AssemblerOpInterface_531a::ControlFlowHelper_GotoIf_Label(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConditionWithHint::new(
                AssemblerOpInterface_531a::WordPtrEqual(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word64_usize::new_Word64(page_flags),
                    ConstOrV_Word64_usize::new(0),
                ),
                branch_hint::kFalse,
            ),
            fallback,
            rt::zeroed!(tuple),
        );
        AssemblerOpInterface_531a::ControlFlowHelper_Goto_Label_Object(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            done,
            &tuple_V_Object::new_V_HeapObject_ref_0(input),
        );
    }
}

impl WasmWrapperTSGraphBuilder_f352 {
    #[inline]
    pub unsafe fn EnsureObjectSharedness(
        this: *mut Self,
        input: V_HeapObject,
        done: *mut Label_Object,
        fallback: *mut Label,
    ) {
        // Bail out for read-only objects.
        let lower32 = AssemblerOpInterface_5af8::TruncateWordPtrToWord32(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_5af8::BitcastTaggedToWordPtr(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V_Object::new_HeapObject(input),
            )),
        );
        AssemblerOpInterface_5af8::ControlFlowHelper_GotoIf_Label_Object(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConditionWithHint::new(
                AssemblerOpInterface_5af8::Uint32LessThan(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_Word32(lower32),
                    ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_5af8::Word32Constant_u32(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        kContiguousReadOnlyReservationSize as u32,
                    )),
                ),
                branch_hint::kNone,
            ),
            done,
            &tuple_V_Object::new_V_HeapObject_ref_0(input),
        );
        // Bail out for already-shared objects.
        let flags = AssemblerOpInterface_5af8::LoadPageFlags(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            input,
        );
        let page_flags = AssemblerOpInterface_5af8::WordPtrBitwiseAnd(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word64_usize::new_Word64(flags),
            ConstOrV_Word64_usize::new(MemoryChunk::kInSharedHeap.to_usize()),
        );
        AssemblerOpInterface_5af8::ControlFlowHelper_GotoIf_Label(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConditionWithHint::new(
                AssemblerOpInterface_5af8::WordPtrEqual(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word64_usize::new_Word64(page_flags),
                    ConstOrV_Word64_usize::new(0),
                ),
                branch_hint::kFalse,
            ),
            fallback,
            rt::zeroed!(tuple),
        );
        AssemblerOpInterface_5af8::ControlFlowHelper_Goto_Label_Object(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            done,
            &tuple_V_Object::new_V_HeapObject_ref_0(input),
        );
    }
}

impl WasmWrapperTSGraphBuilder_7f7d {
    // Checks that the object is shared or not according to `type`. If not, jumps
    // to `type_error`. Assumes the object cannot be allocated in read-only space.
    #[inline]
    pub unsafe fn CheckWasmObjectSharedness(
        this: *mut Self,
        input: V_HeapObject,
        type_: CanonicalValueType,
        type_error: *mut Label,
    ) {
        if (*v8_flags.p()).wasm_shared.to_bool() {
            let flags = AssemblerOpInterface_531a::LoadPageFlags(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                input,
            );
            let page_flags = AssemblerOpInterface_531a::WordPtrBitwiseAnd(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_Word64(flags),
                ConstOrV_Word64_usize::new(MemoryChunk::kInSharedHeap.to_usize()),
            );
            if *SharedFlag::to_bool_ref(&type_.base.is_shared()) {
                AssemblerOpInterface_531a::ControlFlowHelper_GotoIf_Label(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_531a::WordPtrEqual(
                            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                .base_GraphVisitor_6ba4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word64_usize::new_Word64(page_flags),
                            ConstOrV_Word64_usize::new(0),
                        ),
                        branch_hint::kNone,
                    ),
                    type_error,
                    rt::zeroed!(tuple),
                );
            } else {
                AssemblerOpInterface_531a::ControlFlowHelper_GotoIfNot_Label(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_531a::WordPtrEqual(
                            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                .base_GraphVisitor_6ba4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word64_usize::new_Word64(page_flags),
                            ConstOrV_Word64_usize::new(0),
                        ),
                        branch_hint::kNone,
                    ),
                    type_error,
                    rt::zeroed!(tuple),
                );
            }
            // Wasm GC objects (structs/arrays) are currently never allocated in
            // read-only space. Verify this invariant to guard against future changes
            // where constant Wasm objects might be placed in RO space.
            // TSA_DCHECK is only usable in isolate-dependent code.
            if !PipelineData::isolate(Assembler_GraphVisitor_242c::data(WasmGraphBuilderBase_9559::Asm(
                this as *mut WasmGraphBuilderBase_9559,
            )))
            .is_null()
            {}
        }
    }
}

impl WasmWrapperTSGraphBuilder_f352 {
    #[inline]
    pub unsafe fn CheckWasmObjectSharedness(
        this: *mut Self,
        input: V_HeapObject,
        type_: CanonicalValueType,
        type_error: *mut Label,
    ) {
        if (*v8_flags.p()).wasm_shared.to_bool() {
            let flags = AssemblerOpInterface_5af8::LoadPageFlags(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                input,
            );
            let page_flags = AssemblerOpInterface_5af8::WordPtrBitwiseAnd(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_Word64(flags),
                ConstOrV_Word64_usize::new(MemoryChunk::kInSharedHeap.to_usize()),
            );
            if *SharedFlag::to_bool_ref(&type_.base.is_shared()) {
                AssemblerOpInterface_5af8::ControlFlowHelper_GotoIf_Label(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_5af8::WordPtrEqual(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word64_usize::new_Word64(page_flags),
                            ConstOrV_Word64_usize::new(0),
                        ),
                        branch_hint::kNone,
                    ),
                    type_error,
                    rt::zeroed!(tuple),
                );
            } else {
                AssemblerOpInterface_5af8::ControlFlowHelper_GotoIfNot_Label(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_5af8::WordPtrEqual(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word64_usize::new_Word64(page_flags),
                            ConstOrV_Word64_usize::new(0),
                        ),
                        branch_hint::kNone,
                    ),
                    type_error,
                    rt::zeroed!(tuple),
                );
            }
            // Wasm GC objects (structs/arrays) are currently never allocated in
            // read-only space. Verify this invariant to guard against future changes
            // where constant Wasm objects might be placed in RO space.
            // TSA_DCHECK is only usable in isolate-dependent code.
            if !PipelineData::isolate(Assembler_3cdf::data(WasmGraphBuilderBase_e0c4::Asm(
                this as *mut WasmGraphBuilderBase_e0c4,
            )))
            .is_null()
            {}
        }
    }
}

impl WasmWrapperTSGraphBuilder_7f7d {
    #[inline]
    pub unsafe fn UnwrapCustomMap(this: *mut Self, wrapper: V_Object) -> V_WasmCustomMap {
        let custom_map = V_WasmCustomMap::new_OpIndex(AssemblerOpInterface_531a::Load(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            wrapper.base,
            LoadOp_Kind::TaggedBase().Immutable(),
            MemoryRepresentation::TaggedPointer(),
            offset_of!(WasmCustomMapWrapper, wrapped_) as i32,
        ));
        custom_map
    }
}

impl WasmWrapperTSGraphBuilder_f352 {
    #[inline]
    pub unsafe fn UnwrapCustomMap(this: *mut Self, wrapper: V_Object) -> V_WasmCustomMap {
        let custom_map = V_WasmCustomMap::new_OpIndex(AssemblerOpInterface_5af8::Load(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            wrapper.base,
            LoadOp_Kind::TaggedBase().Immutable(),
            MemoryRepresentation::TaggedPointer(),
            offset_of!(WasmCustomMapWrapper, wrapped_) as i32,
        ));
        custom_map
    }
}

impl WasmWrapperTSGraphBuilder_7f7d {
    // {input} must already be non-i31.
    #[inline]
    pub unsafe fn BuildCheckIndexedStructOrArray(
        this: *mut Self,
        mut input: V_Object,
        type_: CanonicalValueType,
        done: *mut Label_Object,
        type_error: *mut Label,
    ) {
        let type_canonicalizer = GetTypeCanonicalizer();
        let is_descriptor: bool = (*v8_flags.p()).wasm_merged_descriptors.to_bool()
            && TypeCanonicalizer::is_descriptor(type_canonicalizer, type_.ref_index());
        if is_descriptor {
            AssemblerOpInterface_531a::ControlFlowHelper_GotoIfNot_Label(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConditionWithHint::new(
                    AssemblerOpInterface_531a::HasInstanceType(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        input,
                        WASM_CUSTOM_MAP_WRAPPER_TYPE,
                        SharedFlag::base_new_bool_ref_758fd(false),
                    ),
                    branch_hint::kNone,
                ),
                type_error,
                rt::zeroed!(tuple),
            );
            input = V_Object::new_WasmCustomMap(Self::UnwrapCustomMap(this, input));
        }
        let object_map = Self::LoadMap(this, input);
        // Fetch the canonical-types array from isolate roots.
        let canonical_rtts = AssemblerOpInterface_531a::LoadRoot_1134(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
        );
        let cached_map = V_Object::Cast_Any(AssemblerOpInterface_531a::LoadField_Any(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_Object::new_WeakFixedArray(canonical_rtts),
            &AccessBuilder::ForWeakFixedArraySlot(type_.ref_index().base.index as i32),
        ));
        let supertype_rtt = AssemblerOpInterface_531a::BitcastWordPtrToTagged_Map(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_531a::WordPtrBitwiseAnd(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_531a::BitcastTaggedToWordPtr(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    cached_map,
                )),
                ConstOrV_Word64_usize::new(!kWeakHeapObjectMask),
            )),
        );
        AssemblerOpInterface_531a::ControlFlowHelper_GotoIf_Label_Object(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConditionWithHint::new(
                AssemblerOpInterface_531a::TaggedEqual(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    V_MaybeObject::new_Map(object_map),
                    V_MaybeObject::new_Map(supertype_rtt),
                ),
                branch_hint::kNone,
            ),
            done,
            &tuple_V_Object::new_V_Object_ref_0(input),
        );
        if type_.base.is_exact() {
            AssemblerOpInterface_531a::ControlFlowHelper_Goto_Label(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                type_error,
                rt::zeroed!(tuple),
            );
            return;
        }
        if !is_descriptor {
            let instance_type = AssemblerOpInterface_531a::LoadInstanceTypeField(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                object_map,
            );
            let mut expected_instance_type: InstanceType = 0;
            match type_.base.ref_type_kind() {
                ref_type_kind::kStruct => {
                    expected_instance_type = WASM_STRUCT_TYPE;
                }
                ref_type_kind::kArray => {
                    expected_instance_type = WASM_ARRAY_TYPE;
                }
                ref_type_kind::kCont | ref_type_kind::kFunction | ref_type_kind::kOther => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
            AssemblerOpInterface_531a::ControlFlowHelper_GotoIfNot_Label(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConditionWithHint::new(
                    AssemblerOpInterface_531a::Word32Equal(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(instance_type),
                        ConstOrV_Word32_u32::new(expected_instance_type as u32),
                    ),
                    branch_hint::kNone,
                ),
                type_error,
                rt::zeroed!(tuple),
            );
        }
        let rtt_depth = TypeCanonicalizer::GetSubtypingDepth_Slow(type_canonicalizer, type_.ref_index());
        let type_info = AssemblerOpInterface_531a::LoadWasmTypeInfo(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            object_map,
        );
        if rtt_depth as u32 >= kMinimumSupertypeArraySize {
            let supertypes_length = AssemblerOpInterface_531a::UntagSmi(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V_Smi::new_OpIndex(AssemblerOpInterface_531a::Load(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    type_info.base,
                    LoadOp_Kind::TaggedBase().Immutable(),
                    MemoryRepresentation::TaggedSigned(),
                    offset_of!(WasmTypeInfo, supertypes_length_) as i32,
                )),
            );
            AssemblerOpInterface_531a::ControlFlowHelper_GotoIfNot_Label(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConditionWithHint::new(
                    AssemblerOpInterface_531a::Uint32LessThan(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new(rtt_depth as u32),
                        ConstOrV_Word32_u32::new_Word32(supertypes_length),
                    ),
                    branch_hint::kNone,
                ),
                type_error,
                rt::zeroed!(tuple),
            );
        }
        let maybe_match = V_Object::new_OpIndex(AssemblerOpInterface_531a::Load(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            type_info.base,
            LoadOp_Kind::TaggedBase().Immutable(),
            MemoryRepresentation::TaggedPointer(),
            WasmTypeInfo::kSupertypesOffset.wrapping_add(kTaggedSize.wrapping_mul(rtt_depth as i32)),
        ));
        AssemblerOpInterface_531a::ControlFlowHelper_GotoIf_Label_Object(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConditionWithHint::new(
                AssemblerOpInterface_531a::TaggedEqual(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    V_MaybeObject::new_Object(maybe_match),
                    V_MaybeObject::new_Map(supertype_rtt),
                ),
                branch_hint::kNone,
            ),
            done,
            &tuple_V_Object::new_V_Object_ref_0(input),
        );
        AssemblerOpInterface_531a::ControlFlowHelper_Goto_Label(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            type_error,
            rt::zeroed!(tuple),
        );
    }
}

impl WasmWrapperTSGraphBuilder_f352 {
    #[inline]
    pub unsafe fn BuildCheckIndexedStructOrArray(
        this: *mut Self,
        mut input: V_Object,
        type_: CanonicalValueType,
        done: *mut Label_Object,
        type_error: *mut Label,
    ) {
        let type_canonicalizer = GetTypeCanonicalizer();
        let is_descriptor: bool = (*v8_flags.p()).wasm_merged_descriptors.to_bool()
            && TypeCanonicalizer::is_descriptor(type_canonicalizer, type_.ref_index());
        if is_descriptor {
            AssemblerOpInterface_5af8::ControlFlowHelper_GotoIfNot_Label(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConditionWithHint::new(
                    AssemblerOpInterface_5af8::HasInstanceType(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        input,
                        WASM_CUSTOM_MAP_WRAPPER_TYPE,
                        SharedFlag::base_new_bool_ref_758fd(false),
                    ),
                    branch_hint::kNone,
                ),
                type_error,
                rt::zeroed!(tuple),
            );
            input = V_Object::new_WasmCustomMap(Self::UnwrapCustomMap(this, input));
        }
        let object_map = Self::LoadMap(this, input);
        // Fetch the canonical-types array from isolate roots.
        let canonical_rtts = AssemblerOpInterface_5af8::LoadRoot_1134(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
        );
        let cached_map = V_Object::Cast_Any(AssemblerOpInterface_5af8::LoadField_Any(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_Object::new_WeakFixedArray(canonical_rtts),
            &AccessBuilder::ForWeakFixedArraySlot(type_.ref_index().base.index as i32),
        ));
        let supertype_rtt = AssemblerOpInterface_5af8::BitcastWordPtrToTagged_Map(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_5af8::WordPtrBitwiseAnd(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_5af8::BitcastTaggedToWordPtr(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    cached_map,
                )),
                ConstOrV_Word64_usize::new(!kWeakHeapObjectMask),
            )),
        );
        AssemblerOpInterface_5af8::ControlFlowHelper_GotoIf_Label_Object(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConditionWithHint::new(
                AssemblerOpInterface_5af8::TaggedEqual(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    V_MaybeObject::new_Map(object_map),
                    V_MaybeObject::new_Map(supertype_rtt),
                ),
                branch_hint::kNone,
            ),
            done,
            &tuple_V_Object::new_V_Object_ref_0(input),
        );
        if type_.base.is_exact() {
            AssemblerOpInterface_5af8::ControlFlowHelper_Goto_Label(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                type_error,
                rt::zeroed!(tuple),
            );
            return;
        }
        if !is_descriptor {
            let instance_type = AssemblerOpInterface_5af8::LoadInstanceTypeField(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                object_map,
            );
            let mut expected_instance_type: InstanceType = 0;
            match type_.base.ref_type_kind() {
                ref_type_kind::kStruct => {
                    expected_instance_type = WASM_STRUCT_TYPE;
                }
                ref_type_kind::kArray => {
                    expected_instance_type = WASM_ARRAY_TYPE;
                }
                ref_type_kind::kCont | ref_type_kind::kFunction | ref_type_kind::kOther => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
            AssemblerOpInterface_5af8::ControlFlowHelper_GotoIfNot_Label(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConditionWithHint::new(
                    AssemblerOpInterface_5af8::Word32Equal(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new_Word32(instance_type),
                        ConstOrV_Word32_u32::new(expected_instance_type as u32),
                    ),
                    branch_hint::kNone,
                ),
                type_error,
                rt::zeroed!(tuple),
            );
        }
        let rtt_depth = TypeCanonicalizer::GetSubtypingDepth_Slow(type_canonicalizer, type_.ref_index());
        let type_info = AssemblerOpInterface_5af8::LoadWasmTypeInfo(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            object_map,
        );
        if rtt_depth as u32 >= kMinimumSupertypeArraySize {
            let supertypes_length = AssemblerOpInterface_5af8::UntagSmi(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V_Smi::new_OpIndex(AssemblerOpInterface_5af8::Load(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    type_info.base,
                    LoadOp_Kind::TaggedBase().Immutable(),
                    MemoryRepresentation::TaggedSigned(),
                    offset_of!(WasmTypeInfo, supertypes_length_) as i32,
                )),
            );
            AssemblerOpInterface_5af8::ControlFlowHelper_GotoIfNot_Label(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConditionWithHint::new(
                    AssemblerOpInterface_5af8::Uint32LessThan(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConstOrV_Word32_u32::new(rtt_depth as u32),
                        ConstOrV_Word32_u32::new_Word32(supertypes_length),
                    ),
                    branch_hint::kNone,
                ),
                type_error,
                rt::zeroed!(tuple),
            );
        }
        let maybe_match = V_Object::new_OpIndex(AssemblerOpInterface_5af8::Load(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            type_info.base,
            LoadOp_Kind::TaggedBase().Immutable(),
            MemoryRepresentation::TaggedPointer(),
            WasmTypeInfo::kSupertypesOffset.wrapping_add(kTaggedSize.wrapping_mul(rtt_depth as i32)),
        ));
        AssemblerOpInterface_5af8::ControlFlowHelper_GotoIf_Label_Object(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConditionWithHint::new(
                AssemblerOpInterface_5af8::TaggedEqual(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    V_MaybeObject::new_Object(maybe_match),
                    V_MaybeObject::new_Map(supertype_rtt),
                ),
                branch_hint::kNone,
            ),
            done,
            &tuple_V_Object::new_V_Object_ref_0(input),
        );
        AssemblerOpInterface_5af8::ControlFlowHelper_Goto_Label(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            type_error,
            rt::zeroed!(tuple),
        );
    }
}

impl WasmWrapperTSGraphBuilder_7f7d {
    #[inline]
    pub unsafe fn BuildChangeTaggedToFloat32(
        this: *mut Self,
        value: V_Object,
        context: V_Context,
        caller_frame_state: OptionalV_EagerFrameState,
    ) -> V_Float32 {
        let _cmp = CmpEQImpl_bool_bool((*this).is_inlining_into_js_, caller_frame_state.base.base.valid());
        rt::check!(_cmp, V8_Fatal, c"is_inlining_into_js_ == caller_frame_state.valid()");
        let mut result = rt::room!(ScopedVar_Float32_5e7f);
        ScopedVar_Float32_5e7f::ctor(&raw mut result, this, ConstOrV_Float32_f32::new_Float32(V_Float32::Invalid()));
        let _result = rt::guard(&raw mut result);
        {
            let mut state = rt::room!(AssemblerOpInterface_531a_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_531a::ControlFlowHelper_EndIf(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_531a::ControlFlowHelper_BindIf(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_531a::IsSmi(
                                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                    .base_GraphVisitor_6ba4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                value,
                            ),
                            branch_hint::kNone,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    // TODO(dlehmann,wasm-runtime): If `ChangeInt32ToFloat32(x)` is exactly
                    // equivalent to `TruncateFloat64ToFloat32(ChangeInt32ToFloat64(x))`, we
                    // could `TruncateFloat64ToFloat32(BuildChangeTaggedToFloat64(x))` and
                    // get rid of this separate function, but I am not 100% sure whether that
                    // is a valid optimization so we conservatively keep it.
                    Var_Float32_76c0::op_assign(
                        &raw mut result.base,
                        ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface_531a::ChangeInt32ToFloat32(
                            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                .base_GraphVisitor_6ba4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_531a::UntagSmi(
                                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                    .base_GraphVisitor_6ba4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                V_Smi::Cast_Object(value),
                            )),
                        )),
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface_531a::ControlFlowHelper_BindElse(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    // A a shared wasm object could flow here, but we don't need to mark it as
                    // shared for TSAN purposes, because we already did so when it flowed into
                    // JS.
                    let map = Self::LoadMap(this, value);
                    // TODO(thibaudm): Handle map packing.
                    let is_heap_number = AssemblerOpInterface_531a::IsHeapNumberMap(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        V_Object::new_Map(map),
                    );
                    if caller_frame_state.base.base.valid() {
                        AssemblerOpInterface_531a::DeoptimizeIfNot_DeoptimizeReason(
                            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                .base_GraphVisitor_6ba4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            is_heap_number,
                            caller_frame_state.value(),
                            deoptimize_reason::kNotANumber,
                            &FeedbackSource::new(),
                        );
                        Var_Float32_76c0::op_assign(
                            &raw mut result.base,
                            ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface_531a::TruncateFloat64ToFloat32(
                                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                    .base_GraphVisitor_6ba4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Float64_f64::new_Float64(Self::HeapNumberToFloat64(
                                    this,
                                    V_HeapNumber::Cast_Object(value),
                                )),
                            )),
                        );
                    } else {
                        {
                            let mut state = rt::room!(AssemblerOpInterface_531a_ControlFlowHelper_IfState);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface_531a::ControlFlowHelper_EndIf(
                                        &raw mut (*WasmGraphBuilderBase_9559::Asm(
                                            this as *mut WasmGraphBuilderBase_9559,
                                        ))
                                        .base_GraphVisitor_6ba4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                        &raw mut state,
                                    );
                                } else if iteration == 0 && {
                                    bound = AssemblerOpInterface_531a::ControlFlowHelper_BindIf(
                                        &raw mut (*WasmGraphBuilderBase_9559::Asm(
                                            this as *mut WasmGraphBuilderBase_9559,
                                        ))
                                        .base_GraphVisitor_6ba4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                        ConditionWithHint::new(is_heap_number, branch_hint::kTrue),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    Var_Float32_76c0::op_assign(
                                        &raw mut result.base,
                                        ConstOrV_Float32_f32::new_Float32(
                                            AssemblerOpInterface_531a::TruncateFloat64ToFloat32(
                                                &raw mut (*WasmGraphBuilderBase_9559::Asm(
                                                    this as *mut WasmGraphBuilderBase_9559,
                                                ))
                                                .base_GraphVisitor_6ba4
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                                ConstOrV_Float64_f64::new_Float64(Self::HeapNumberToFloat64(
                                                    this,
                                                    V_HeapNumber::Cast_Object(value),
                                                )),
                                            ),
                                        ),
                                    );
                                } else if iteration == 1 && {
                                    bound = AssemblerOpInterface_531a::ControlFlowHelper_BindElse(
                                        &raw mut (*WasmGraphBuilderBase_9559::Asm(
                                            this as *mut WasmGraphBuilderBase_9559,
                                        ))
                                        .base_GraphVisitor_6ba4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    Var_Float32_76c0::op_assign(
                                        &raw mut result.base,
                                        ConstOrV_Float32_f32::new_Float32(
                                            AssemblerOpInterface_531a::TruncateFloat64ToFloat32(
                                                &raw mut (*WasmGraphBuilderBase_9559::Asm(
                                                    this as *mut WasmGraphBuilderBase_9559,
                                                ))
                                                .base_GraphVisitor_6ba4
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                                ConstOrV_Float64_f64::new_OpIndex(Self::CallBuiltin_950d(
                                                    this,
                                                    builtin::WasmTaggedToFloat64,
                                                    Flags_Property_u8::new_Property(Operator::kNoProperties),
                                                    value,
                                                    context,
                                                )),
                                            ),
                                        ),
                                    );
                                }
                                if bound != 0 {
                                    AssemblerOpInterface_531a::ControlFlowHelper_FinishIfBlock(
                                        &raw mut (*WasmGraphBuilderBase_9559::Asm(
                                            this as *mut WasmGraphBuilderBase_9559,
                                        ))
                                        .base_GraphVisitor_6ba4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                        &raw mut state,
                                    );
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                    }
                }
                if bound != 0 {
                    AssemblerOpInterface_531a::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        Var_Float32_76c0::to_V_Float32_Float32(&raw const result.base)
    }
}

impl WasmWrapperTSGraphBuilder_f352 {
    #[inline]
    pub unsafe fn BuildChangeTaggedToFloat32(
        this: *mut Self,
        value: V_Object,
        context: V_Context,
        caller_frame_state: OptionalV_EagerFrameState,
    ) -> V_Float32 {
        let _cmp = CmpEQImpl_bool_bool((*this).is_inlining_into_js_, caller_frame_state.base.base.valid());
        rt::check!(_cmp, V8_Fatal, c"is_inlining_into_js_ == caller_frame_state.valid()");
        let mut result = rt::room!(ScopedVar_Float32_23b4);
        ScopedVar_Float32_23b4::ctor(&raw mut result, this, ConstOrV_Float32_f32::new_Float32(V_Float32::Invalid()));
        let _result = rt::guard(&raw mut result);
        {
            let mut state = rt::room!(AssemblerOpInterface_5af8_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_5af8::ControlFlowHelper_EndIf(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindIf(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_5af8::IsSmi(
                                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                value,
                            ),
                            branch_hint::kNone,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    // TODO(dlehmann,wasm-runtime): If `ChangeInt32ToFloat32(x)` is exactly
                    // equivalent to `TruncateFloat64ToFloat32(ChangeInt32ToFloat64(x))`, we
                    // could `TruncateFloat64ToFloat32(BuildChangeTaggedToFloat64(x))` and
                    // get rid of this separate function, but I am not 100% sure whether that
                    // is a valid optimization so we conservatively keep it.
                    Var_Float32_c488::op_assign(
                        &raw mut result.base,
                        ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface_5af8::ChangeInt32ToFloat32(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_5af8::UntagSmi(
                                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                V_Smi::Cast_Object(value),
                            )),
                        )),
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindElse(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    // A a shared wasm object could flow here, but we don't need to mark it as
                    // shared for TSAN purposes, because we already did so when it flowed into
                    // JS.
                    let map = Self::LoadMap(this, value);
                    // TODO(thibaudm): Handle map packing.
                    let is_heap_number = AssemblerOpInterface_5af8::IsHeapNumberMap(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        V_Object::new_Map(map),
                    );
                    if caller_frame_state.base.base.valid() {
                        AssemblerOpInterface_5af8::DeoptimizeIfNot_DeoptimizeReason(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            is_heap_number,
                            caller_frame_state.value(),
                            deoptimize_reason::kNotANumber,
                            &FeedbackSource::new(),
                        );
                        Var_Float32_c488::op_assign(
                            &raw mut result.base,
                            ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface_5af8::TruncateFloat64ToFloat32(
                                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                ConstOrV_Float64_f64::new_Float64(Self::HeapNumberToFloat64(
                                    this,
                                    V_HeapNumber::Cast_Object(value),
                                )),
                            )),
                        );
                    } else {
                        {
                            let mut state = rt::room!(AssemblerOpInterface_5af8_ControlFlowHelper_IfState);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface_5af8::ControlFlowHelper_EndIf(
                                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(
                                            this as *mut WasmGraphBuilderBase_e0c4,
                                        ))
                                        .base_SelectLoweringReducer_a2e4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                        &raw mut state,
                                    );
                                } else if iteration == 0 && {
                                    bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindIf(
                                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(
                                            this as *mut WasmGraphBuilderBase_e0c4,
                                        ))
                                        .base_SelectLoweringReducer_a2e4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                        ConditionWithHint::new(is_heap_number, branch_hint::kTrue),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    Var_Float32_c488::op_assign(
                                        &raw mut result.base,
                                        ConstOrV_Float32_f32::new_Float32(
                                            AssemblerOpInterface_5af8::TruncateFloat64ToFloat32(
                                                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(
                                                    this as *mut WasmGraphBuilderBase_e0c4,
                                                ))
                                                .base_SelectLoweringReducer_a2e4
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                                ConstOrV_Float64_f64::new_Float64(Self::HeapNumberToFloat64(
                                                    this,
                                                    V_HeapNumber::Cast_Object(value),
                                                )),
                                            ),
                                        ),
                                    );
                                } else if iteration == 1 && {
                                    bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindElse(
                                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(
                                            this as *mut WasmGraphBuilderBase_e0c4,
                                        ))
                                        .base_SelectLoweringReducer_a2e4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    Var_Float32_c488::op_assign(
                                        &raw mut result.base,
                                        ConstOrV_Float32_f32::new_Float32(
                                            AssemblerOpInterface_5af8::TruncateFloat64ToFloat32(
                                                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(
                                                    this as *mut WasmGraphBuilderBase_e0c4,
                                                ))
                                                .base_SelectLoweringReducer_a2e4
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base
                                                .base,
                                                ConstOrV_Float64_f64::new_OpIndex(Self::CallBuiltin_41ac(
                                                    this,
                                                    builtin::WasmTaggedToFloat64,
                                                    Flags_Property_u8::new_Property(Operator::kNoProperties),
                                                    value,
                                                    context,
                                                )),
                                            ),
                                        ),
                                    );
                                }
                                if bound != 0 {
                                    AssemblerOpInterface_5af8::ControlFlowHelper_FinishIfBlock(
                                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(
                                            this as *mut WasmGraphBuilderBase_e0c4,
                                        ))
                                        .base_SelectLoweringReducer_a2e4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                        &raw mut state,
                                    );
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                    }
                }
                if bound != 0 {
                    AssemblerOpInterface_5af8::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        Var_Float32_c488::to_V_Float32_Float32(&raw const result.base)
    }
}

impl WasmWrapperTSGraphBuilder_7f7d {
    #[inline]
    pub unsafe fn BuildChangeTaggedToFloat64(
        this: *mut Self,
        value: V_Object,
        context: V_Context,
        caller_frame_state: OptionalV_EagerFrameState,
    ) -> V_Float64 {
        let _cmp = CmpEQImpl_bool_bool((*this).is_inlining_into_js_, caller_frame_state.base.base.valid());
        rt::check!(_cmp, V8_Fatal, c"is_inlining_into_js_ == caller_frame_state.valid()");
        let mut result = rt::room!(ScopedVar_Float64_c933);
        ScopedVar_Float64_c933::ctor(&raw mut result, this, ConstOrV_Float64_f64::new_Float64(V_Float64::Invalid()));
        let _result = rt::guard(&raw mut result);
        {
            let mut state = rt::room!(AssemblerOpInterface_531a_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_531a::ControlFlowHelper_EndIf(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_531a::ControlFlowHelper_BindIf(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_531a::IsSmi(
                                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                    .base_GraphVisitor_6ba4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                value,
                            ),
                            branch_hint::kNone,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    Var_Float64_2448::op_assign(
                        &raw mut result.base,
                        ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface_531a::ChangeInt32ToFloat64(
                            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                .base_GraphVisitor_6ba4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_531a::UntagSmi(
                                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                    .base_GraphVisitor_6ba4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                V_Smi::Cast_Object(value),
                            )),
                        )),
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface_531a::ControlFlowHelper_BindElse(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    // A a shared wasm object could flow here, but we don't need to mark it as
                    // shared for TSAN purposes, because we already did so when it flowed into
                    // JS.
                    let map = Self::LoadMap(this, value);
                    // TODO(thibaudm): Handle map packing.
                    let is_heap_number = AssemblerOpInterface_531a::IsHeapNumberMap(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        V_Object::new_Map(map),
                    );
                    if caller_frame_state.base.base.valid() {
                        AssemblerOpInterface_531a::DeoptimizeIfNot_DeoptimizeReason(
                            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                .base_GraphVisitor_6ba4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            is_heap_number,
                            caller_frame_state.value(),
                            deoptimize_reason::kNotANumber,
                            &FeedbackSource::new(),
                        );
                        Var_Float64_2448::op_assign(
                            &raw mut result.base,
                            ConstOrV_Float64_f64::new_Float64(Self::HeapNumberToFloat64(
                                this,
                                V_HeapNumber::Cast_Object(value),
                            )),
                        );
                    } else {
                        {
                            let mut state = rt::room!(AssemblerOpInterface_531a_ControlFlowHelper_IfState);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface_531a::ControlFlowHelper_EndIf(
                                        &raw mut (*WasmGraphBuilderBase_9559::Asm(
                                            this as *mut WasmGraphBuilderBase_9559,
                                        ))
                                        .base_GraphVisitor_6ba4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                        &raw mut state,
                                    );
                                } else if iteration == 0 && {
                                    bound = AssemblerOpInterface_531a::ControlFlowHelper_BindIf(
                                        &raw mut (*WasmGraphBuilderBase_9559::Asm(
                                            this as *mut WasmGraphBuilderBase_9559,
                                        ))
                                        .base_GraphVisitor_6ba4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                        ConditionWithHint::new(is_heap_number, branch_hint::kTrue),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    Var_Float64_2448::op_assign(
                                        &raw mut result.base,
                                        ConstOrV_Float64_f64::new_Float64(Self::HeapNumberToFloat64(
                                            this,
                                            V_HeapNumber::Cast_Object(value),
                                        )),
                                    );
                                } else if iteration == 1 && {
                                    bound = AssemblerOpInterface_531a::ControlFlowHelper_BindElse(
                                        &raw mut (*WasmGraphBuilderBase_9559::Asm(
                                            this as *mut WasmGraphBuilderBase_9559,
                                        ))
                                        .base_GraphVisitor_6ba4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    Var_Float64_2448::op_assign(
                                        &raw mut result.base,
                                        ConstOrV_Float64_f64::new_OpIndex(Self::CallBuiltin_950d(
                                            this,
                                            builtin::WasmTaggedToFloat64,
                                            Flags_Property_u8::new_Property(Operator::kNoProperties),
                                            value,
                                            context,
                                        )),
                                    );
                                }
                                if bound != 0 {
                                    AssemblerOpInterface_531a::ControlFlowHelper_FinishIfBlock(
                                        &raw mut (*WasmGraphBuilderBase_9559::Asm(
                                            this as *mut WasmGraphBuilderBase_9559,
                                        ))
                                        .base_GraphVisitor_6ba4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                        &raw mut state,
                                    );
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                    }
                }
                if bound != 0 {
                    AssemblerOpInterface_531a::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        Var_Float64_2448::to_V_Float64_Float64(&raw const result.base)
    }
}

impl WasmWrapperTSGraphBuilder_f352 {
    #[inline]
    pub unsafe fn BuildChangeTaggedToFloat64(
        this: *mut Self,
        value: V_Object,
        context: V_Context,
        caller_frame_state: OptionalV_EagerFrameState,
    ) -> V_Float64 {
        let _cmp = CmpEQImpl_bool_bool((*this).is_inlining_into_js_, caller_frame_state.base.base.valid());
        rt::check!(_cmp, V8_Fatal, c"is_inlining_into_js_ == caller_frame_state.valid()");
        let mut result = rt::room!(ScopedVar_Float64_1dd7);
        ScopedVar_Float64_1dd7::ctor(&raw mut result, this, ConstOrV_Float64_f64::new_Float64(V_Float64::Invalid()));
        let _result = rt::guard(&raw mut result);
        {
            let mut state = rt::room!(AssemblerOpInterface_5af8_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_5af8::ControlFlowHelper_EndIf(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindIf(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_5af8::IsSmi(
                                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                value,
                            ),
                            branch_hint::kNone,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    Var_Float64_d2c3::op_assign(
                        &raw mut result.base,
                        ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface_5af8::ChangeInt32ToFloat64(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_5af8::UntagSmi(
                                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                V_Smi::Cast_Object(value),
                            )),
                        )),
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindElse(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    // A a shared wasm object could flow here, but we don't need to mark it as
                    // shared for TSAN purposes, because we already did so when it flowed into
                    // JS.
                    let map = Self::LoadMap(this, value);
                    // TODO(thibaudm): Handle map packing.
                    let is_heap_number = AssemblerOpInterface_5af8::IsHeapNumberMap(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        V_Object::new_Map(map),
                    );
                    if caller_frame_state.base.base.valid() {
                        AssemblerOpInterface_5af8::DeoptimizeIfNot_DeoptimizeReason(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            is_heap_number,
                            caller_frame_state.value(),
                            deoptimize_reason::kNotANumber,
                            &FeedbackSource::new(),
                        );
                        Var_Float64_d2c3::op_assign(
                            &raw mut result.base,
                            ConstOrV_Float64_f64::new_Float64(Self::HeapNumberToFloat64(
                                this,
                                V_HeapNumber::Cast_Object(value),
                            )),
                        );
                    } else {
                        {
                            let mut state = rt::room!(AssemblerOpInterface_5af8_ControlFlowHelper_IfState);
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface_5af8::ControlFlowHelper_EndIf(
                                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(
                                            this as *mut WasmGraphBuilderBase_e0c4,
                                        ))
                                        .base_SelectLoweringReducer_a2e4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                        &raw mut state,
                                    );
                                } else if iteration == 0 && {
                                    bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindIf(
                                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(
                                            this as *mut WasmGraphBuilderBase_e0c4,
                                        ))
                                        .base_SelectLoweringReducer_a2e4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                        ConditionWithHint::new(is_heap_number, branch_hint::kTrue),
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    Var_Float64_d2c3::op_assign(
                                        &raw mut result.base,
                                        ConstOrV_Float64_f64::new_Float64(Self::HeapNumberToFloat64(
                                            this,
                                            V_HeapNumber::Cast_Object(value),
                                        )),
                                    );
                                } else if iteration == 1 && {
                                    bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindElse(
                                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(
                                            this as *mut WasmGraphBuilderBase_e0c4,
                                        ))
                                        .base_SelectLoweringReducer_a2e4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                        &raw mut state,
                                    ) as i32;
                                    bound
                                } != 0
                                {
                                    Var_Float64_d2c3::op_assign(
                                        &raw mut result.base,
                                        ConstOrV_Float64_f64::new_OpIndex(Self::CallBuiltin_41ac(
                                            this,
                                            builtin::WasmTaggedToFloat64,
                                            Flags_Property_u8::new_Property(Operator::kNoProperties),
                                            value,
                                            context,
                                        )),
                                    );
                                }
                                if bound != 0 {
                                    AssemblerOpInterface_5af8::ControlFlowHelper_FinishIfBlock(
                                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(
                                            this as *mut WasmGraphBuilderBase_e0c4,
                                        ))
                                        .base_SelectLoweringReducer_a2e4
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                        &raw mut state,
                                    );
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                    }
                }
                if bound != 0 {
                    AssemblerOpInterface_5af8::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        Var_Float64_d2c3::to_V_Float64_Float64(&raw const result.base)
    }
}

impl WasmWrapperTSGraphBuilder_7f7d {
    #[inline]
    pub unsafe fn BuildChangeTaggedToInt32(
        this: *mut Self,
        value: V_Object,
        context: V_Context,
        caller_frame_state: OptionalV_EagerFrameState,
    ) -> V_Word32 {
        let _cmp = CmpEQImpl_bool_bool((*this).is_inlining_into_js_, caller_frame_state.base.base.valid());
        rt::check!(_cmp, V8_Fatal, c"is_inlining_into_js_ == caller_frame_state.valid()");
        if (*this).is_inlining_into_js_ {
            // When inlining into JS, emit a "high-level" JS conversion to allow
            // further optimizations. These are lowered in the MachineLoweringPhase
            // in the JS pipeline.
            // Also, this makes sure we eagerly deopt for values that are not Smi or
            // HeapNumber to avoid calling conversion builtins that may throw
            // (crbug.com/498709150).
            return AssemblerOpInterface_531a::TruncateJSPrimitiveToWord32OrDeopt(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V_JSPrimitive::Cast_Object(value),
                caller_frame_state.value(),
                convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumber,
                FeedbackSource::new(),
            );
        }
        // We expect most integers at runtime to be Smis, so it is important for
        // wrapper performance that Smi conversion be inlined.
        let mut result = rt::room!(ScopedVar_Word32_bfb1);
        ScopedVar_Word32_bfb1::ctor(&raw mut result, this, ConstOrV_Word32_u32::new_Word32(V_Word32::Invalid()));
        let _result = rt::guard(&raw mut result);
        {
            let mut state = rt::room!(AssemblerOpInterface_531a_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_531a::ControlFlowHelper_EndIf(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_531a::ControlFlowHelper_BindIf(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_531a::IsSmi(
                                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                    .base_GraphVisitor_6ba4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                value,
                            ),
                            branch_hint::kTrue,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    Var_Word32_1714::op_assign(
                        &raw mut result.base,
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_531a::UntagSmi(
                            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                .base_GraphVisitor_6ba4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            V_Smi::Cast_Object(value),
                        )),
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface_531a::ControlFlowHelper_BindElse(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    Var_Word32_1714::op_assign(
                        &raw mut result.base,
                        ConstOrV_Word32_u32::new_OpIndex(Self::CallBuiltin_07ed(
                            this,
                            builtin::WasmTaggedNonSmiToInt32,
                            Flags_Property_u8::new_Property(Operator::kNoProperties),
                            value,
                            context,
                        )),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_531a::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        Var_Word32_1714::to_V_Word32_Word32(&raw const result.base)
    }
}

impl WasmWrapperTSGraphBuilder_f352 {
    #[inline]
    pub unsafe fn BuildChangeTaggedToInt32(
        this: *mut Self,
        value: V_Object,
        context: V_Context,
        caller_frame_state: OptionalV_EagerFrameState,
    ) -> V_Word32 {
        let _cmp = CmpEQImpl_bool_bool((*this).is_inlining_into_js_, caller_frame_state.base.base.valid());
        rt::check!(_cmp, V8_Fatal, c"is_inlining_into_js_ == caller_frame_state.valid()");
        if (*this).is_inlining_into_js_ {
            // When inlining into JS, emit a "high-level" JS conversion to allow
            // further optimizations. These are lowered in the MachineLoweringPhase
            // in the JS pipeline.
            // Also, this makes sure we eagerly deopt for values that are not Smi or
            // HeapNumber to avoid calling conversion builtins that may throw
            // (crbug.com/498709150).
            return AssemblerOpInterface_5af8::TruncateJSPrimitiveToWord32OrDeopt(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V_JSPrimitive::Cast_Object(value),
                caller_frame_state.value(),
                convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumber,
                FeedbackSource::new(),
            );
        }
        // We expect most integers at runtime to be Smis, so it is important for
        // wrapper performance that Smi conversion be inlined.
        let mut result = rt::room!(ScopedVar_Word32_e058);
        ScopedVar_Word32_e058::ctor(&raw mut result, this, ConstOrV_Word32_u32::new_Word32(V_Word32::Invalid()));
        let _result = rt::guard(&raw mut result);
        {
            let mut state = rt::room!(AssemblerOpInterface_5af8_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_5af8::ControlFlowHelper_EndIf(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindIf(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_5af8::IsSmi(
                                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                value,
                            ),
                            branch_hint::kTrue,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    Var_Word32_56bb::op_assign(
                        &raw mut result.base,
                        ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_5af8::UntagSmi(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            V_Smi::Cast_Object(value),
                        )),
                    );
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindElse(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    Var_Word32_56bb::op_assign(
                        &raw mut result.base,
                        ConstOrV_Word32_u32::new_OpIndex(Self::CallBuiltin_c720(
                            this,
                            builtin::WasmTaggedNonSmiToInt32,
                            Flags_Property_u8::new_Property(Operator::kNoProperties),
                            value,
                            context,
                        )),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_5af8::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        Var_Word32_56bb::to_V_Word32_Word32(&raw const result.base)
    }
}

impl WasmWrapperTSGraphBuilder_7f7d {
    #[inline]
    pub unsafe fn GetBigIntToI64CallDescriptor(this: *mut Self, needs_frame_state: bool) -> *mut CallDescriptor {
        WasmCallDescriptors::GetBigIntToI64Descriptor(WasmEngine::call_descriptors(GetWasmEngine()), needs_frame_state)
    }
}

impl WasmWrapperTSGraphBuilder_f352 {
    #[inline]
    pub unsafe fn GetBigIntToI64CallDescriptor(this: *mut Self, needs_frame_state: bool) -> *mut CallDescriptor {
        WasmCallDescriptors::GetBigIntToI64Descriptor(WasmEngine::call_descriptors(GetWasmEngine()), needs_frame_state)
    }
}

impl WasmWrapperTSGraphBuilder_7f7d {
    #[inline]
    pub unsafe fn BuildChangeBigIntToInt64(
        this: *mut Self,
        input: V_Object,
        context: V_Context,
        caller_frame_state: OptionalV_EagerFrameState,
    ) -> OpIndex {
        let _cmp = CmpEQImpl_bool_bool((*this).is_inlining_into_js_, caller_frame_state.base.base.valid());
        rt::check!(_cmp, V8_Fatal, c"is_inlining_into_js_ == caller_frame_state.valid()");
        // When inlining JS-to-Wasm wrappers, eagerly deopt for values that are
        // not BigInt to avoid calling ToBigInt, which could trigger user JS via
        // valueOf/Symbol.toPrimitive (same rationale as for i32/f32/f64).
        // Once the eager check passes, the BigIntToI64 builtin cannot throw:
        // ToBigInt short-circuits for BigInt inputs, and BigIntToRawBytes does
        // modular truncation (ToBigInt64) which never fails.
        // (crbug.com/498709150, crbug.com/504030766).
        if caller_frame_state.base.base.valid() {
            AssemblerOpInterface_531a::DeoptimizeIfNot_DeoptimizeReason(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                AssemblerOpInterface_531a::ObjectIsBigInt(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    input,
                ),
                caller_frame_state.value(),
                deoptimize_reason::kNotABigInt,
                &FeedbackSource::new(),
            );
        }
        let mut target = OpIndex::new();
        if Is64() {
            target = Self::GetTargetForBuiltinCall(this, builtin::BigIntToI64).base;
        } else {
            // On 32-bit platforms we already set the target to the
            // BigIntToI32Pair builtin here, so that we don't have to replace the
            // target in the int64-lowering.
            target = Self::GetTargetForBuiltinCall(this, builtin::BigIntToI32Pair).base;
        }
        // When inlining (caller_frame_state valid), the eager deopt above
        // guarantees the input is a BigInt, so the builtin cannot throw.
        // No frame state or lazy deopt needed for the call.
        // When not inlining, no frame state is available either.
        let call_descriptor = Self::GetBigIntToI64CallDescriptor(this, false);
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            if caller_frame_state.base.base.valid() { CanThrow::new(false) } else { CanThrow::new(true) },
            LazyDeoptOnThrow::new(false),
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase_9559::Asm(
                this as *mut WasmGraphBuilderBase_9559,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let mut call_args: [OpIndex; 2] = [input.base, context.base];
        AssemblerOpInterface_531a::Call_AnyOrNone_OptionalV_LazyFrameState(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_CallTarget::new_OpIndex(target),
            OptionalV_LazyFrameState::new(),
            base_VectorOf_OpIndex_array_ref_OpIndex_array_ref_256_dcaa9(&raw mut call_args)
                .to_Vector_const_OpIndex_OpIndex(),
            ts_call_descriptor,
            OpEffects::new().CanCallAnything(),
        )
        .base
    }
}

impl WasmWrapperTSGraphBuilder_f352 {
    #[inline]
    pub unsafe fn BuildChangeBigIntToInt64(
        this: *mut Self,
        input: V_Object,
        context: V_Context,
        caller_frame_state: OptionalV_EagerFrameState,
    ) -> OpIndex {
        let _cmp = CmpEQImpl_bool_bool((*this).is_inlining_into_js_, caller_frame_state.base.base.valid());
        rt::check!(_cmp, V8_Fatal, c"is_inlining_into_js_ == caller_frame_state.valid()");
        // When inlining JS-to-Wasm wrappers, eagerly deopt for values that are
        // not BigInt to avoid calling ToBigInt, which could trigger user JS via
        // valueOf/Symbol.toPrimitive (same rationale as for i32/f32/f64).
        // Once the eager check passes, the BigIntToI64 builtin cannot throw:
        // ToBigInt short-circuits for BigInt inputs, and BigIntToRawBytes does
        // modular truncation (ToBigInt64) which never fails.
        // (crbug.com/498709150, crbug.com/504030766).
        if caller_frame_state.base.base.valid() {
            AssemblerOpInterface_5af8::DeoptimizeIfNot_DeoptimizeReason(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                AssemblerOpInterface_5af8::ObjectIsBigInt(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    input,
                ),
                caller_frame_state.value(),
                deoptimize_reason::kNotABigInt,
                &FeedbackSource::new(),
            );
        }
        let mut target = OpIndex::new();
        if Is64() {
            target = Self::GetTargetForBuiltinCall(this, builtin::BigIntToI64).base;
        } else {
            // On 32-bit platforms we already set the target to the
            // BigIntToI32Pair builtin here, so that we don't have to replace the
            // target in the int64-lowering.
            target = Self::GetTargetForBuiltinCall(this, builtin::BigIntToI32Pair).base;
        }
        // When inlining (caller_frame_state valid), the eager deopt above
        // guarantees the input is a BigInt, so the builtin cannot throw.
        // No frame state or lazy deopt needed for the call.
        // When not inlining, no frame state is available either.
        let call_descriptor = Self::GetBigIntToI64CallDescriptor(this, false);
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            if caller_frame_state.base.base.valid() { CanThrow::new(false) } else { CanThrow::new(true) },
            LazyDeoptOnThrow::new(false),
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let mut call_args: [OpIndex; 2] = [input.base, context.base];
        AssemblerOpInterface_5af8::Call_AnyOrNone_OptionalV_LazyFrameState(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_CallTarget::new_OpIndex(target),
            OptionalV_LazyFrameState::new(),
            base_VectorOf_OpIndex_array_ref_OpIndex_array_ref_256_dcaa9(&raw mut call_args)
                .to_Vector_const_OpIndex_OpIndex(),
            ts_call_descriptor,
            OpEffects::new().CanCallAnything(),
        )
        .base
    }
}

impl WasmWrapperTSGraphBuilder_7f7d {
    // Converts a JS value to the appropriate Wasm value.
    // If {caller_frame_state} is valid (i.e., when inlining JS-to-Wasm wrappers):
    // - For i32/f32/f64: Eager deopt guard ensures the value is Smi or
    //   HeapNumber, making the conversion trivially inlineable without calling
    //   any builtin. (crbug.com/493307329)
    // - For BigInt->i64: Eager deopt guard ensures the value is a BigInt,
    //   preventing ToBigInt from running user JS (valueOf). Once the guard
    //   passes, the BigIntToI64 builtin cannot throw (ToBigInt short-circuits
    //   for BigInt inputs, and the conversion is modular truncation).
    //   (crbug.com/498709150)
    #[inline]
    pub unsafe fn FromJS(
        this: *mut Self,
        input: V_Object,
        context: V_Context,
        type_: CanonicalValueType,
        caller_frame_state: OptionalV_EagerFrameState,
    ) -> OptionalOpIndex {
        if type_.base.is_numeric() {
            match type_.base.numeric_kind() {
                numeric_kind::kI32 => {
                    return OptionalOpIndex::new_OpIndex(
                        Self::BuildChangeTaggedToInt32(this, input, context, caller_frame_state).base,
                    );
                }
                numeric_kind::kI64 => {
                    // i64 values can only come from BigInt.
                    return OptionalOpIndex::new_OpIndex(Self::BuildChangeBigIntToInt64(
                        this,
                        input,
                        context,
                        caller_frame_state,
                    ));
                }
                numeric_kind::kF32 => {
                    return OptionalOpIndex::new_OpIndex(
                        Self::BuildChangeTaggedToFloat32(this, input, context, caller_frame_state).base,
                    );
                }
                numeric_kind::kF64 => {
                    return OptionalOpIndex::new_OpIndex(
                        Self::BuildChangeTaggedToFloat64(this, input, context, caller_frame_state).base,
                    );
                }
                numeric_kind::kS128 | numeric_kind::kI8 | numeric_kind::kI16 | numeric_kind::kF16 => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
        }
        if kWasmExternRef.base.op_eq_CanonicalValueType(type_) {
            return OptionalOpIndex::new_OpIndex(input.base);
        }
        let mut want_extern: bool = false;
        let mut want_any: bool = false;
        let mut want_eq: bool = false;
        let mut want_i31: bool = false;
        let mut want_struct: bool = false;
        let mut want_array: bool = false;
        let mut want_string: bool = false;
        let mut want_none: bool = false;
        let mut want_func: bool = false;
        if type_.base.is_abstract_ref() {
            match type_.base.generic_kind() {
                generic_kind::kExtern => {
                    want_extern = true;
                }
                generic_kind::kString => {
                    want_string = true;
                }
                generic_kind::kStruct => {
                    want_struct = true;
                }
                generic_kind::kArray => {
                    want_array = true;
                }
                generic_kind::kI31 => {
                    want_i31 = true;
                }
                generic_kind::kEq => {
                    want_eq = true;
                }
                generic_kind::kAny => {
                    want_any = true;
                }
                generic_kind::kNoExtern | generic_kind::kNoFunc | generic_kind::kNone => {
                    want_none = true;
                }
                generic_kind::kFunc => {
                    want_func = true;
                }
                generic_kind::kVoid
                | generic_kind::kTop
                | generic_kind::kBottom
                | generic_kind::kExternString
                | generic_kind::kExn
                | generic_kind::kNoExn
                | generic_kind::kNoCont
                | generic_kind::kCont
                | generic_kind::kWaitqueue
                | generic_kind::kNoWaitqueue
                | generic_kind::kStringViewWtf8
                | generic_kind::kStringViewWtf16
                | generic_kind::kStringViewIter => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
        }
        // Make sure ValueType fits in a Smi, for Runtime::kWasmJSToWasmObject.
        // TODO(548685083): Add fast paths for function/continuation types?
        // TODO(manoskouk, jkummerow): Also implement descriptor support.
        if want_func
            || (type_.base.has_index()
                && ((type_.base.ref_type_kind() != ref_type_kind::kStruct
                    && type_.base.ref_type_kind() != ref_type_kind::kArray)
                    || TypeCanonicalizer::has_descriptor(GetTypeCanonicalizer(), type_.ref_index())))
        {
            let mut t_1 = rt::room!([OpIndex; 2]);
            *(&raw mut t_1 as *mut OpIndex) = input.base;
            *(&raw mut t_1 as *mut OpIndex).add(1) = AssemblerOpInterface_531a::SmiConstant(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                Smi::FromInt(type_.base.raw_bit_field() as i32),
            )
            .base;
            let inputs = initializer_list_const_OpIndex { __begin_: &raw mut t_1 as *const OpIndex, __size_: 2 };
            return OptionalOpIndex::new_OpIndex(AssemblerOpInterface_531a::WasmCallRuntime(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                Assembler_GraphVisitor_242c::phase_zone(WasmGraphBuilderBase_9559::Asm(
                    this as *mut WasmGraphBuilderBase_9559,
                )),
                Runtime::kWasmJSToWasmObject,
                inputs,
                context,
                CanThrow::new(true),
            ));
        }
        rt::large!(done, Label_Object);
        Label_Object::ctor_fe41(
            done,
            WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559),
            LabelBase_0_Object::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        rt::large!(type_error, Label);
        Label::ctor_3c35(
            type_error,
            WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559),
            LabelBase_0::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _type_error = rt::guard(type_error);
        rt::large!(runtime, Label);
        Label::ctor_3c35(
            runtime,
            WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559),
            LabelBase_0::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _runtime = rt::guard(runtime);
        rt::large!(process_smi, Label);
        Label::ctor_3c35(
            process_smi,
            WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559),
            LabelBase_0::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _process_smi = rt::guard(process_smi);
        rt::large!(process_heap_number, Label);
        Label::ctor_3c35(
            process_heap_number,
            WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559),
            LabelBase_0::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _process_heap_number = rt::guard(process_heap_number);
        rt::large!(unwrap_custom_map, Label);
        Label::ctor_3c35(
            unwrap_custom_map,
            WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559),
            LabelBase_0::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _unwrap_custom_map = rt::guard(unwrap_custom_map);
        rt::large!(check_sharedness, Label_HeapObject);
        Label_HeapObject::ctor_aced(
            check_sharedness,
            WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559),
            LabelBase_0_HeapObject::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _check_sharedness = rt::guard(check_sharedness);
        {
            let mut state = rt::room!(AssemblerOpInterface_531a_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_531a::ControlFlowHelper_EndIf(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_531a::ControlFlowHelper_BindIf(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_531a::IsSmi(
                                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                    .base_GraphVisitor_6ba4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                input,
                            ),
                            branch_hint::kNone,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    if want_extern {
                        AssemblerOpInterface_531a::ControlFlowHelper_Goto_Label_Object(
                            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                .base_GraphVisitor_6ba4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            done,
                            &tuple_V_Object::new_V_Object_ref_0(input),
                        );
                    } else if want_any || want_eq || want_i31 {
                        AssemblerOpInterface_531a::ControlFlowHelper_Goto_Label_Object(
                            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                .base_GraphVisitor_6ba4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            done,
                            &tuple_V_Object::new_V_Object_ref_0(input),
                        );
                    } else {
                        AssemblerOpInterface_531a::ControlFlowHelper_Goto_Label(
                            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                .base_GraphVisitor_6ba4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            type_error,
                            rt::zeroed!(tuple),
                        );
                    }
                }
                if bound != 0 {
                    AssemblerOpInterface_531a::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        // For non-nullable target types, only perform explicit null checks if
        // they're not implicitly handled by the instance type check later.
        if type_.base.is_nullable() {
            AssemblerOpInterface_531a::ControlFlowHelper_GotoIf_Label_Object(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConditionWithHint::new(
                    AssemblerOpInterface_531a::TaggedEqual(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        V_MaybeObject::new_Object(input),
                        V_MaybeObject::new_Null(AssemblerOpInterface_531a::LoadRoot_2(
                            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                .base_GraphVisitor_6ba4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                        )),
                    ),
                    branch_hint::kNone,
                ),
                done,
                &tuple_V_Object::new_V_Object_0(if type_.base.use_wasm_null() {
                    V_Object::new_WasmNull(AssemblerOpInterface_531a::LoadRoot_204(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                    ))
                } else {
                    input
                }),
            );
        } else if want_any || want_extern {
            AssemblerOpInterface_531a::ControlFlowHelper_GotoIf_Label(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConditionWithHint::new(
                    AssemblerOpInterface_531a::TaggedEqual(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        V_MaybeObject::new_Object(input),
                        V_MaybeObject::new_Null(AssemblerOpInterface_531a::LoadRoot_2(
                            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                .base_GraphVisitor_6ba4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                        )),
                    ),
                    branch_hint::kFalse,
                ),
                type_error,
                rt::zeroed!(tuple),
            );
        }
        if want_none {
            AssemblerOpInterface_531a::ControlFlowHelper_Goto_Label(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                type_error,
                rt::zeroed!(tuple),
            );
        } else if want_extern {
            AssemblerOpInterface_531a::ControlFlowHelper_Goto_Label_HeapObject(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                check_sharedness,
                &tuple_V_HeapObject::new_V_HeapObject_0(V_HeapObject::Cast_Object(input)),
            );
        } else if type_.base.has_index() {
            Self::BuildCheckIndexedStructOrArray(this, input, type_, done, type_error);
        } else {
            let map = Self::LoadMap(this, input);
            let instance_type = AssemblerOpInterface_531a::LoadInstanceTypeField(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                map,
            );
            if want_string {
                let is_str = AssemblerOpInterface_531a::Uint32LessThan(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_Word32(instance_type),
                    ConstOrV_Word32_u32::new(FIRST_NONSTRING_TYPE as u32),
                );
                AssemblerOpInterface_531a::ControlFlowHelper_GotoIf_Label_Object(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConditionWithHint::new(is_str, branch_hint::kTrue),
                    done,
                    &tuple_V_Object::new_V_Object_ref_0(input),
                );
            }
            if want_struct || want_eq {
                AssemblerOpInterface_531a::ControlFlowHelper_GotoIf_Label_HeapObject(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_531a::Word32Equal(
                            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                .base_GraphVisitor_6ba4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word32_u32::new_Word32(instance_type),
                            ConstOrV_Word32_u32::new(WASM_STRUCT_TYPE as u32),
                        ),
                        branch_hint::kNone,
                    ),
                    check_sharedness,
                    &tuple_V_HeapObject::new_V_HeapObject_0(V_HeapObject::Cast_Object(input)),
                );
            }
            if want_array || want_eq {
                AssemblerOpInterface_531a::ControlFlowHelper_GotoIf_Label_HeapObject(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_531a::Word32Equal(
                            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                .base_GraphVisitor_6ba4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word32_u32::new_Word32(instance_type),
                            ConstOrV_Word32_u32::new(WASM_ARRAY_TYPE as u32),
                        ),
                        branch_hint::kNone,
                    ),
                    check_sharedness,
                    &tuple_V_HeapObject::new_V_HeapObject_0(V_HeapObject::Cast_Object(input)),
                );
            }
            if want_any || want_eq || want_i31 {
                AssemblerOpInterface_531a::ControlFlowHelper_GotoIf_Label(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_531a::Word32Equal(
                            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                .base_GraphVisitor_6ba4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word32_u32::new_Word32(instance_type),
                            ConstOrV_Word32_u32::new(HEAP_NUMBER_TYPE as u32),
                        ),
                        branch_hint::kNone,
                    ),
                    process_heap_number,
                    rt::zeroed!(tuple),
                );
            }
            if (*v8_flags.p()).wasm_merged_descriptors.to_bool() && (want_any || want_eq || want_struct) {
                AssemblerOpInterface_531a::ControlFlowHelper_GotoIf_Label(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_531a::Word32Equal(
                            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                                .base_GraphVisitor_6ba4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word32_u32::new_Word32(instance_type),
                            ConstOrV_Word32_u32::new(WASM_CUSTOM_MAP_WRAPPER_TYPE as u32),
                        ),
                        branch_hint::kNone,
                    ),
                    unwrap_custom_map,
                    rt::zeroed!(tuple),
                );
            }
            if want_any {
                AssemblerOpInterface_531a::ControlFlowHelper_Goto_Label_HeapObject(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    check_sharedness,
                    &tuple_V_HeapObject::new_V_HeapObject_0(V_HeapObject::Cast_Object(input)),
                );
            } else {
                AssemblerOpInterface_531a::ControlFlowHelper_Goto_Label(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    type_error,
                    rt::zeroed!(tuple),
                );
            }
        }
        let mut parts = AssemblerOpInterface_531a::ControlFlowHelper_Bind_Label(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            process_heap_number,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_698: *mut bool = get_0_bool_1102(&raw mut parts);
        if SuppressUnusedWarning(*is_bound_698) {
            Self::CanonicalizeHeapNumber(this, V_HeapNumber::Cast_Object(input), done);
            if want_any {
                AssemblerOpInterface_531a::ControlFlowHelper_Goto_Label_HeapObject(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    check_sharedness,
                    &tuple_V_HeapObject::new_V_HeapObject_0(V_HeapObject::Cast_Object(input)),
                );
            } else {
                AssemblerOpInterface_531a::ControlFlowHelper_Goto_Label(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    type_error,
                    rt::zeroed!(tuple),
                );
            }
        }
        let mut parts_2 = AssemblerOpInterface_531a::ControlFlowHelper_Bind_Label(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            unwrap_custom_map,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_707: *mut bool = get_0_bool_1102(&raw mut parts_2);
        if SuppressUnusedWarning(*is_bound_707) {
            AssemblerOpInterface_531a::ControlFlowHelper_Goto_Label_HeapObject(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                check_sharedness,
                &tuple_V_HeapObject::new_V_WasmCustomMap_0(Self::UnwrapCustomMap(this, input)),
            );
        }
        let mut parts_3 = AssemblerOpInterface_531a::ControlFlowHelper_Bind_Label_HeapObject(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            check_sharedness,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_711: *mut bool = get_0_bool_V_HeapObject(&raw mut parts_3);
        let heap_obj: *mut V_HeapObject = get_1_bool_V_HeapObject(&raw mut parts_3);
        if SuppressUnusedWarning(*is_bound_711) {
            if want_any || want_extern {
                if (*v8_flags.p()).wasm_shared.to_bool() && *SharedFlag::to_bool_ref(&type_.base.is_shared()) {
                    Self::EnsureObjectSharedness(this, *heap_obj, done, runtime);
                } else {
                    AssemblerOpInterface_531a::ControlFlowHelper_Goto_Label_Object(
                        &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                            .base_GraphVisitor_6ba4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        done,
                        &tuple_V_Object::new_V_HeapObject_ref_0(*heap_obj),
                    );
                }
            } else {
                Self::CheckWasmObjectSharedness(this, *heap_obj, type_, type_error);
                AssemblerOpInterface_531a::ControlFlowHelper_Goto_Label_Object(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    done,
                    &tuple_V_Object::new_V_HeapObject_ref_0(*heap_obj),
                );
            }
        }
        let mut parts_4 = AssemblerOpInterface_531a::ControlFlowHelper_Bind_Label(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            runtime,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_724: *mut bool = get_0_bool_1102(&raw mut parts_4);
        if SuppressUnusedWarning(*is_bound_724) {
            let mut t_5 = rt::room!([OpIndex; 2]);
            *(&raw mut t_5 as *mut OpIndex) = input.base;
            *(&raw mut t_5 as *mut OpIndex).add(1) = AssemblerOpInterface_531a::SmiConstant(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                Smi::FromInt(type_.base.raw_bit_field() as i32),
            )
            .base;
            let inputs = initializer_list_const_OpIndex { __begin_: &raw mut t_5 as *const OpIndex, __size_: 2 };
            AssemblerOpInterface_531a::ControlFlowHelper_Goto_Label_Object(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                done,
                &tuple_V_Object::new_OpIndex_0(AssemblerOpInterface_531a::WasmCallRuntime(
                    &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                        .base_GraphVisitor_6ba4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    Assembler_GraphVisitor_242c::phase_zone(WasmGraphBuilderBase_9559::Asm(
                        this as *mut WasmGraphBuilderBase_9559,
                    )),
                    Runtime::kWasmJSToWasmObject,
                    inputs,
                    context,
                    CanThrow::new(true),
                )),
            );
        }
        let mut parts_5 = AssemblerOpInterface_531a::ControlFlowHelper_Bind_Label(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            type_error,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_733: *mut bool = get_0_bool_1102(&raw mut parts_5);
        if SuppressUnusedWarning(*is_bound_733) {
            AssemblerOpInterface_531a::WasmCallRuntime(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                Assembler_GraphVisitor_242c::phase_zone(WasmGraphBuilderBase_9559::Asm(
                    this as *mut WasmGraphBuilderBase_9559,
                )),
                Runtime::kWasmThrowJSTypeError,
                initializer_list_const_OpIndex::new(),
                context,
                CanThrow::new(true),
            );
            AssemblerOpInterface_531a::Unreachable(
                &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                    .base_GraphVisitor_6ba4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
            );
        }
        let mut parts_6 = AssemblerOpInterface_531a::ControlFlowHelper_Bind_Label_Object(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            done,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_739: *mut bool = get_0_bool_V_Object(&raw mut parts_6);
        let result: *mut V_Object = get_1_bool_V_Object(&raw mut parts_6);
        OptionalOpIndex::new_OpIndex((*result).base)
    }
}

impl WasmWrapperTSGraphBuilder_f352 {
    #[inline]
    pub unsafe fn FromJS(
        this: *mut Self,
        input: V_Object,
        context: V_Context,
        type_: CanonicalValueType,
        caller_frame_state: OptionalV_EagerFrameState,
    ) -> OptionalOpIndex {
        if type_.base.is_numeric() {
            match type_.base.numeric_kind() {
                numeric_kind::kI32 => {
                    return OptionalOpIndex::new_OpIndex(
                        Self::BuildChangeTaggedToInt32(this, input, context, caller_frame_state).base,
                    );
                }
                numeric_kind::kI64 => {
                    // i64 values can only come from BigInt.
                    return OptionalOpIndex::new_OpIndex(Self::BuildChangeBigIntToInt64(
                        this,
                        input,
                        context,
                        caller_frame_state,
                    ));
                }
                numeric_kind::kF32 => {
                    return OptionalOpIndex::new_OpIndex(
                        Self::BuildChangeTaggedToFloat32(this, input, context, caller_frame_state).base,
                    );
                }
                numeric_kind::kF64 => {
                    return OptionalOpIndex::new_OpIndex(
                        Self::BuildChangeTaggedToFloat64(this, input, context, caller_frame_state).base,
                    );
                }
                numeric_kind::kS128 | numeric_kind::kI8 | numeric_kind::kI16 | numeric_kind::kF16 => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
        }
        if kWasmExternRef.base.op_eq_CanonicalValueType(type_) {
            return OptionalOpIndex::new_OpIndex(input.base);
        }
        let mut want_extern: bool = false;
        let mut want_any: bool = false;
        let mut want_eq: bool = false;
        let mut want_i31: bool = false;
        let mut want_struct: bool = false;
        let mut want_array: bool = false;
        let mut want_string: bool = false;
        let mut want_none: bool = false;
        let mut want_func: bool = false;
        if type_.base.is_abstract_ref() {
            match type_.base.generic_kind() {
                generic_kind::kExtern => {
                    want_extern = true;
                }
                generic_kind::kString => {
                    want_string = true;
                }
                generic_kind::kStruct => {
                    want_struct = true;
                }
                generic_kind::kArray => {
                    want_array = true;
                }
                generic_kind::kI31 => {
                    want_i31 = true;
                }
                generic_kind::kEq => {
                    want_eq = true;
                }
                generic_kind::kAny => {
                    want_any = true;
                }
                generic_kind::kNoExtern | generic_kind::kNoFunc | generic_kind::kNone => {
                    want_none = true;
                }
                generic_kind::kFunc => {
                    want_func = true;
                }
                generic_kind::kVoid
                | generic_kind::kTop
                | generic_kind::kBottom
                | generic_kind::kExternString
                | generic_kind::kExn
                | generic_kind::kNoExn
                | generic_kind::kNoCont
                | generic_kind::kCont
                | generic_kind::kWaitqueue
                | generic_kind::kNoWaitqueue
                | generic_kind::kStringViewWtf8
                | generic_kind::kStringViewWtf16
                | generic_kind::kStringViewIter => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
        }
        // Make sure ValueType fits in a Smi, for Runtime::kWasmJSToWasmObject.
        // TODO(548685083): Add fast paths for function/continuation types?
        // TODO(manoskouk, jkummerow): Also implement descriptor support.
        if want_func
            || (type_.base.has_index()
                && ((type_.base.ref_type_kind() != ref_type_kind::kStruct
                    && type_.base.ref_type_kind() != ref_type_kind::kArray)
                    || TypeCanonicalizer::has_descriptor(GetTypeCanonicalizer(), type_.ref_index())))
        {
            let mut t_1 = rt::room!([OpIndex; 2]);
            *(&raw mut t_1 as *mut OpIndex) = input.base;
            *(&raw mut t_1 as *mut OpIndex).add(1) = AssemblerOpInterface_5af8::SmiConstant(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                Smi::FromInt(type_.base.raw_bit_field() as i32),
            )
            .base;
            let inputs = initializer_list_const_OpIndex { __begin_: &raw mut t_1 as *const OpIndex, __size_: 2 };
            return OptionalOpIndex::new_OpIndex(AssemblerOpInterface_5af8::WasmCallRuntime(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                Assembler_3cdf::phase_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
                Runtime::kWasmJSToWasmObject,
                inputs,
                context,
                CanThrow::new(true),
            ));
        }
        rt::large!(done, Label_Object);
        Label_Object::ctor_fecf(
            done,
            WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4),
            LabelBase_0_Object::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        rt::large!(type_error, Label);
        Label::ctor_eae7(
            type_error,
            WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4),
            LabelBase_0::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _type_error = rt::guard(type_error);
        rt::large!(runtime, Label);
        Label::ctor_eae7(
            runtime,
            WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4),
            LabelBase_0::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _runtime = rt::guard(runtime);
        rt::large!(process_smi, Label);
        Label::ctor_eae7(
            process_smi,
            WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4),
            LabelBase_0::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _process_smi = rt::guard(process_smi);
        rt::large!(process_heap_number, Label);
        Label::ctor_eae7(
            process_heap_number,
            WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4),
            LabelBase_0::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _process_heap_number = rt::guard(process_heap_number);
        rt::large!(unwrap_custom_map, Label);
        Label::ctor_eae7(
            unwrap_custom_map,
            WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4),
            LabelBase_0::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _unwrap_custom_map = rt::guard(unwrap_custom_map);
        rt::large!(check_sharedness, Label_HeapObject);
        Label_HeapObject::ctor_2a68(
            check_sharedness,
            WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4),
            LabelBase_0_HeapObject::kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _check_sharedness = rt::guard(check_sharedness);
        {
            let mut state = rt::room!(AssemblerOpInterface_5af8_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_5af8::ControlFlowHelper_EndIf(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindIf(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(
                            AssemblerOpInterface_5af8::IsSmi(
                                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                    .base_SelectLoweringReducer_a2e4
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                input,
                            ),
                            branch_hint::kNone,
                        ),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    if want_extern {
                        AssemblerOpInterface_5af8::ControlFlowHelper_Goto_Label_Object(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            done,
                            &tuple_V_Object::new_V_Object_ref_0(input),
                        );
                    } else if want_any || want_eq || want_i31 {
                        AssemblerOpInterface_5af8::ControlFlowHelper_Goto_Label_Object(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            done,
                            &tuple_V_Object::new_V_Object_ref_0(input),
                        );
                    } else {
                        AssemblerOpInterface_5af8::ControlFlowHelper_Goto_Label(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            type_error,
                            rt::zeroed!(tuple),
                        );
                    }
                }
                if bound != 0 {
                    AssemblerOpInterface_5af8::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        // For non-nullable target types, only perform explicit null checks if
        // they're not implicitly handled by the instance type check later.
        if type_.base.is_nullable() {
            AssemblerOpInterface_5af8::ControlFlowHelper_GotoIf_Label_Object(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConditionWithHint::new(
                    AssemblerOpInterface_5af8::TaggedEqual(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        V_MaybeObject::new_Object(input),
                        V_MaybeObject::new_Null(AssemblerOpInterface_5af8::LoadRoot_2(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                        )),
                    ),
                    branch_hint::kNone,
                ),
                done,
                &tuple_V_Object::new_V_Object_0(if type_.base.use_wasm_null() {
                    V_Object::new_WasmNull(AssemblerOpInterface_5af8::LoadRoot_204(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                    ))
                } else {
                    input
                }),
            );
        } else if want_any || want_extern {
            AssemblerOpInterface_5af8::ControlFlowHelper_GotoIf_Label(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ConditionWithHint::new(
                    AssemblerOpInterface_5af8::TaggedEqual(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        V_MaybeObject::new_Object(input),
                        V_MaybeObject::new_Null(AssemblerOpInterface_5af8::LoadRoot_2(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                        )),
                    ),
                    branch_hint::kFalse,
                ),
                type_error,
                rt::zeroed!(tuple),
            );
        }
        if want_none {
            AssemblerOpInterface_5af8::ControlFlowHelper_Goto_Label(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                type_error,
                rt::zeroed!(tuple),
            );
        } else if want_extern {
            AssemblerOpInterface_5af8::ControlFlowHelper_Goto_Label_HeapObject(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                check_sharedness,
                &tuple_V_HeapObject::new_V_HeapObject_0(V_HeapObject::Cast_Object(input)),
            );
        } else if type_.base.has_index() {
            Self::BuildCheckIndexedStructOrArray(this, input, type_, done, type_error);
        } else {
            let map = Self::LoadMap(this, input);
            let instance_type = AssemblerOpInterface_5af8::LoadInstanceTypeField(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                map,
            );
            if want_string {
                let is_str = AssemblerOpInterface_5af8::Uint32LessThan(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConstOrV_Word32_u32::new_Word32(instance_type),
                    ConstOrV_Word32_u32::new(FIRST_NONSTRING_TYPE as u32),
                );
                AssemblerOpInterface_5af8::ControlFlowHelper_GotoIf_Label_Object(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConditionWithHint::new(is_str, branch_hint::kTrue),
                    done,
                    &tuple_V_Object::new_V_Object_ref_0(input),
                );
            }
            if want_struct || want_eq {
                AssemblerOpInterface_5af8::ControlFlowHelper_GotoIf_Label_HeapObject(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_5af8::Word32Equal(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word32_u32::new_Word32(instance_type),
                            ConstOrV_Word32_u32::new(WASM_STRUCT_TYPE as u32),
                        ),
                        branch_hint::kNone,
                    ),
                    check_sharedness,
                    &tuple_V_HeapObject::new_V_HeapObject_0(V_HeapObject::Cast_Object(input)),
                );
            }
            if want_array || want_eq {
                AssemblerOpInterface_5af8::ControlFlowHelper_GotoIf_Label_HeapObject(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_5af8::Word32Equal(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word32_u32::new_Word32(instance_type),
                            ConstOrV_Word32_u32::new(WASM_ARRAY_TYPE as u32),
                        ),
                        branch_hint::kNone,
                    ),
                    check_sharedness,
                    &tuple_V_HeapObject::new_V_HeapObject_0(V_HeapObject::Cast_Object(input)),
                );
            }
            if want_any || want_eq || want_i31 {
                AssemblerOpInterface_5af8::ControlFlowHelper_GotoIf_Label(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_5af8::Word32Equal(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word32_u32::new_Word32(instance_type),
                            ConstOrV_Word32_u32::new(HEAP_NUMBER_TYPE as u32),
                        ),
                        branch_hint::kNone,
                    ),
                    process_heap_number,
                    rt::zeroed!(tuple),
                );
            }
            if (*v8_flags.p()).wasm_merged_descriptors.to_bool() && (want_any || want_eq || want_struct) {
                AssemblerOpInterface_5af8::ControlFlowHelper_GotoIf_Label(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ConditionWithHint::new(
                        AssemblerOpInterface_5af8::Word32Equal(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            ConstOrV_Word32_u32::new_Word32(instance_type),
                            ConstOrV_Word32_u32::new(WASM_CUSTOM_MAP_WRAPPER_TYPE as u32),
                        ),
                        branch_hint::kNone,
                    ),
                    unwrap_custom_map,
                    rt::zeroed!(tuple),
                );
            }
            if want_any {
                AssemblerOpInterface_5af8::ControlFlowHelper_Goto_Label_HeapObject(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    check_sharedness,
                    &tuple_V_HeapObject::new_V_HeapObject_0(V_HeapObject::Cast_Object(input)),
                );
            } else {
                AssemblerOpInterface_5af8::ControlFlowHelper_Goto_Label(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    type_error,
                    rt::zeroed!(tuple),
                );
            }
        }
        let mut parts = AssemblerOpInterface_5af8::ControlFlowHelper_Bind_Label(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            process_heap_number,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_698: *mut bool = get_0_bool_1102(&raw mut parts);
        if SuppressUnusedWarning(*is_bound_698) {
            Self::CanonicalizeHeapNumber(this, V_HeapNumber::Cast_Object(input), done);
            if want_any {
                AssemblerOpInterface_5af8::ControlFlowHelper_Goto_Label_HeapObject(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    check_sharedness,
                    &tuple_V_HeapObject::new_V_HeapObject_0(V_HeapObject::Cast_Object(input)),
                );
            } else {
                AssemblerOpInterface_5af8::ControlFlowHelper_Goto_Label(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    type_error,
                    rt::zeroed!(tuple),
                );
            }
        }
        let mut parts_2 = AssemblerOpInterface_5af8::ControlFlowHelper_Bind_Label(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            unwrap_custom_map,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_707: *mut bool = get_0_bool_1102(&raw mut parts_2);
        if SuppressUnusedWarning(*is_bound_707) {
            AssemblerOpInterface_5af8::ControlFlowHelper_Goto_Label_HeapObject(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                check_sharedness,
                &tuple_V_HeapObject::new_V_WasmCustomMap_0(Self::UnwrapCustomMap(this, input)),
            );
        }
        let mut parts_3 = AssemblerOpInterface_5af8::ControlFlowHelper_Bind_Label_HeapObject(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            check_sharedness,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_711: *mut bool = get_0_bool_V_HeapObject(&raw mut parts_3);
        let heap_obj: *mut V_HeapObject = get_1_bool_V_HeapObject(&raw mut parts_3);
        if SuppressUnusedWarning(*is_bound_711) {
            if want_any || want_extern {
                if (*v8_flags.p()).wasm_shared.to_bool() && *SharedFlag::to_bool_ref(&type_.base.is_shared()) {
                    Self::EnsureObjectSharedness(this, *heap_obj, done, runtime);
                } else {
                    AssemblerOpInterface_5af8::ControlFlowHelper_Goto_Label_Object(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        done,
                        &tuple_V_Object::new_V_HeapObject_ref_0(*heap_obj),
                    );
                }
            } else {
                Self::CheckWasmObjectSharedness(this, *heap_obj, type_, type_error);
                AssemblerOpInterface_5af8::ControlFlowHelper_Goto_Label_Object(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    done,
                    &tuple_V_Object::new_V_HeapObject_ref_0(*heap_obj),
                );
            }
        }
        let mut parts_4 = AssemblerOpInterface_5af8::ControlFlowHelper_Bind_Label(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            runtime,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_724: *mut bool = get_0_bool_1102(&raw mut parts_4);
        if SuppressUnusedWarning(*is_bound_724) {
            let mut t_5 = rt::room!([OpIndex; 2]);
            *(&raw mut t_5 as *mut OpIndex) = input.base;
            *(&raw mut t_5 as *mut OpIndex).add(1) = AssemblerOpInterface_5af8::SmiConstant(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                Smi::FromInt(type_.base.raw_bit_field() as i32),
            )
            .base;
            let inputs = initializer_list_const_OpIndex { __begin_: &raw mut t_5 as *const OpIndex, __size_: 2 };
            AssemblerOpInterface_5af8::ControlFlowHelper_Goto_Label_Object(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                done,
                &tuple_V_Object::new_OpIndex_0(AssemblerOpInterface_5af8::WasmCallRuntime(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    Assembler_3cdf::phase_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
                    Runtime::kWasmJSToWasmObject,
                    inputs,
                    context,
                    CanThrow::new(true),
                )),
            );
        }
        let mut parts_5 = AssemblerOpInterface_5af8::ControlFlowHelper_Bind_Label(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            type_error,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_733: *mut bool = get_0_bool_1102(&raw mut parts_5);
        if SuppressUnusedWarning(*is_bound_733) {
            AssemblerOpInterface_5af8::WasmCallRuntime(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                Assembler_3cdf::phase_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
                Runtime::kWasmThrowJSTypeError,
                initializer_list_const_OpIndex::new(),
                context,
                CanThrow::new(true),
            );
            AssemblerOpInterface_5af8::Unreachable(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
            );
        }
        let mut parts_6 = AssemblerOpInterface_5af8::ControlFlowHelper_Bind_Label_Object(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            done,
            SourceLocation::CurrentIfDebug(),
        );
        let is_bound_739: *mut bool = get_0_bool_V_Object(&raw mut parts_6);
        let result: *mut V_Object = get_1_bool_V_Object(&raw mut parts_6);
        OptionalOpIndex::new_OpIndex((*result).base)
    }
}

impl WasmWrapperTSGraphBuilder_7f7d {
    #[inline]
    pub unsafe fn LoadMap(this: *mut Self, object: V_Object) -> V_Map {
        // TODO(thibaudm): Handle map packing.
        let map_word = AssemblerOpInterface_531a::LoadMapField(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            object,
            SharedFlag::base_new_bool_ref_758fd(false),
        );
        map_word
    }
}

impl WasmWrapperTSGraphBuilder_f352 {
    #[inline]
    pub unsafe fn LoadMap(this: *mut Self, object: V_Object) -> V_Map {
        // TODO(thibaudm): Handle map packing.
        let map_word = AssemblerOpInterface_5af8::LoadMapField(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            object,
            SharedFlag::base_new_bool_ref_758fd(false),
        );
        map_word
    }

    #[inline]
    pub unsafe fn AddArgumentNodes(
        this: *mut Self,
        args: Vector_OpIndex,
        mut pos: i32,
        wasm_params: *mut SmallVector_OpIndex_16,
        sig: *const CanonicalSig,
        context: V_Context,
    ) -> i32 {
        // Convert wasm numbers to JS values.
        let mut i: usize = 0;
        while i < SmallVector_OpIndex_16::size(wasm_params) {
            *args.op_index(pos as usize) = Self::ToJS(
                this,
                *SmallVector_OpIndex_16::op_index(wasm_params, i),
                Signature_CanonicalValueType::GetParam(sig as *const Signature_CanonicalValueType, i),
                context,
            )
            .base;
            pos = pos.wrapping_add(1);
            i = i.wrapping_add(1);
        }
        pos
    }
}

impl WasmWrapperTSGraphBuilder_7f7d {
    #[inline]
    pub unsafe fn LoadSharedFunctionInfo(this: *mut Self, js_function: V_Object) -> V_SharedFunctionInfo {
        AssemblerOpInterface_531a::LoadField_SharedFunctionInfo(
            &raw mut (*WasmGraphBuilderBase_9559::Asm(this as *mut WasmGraphBuilderBase_9559))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            js_function,
            &AccessBuilder::ForJSFunctionSharedFunctionInfo(),
        )
    }
}

impl WasmWrapperTSGraphBuilder_f352 {
    #[inline]
    pub unsafe fn LoadSharedFunctionInfo(this: *mut Self, js_function: V_Object) -> V_SharedFunctionInfo {
        AssemblerOpInterface_5af8::LoadField_SharedFunctionInfo(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            js_function,
            &AccessBuilder::ForJSFunctionSharedFunctionInfo(),
        )
    }

    #[inline]
    pub unsafe fn BuildReceiverNode(
        this: *mut Self,
        callable_node: V_JSFunction,
        callee_context: V_Context,
        undefined_node: V_Undefined,
    ) -> V_Object {
        // Check function strict bit.
        let shared_function_info = Self::LoadSharedFunctionInfo(this, V_Object::new_JSFunction(callable_node));
        let flags = AssemblerOpInterface_5af8::Load(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            shared_function_info.base,
            LoadOp_Kind::TaggedBase(),
            MemoryRepresentation::Int32(),
            offset_of!(SharedFunctionInfo, flags_) as i32,
        );
        let strict_check = AssemblerOpInterface_5af8::Word32BitwiseAnd(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_OpIndex(flags),
            ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface_5af8::Word32Constant_u32(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                BitField_bool_5_1::kMask | BitField_bool_6_1::kMask,
            )),
        )
        .base;
        // Load global receiver if sloppy else use undefined.
        let mut strict_d = rt::room!(ScopedVar_Object_151d);
        ScopedVar_Object_151d::ctor(&raw mut strict_d, this, V_Object::new_OpIndex(OpIndex::Invalid()));
        let _strict_d = rt::guard(&raw mut strict_d);
        {
            let mut state = rt::room!(AssemblerOpInterface_5af8_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_5af8::ControlFlowHelper_EndIf(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindIf(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new_OpIndex(strict_check, branch_hint::kNone),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    Var_Object_a6fe::op_assign(&raw mut strict_d.base, V_Object::new_Undefined(undefined_node));
                } else if iteration == 1 && {
                    bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindElse(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    let context_map = Self::LoadMap(this, V_Object::new_Context(callee_context));
                    let callee_native_context = AssemblerOpInterface_5af8::LoadField_NativeContext(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        V_Object::new_Map(context_map),
                        &AccessBuilder::ForMapNativeContext(),
                    );
                    Var_Object_a6fe::op_assign(
                        &raw mut strict_d.base,
                        AssemblerOpInterface_5af8::LoadField_Object(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            V_Object::new_NativeContext(callee_native_context),
                            &AccessBuilder::ForContextSlotKnownPointer(Context::GLOBAL_PROXY_INDEX as usize),
                        ),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_5af8::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        Var_Object_a6fe::to_V_Object_Object(&raw const strict_d.base)
    }

    #[inline]
    pub unsafe fn LoadContextFromJSFunction(this: *mut Self, js_function: V_JSFunction) -> V_Context {
        AssemblerOpInterface_5af8::LoadField_Context(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_Object::new_JSFunction(js_function),
            &AccessBuilder::ForJSFunctionContext(),
        )
    }

    #[inline]
    pub unsafe fn BuildSuspend(
        this: *mut Self,
        value: V_Object,
        import_data: V_Object,
        suspender: V_Object,
        old_sp: *mut V_Word64,
        old_limit: V_Word64,
    ) -> V_Object {
        // If value is a promise, suspend to the js-to-wasm prompt, and resume later
        // with the promise's resolved value.
        let mut result = rt::room!(ScopedVar_Object_151d);
        ScopedVar_Object_151d::ctor(&raw mut result, this, value);
        let _result = rt::guard(&raw mut result);
        let mut old_sp_var = rt::room!(ScopedVar_Word64_6f5f);
        ScopedVar_Word64_6f5f::ctor_WasmWrapperTSGraphBuilder_f352_ptr(
            &raw mut old_sp_var,
            this,
            ConstOrV_Word64_usize::new_Word64(*old_sp),
        );
        let _old_sp_var = rt::guard(&raw mut old_sp_var);
        let native_context = AssemblerOpInterface_5af8::Load(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            import_data.base,
            LoadOp_Kind::TaggedBase(),
            MemoryRepresentation::TaggedPointer(),
            offset_of!(WasmImportData, native_context_) as i32,
        );
        let promise_ctor = AssemblerOpInterface_5af8::LoadFixedArrayElement(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_FixedArray::new_OpIndex(native_context),
            Context::PROMISE_FUNCTION_INDEX as i32,
        )
        .base;
        let promise_resolve = WasmGraphBuilderBase_e0c4::GetBuiltinPointerTarget(
            this as *mut WasmGraphBuilderBase_e0c4,
            builtin::PromiseResolve,
        );
        let resolve_call_desc = GetBuiltinCallDescriptor(
            builtin::PromiseResolve,
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
        );
        rt::large!(resolve_args, SmallVector_OpIndex_16);
        SmallVector_OpIndex_16::ctor_initializer_list_OpIndex(
            resolve_args,
            initializer_list_OpIndex {
                __begin_: &[promise_ctor, value.base, native_context] as *const [OpIndex; 3] as *const OpIndex,
                __size_: 3,
            },
            rt::zeroed!(allocator_OpIndex),
        );
        let _resolve_args = rt::guard(resolve_args);
        let promise = AssemblerOpInterface_5af8::Call_AnyOrNone_OptionalV_LazyFrameState(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_CallTarget::new_OpIndex(promise_resolve),
            OptionalV_LazyFrameState::new_OpIndex(OpIndex::Invalid()),
            VectorOf_SmallVector_OpIndex_16_ref(resolve_args).to_Vector_const_OpIndex_OpIndex(),
            resolve_call_desc,
            OpEffects::new().CanCallAnything(),
        )
        .base;
        let on_fulfilled = V_Object::new_OpIndex(AssemblerOpInterface_5af8::Load(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            suspender.base,
            LoadOp_Kind::TaggedBase(),
            MemoryRepresentation::TaggedPointer(),
            offset_of!(WasmSuspenderObject, resume_) as i32,
        ));
        let on_rejected = V_Object::new_OpIndex(AssemblerOpInterface_5af8::Load(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            suspender.base,
            LoadOp_Kind::TaggedBase(),
            MemoryRepresentation::TaggedPointer(),
            offset_of!(WasmSuspenderObject, reject_) as i32,
        ));
        let promise_then = WasmGraphBuilderBase_e0c4::GetBuiltinPointerTarget(
            this as *mut WasmGraphBuilderBase_e0c4,
            builtin::PerformPromiseThen,
        );
        let then_call_desc = GetBuiltinCallDescriptor(
            builtin::PerformPromiseThen,
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
        );
        let isolate = V_Word64::new_OpIndex(AssemblerOpInterface_5af8::IsolateField(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            isolate_field_id::kIsolateAddress,
        ));
        let promise_hook_flags = V_Word32::new_OpIndex(AssemblerOpInterface_5af8::Load(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            isolate.base,
            LoadOp_Kind::NotLoadEliminable(&mut LoadOp_Kind::RawAligned()),
            MemoryRepresentation::Uint32(),
            Isolate::promise_hook_flags_offset(),
        ));
        // LINT.IfChange(PromiseHookFlags)
        let kHookMask: u32 = BitField_bool_1_1::kMask | BitField_bool_2_1::kMask | BitField_bool_3_1::kMask;
        // LINT.ThenChange(../../codegen/code-stub-assembler.cc:PromiseHookFlags)
        let needs_hook = AssemblerOpInterface_5af8::Word32BitwiseAnd(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            ConstOrV_Word32_u32::new_Word32(promise_hook_flags),
            ConstOrV_Word32_u32::new(kHookMask),
        );
        let mut var_throwaway = rt::room!(ScopedVar_Object_151d);
        ScopedVar_Object_151d::ctor(
            &raw mut var_throwaway,
            this,
            V_Object::new_Undefined(AssemblerOpInterface_5af8::UndefinedConstant(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
            )),
        );
        let _var_throwaway = rt::guard(&raw mut var_throwaway);
        {
            let mut state = rt::room!(AssemblerOpInterface_5af8_ControlFlowHelper_IfState);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface_5af8::ControlFlowHelper_EndIf(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                } else if iteration == 0 && {
                    bound = AssemblerOpInterface_5af8::ControlFlowHelper_BindIf(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        ConditionWithHint::new(needs_hook, branch_hint::kFalse),
                        &raw mut state,
                    ) as i32;
                    bound
                } != 0
                {
                    Var_Object_a6fe::op_assign(
                        &raw mut var_throwaway.base,
                        V_Object::new_OpIndex(AssemblerOpInterface_5af8::WasmCallRuntime(
                            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(
                                this as *mut WasmGraphBuilderBase_e0c4,
                            )),
                            Runtime::kWasmSuspended,
                            initializer_list_const_OpIndex {
                                __begin_: &[promise, suspender.base] as *const [OpIndex; 2] as *const OpIndex,
                                __size_: 2,
                            },
                            V_Context::new_OpIndex(native_context),
                            CanThrow::new(true),
                        )),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface_5af8::ControlFlowHelper_FinishIfBlock(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        &raw mut state,
                    );
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        rt::large!(args, SmallVector_OpIndex_16);
        SmallVector_OpIndex_16::ctor_initializer_list_OpIndex(
            args,
            initializer_list_OpIndex {
                __begin_: &[
                    promise,
                    on_fulfilled.base,
                    on_rejected.base,
                    Var_Object_a6fe::to_OpIndex(&raw const var_throwaway.base),
                    native_context,
                ] as *const [OpIndex; 5] as *const OpIndex,
                __size_: 5,
            },
            rt::zeroed!(allocator_OpIndex),
        );
        let _args = rt::guard(args);
        AssemblerOpInterface_5af8::Call_AnyOrNone_OptionalV_LazyFrameState(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_CallTarget::new_OpIndex(promise_then),
            OptionalV_LazyFrameState::new_OpIndex(OpIndex::Invalid()),
            VectorOf_SmallVector_OpIndex_16_ref(args).to_Vector_const_OpIndex_OpIndex(),
            then_call_desc,
            OpEffects::new().CanCallAnything(),
        );
        let suspend = Self::GetTargetForBuiltinCall(this, builtin::WasmSuspend).base;
        let suspend_call_descriptor = GetBuiltinCallDescriptor(
            builtin::WasmSuspend,
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4)),
        );
        WasmGraphBuilderBase_e0c4::BuildSwitchBackFromCentralStack(
            this as *mut WasmGraphBuilderBase_e0c4,
            *old_sp,
            old_limit,
        );
        let resolved = AssemblerOpInterface_5af8::Call_Object(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_CallTarget::new_OpIndex(suspend),
            initializer_list_OpIndex {
                __begin_: &[suspender.base] as *const [OpIndex; 1] as *const OpIndex,
                __size_: 1,
            },
            suspend_call_descriptor,
            OpEffects::new().CanCallAnything(),
        );
        Var_Word64_4298::op_assign(
            &raw mut old_sp_var.base,
            ConstOrV_Word64_usize::new_Word64(WasmGraphBuilderBase_e0c4::BuildSwitchToTheCentralStack(
                this as *mut WasmGraphBuilderBase_e0c4,
                old_limit,
            )),
        );
        Var_Object_a6fe::op_assign(&raw mut result.base, resolved);
        *old_sp = Var_Word64_4298::to_V_Word64_Word64(&raw const old_sp_var.base);
        Var_Object_a6fe::to_V_Object_Object(&raw const result.base)
    }

    #[inline]
    pub unsafe fn BuildMultiReturnFixedArrayFromIterable(
        this: *mut Self,
        iterable: OpIndex,
        context: V_Context,
    ) -> V_FixedArray {
        let length = AssemblerOpInterface_5af8::SmiConstant(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            Smi::FromIntptr(Signature_CanonicalValueType::return_count(
                (*this).sig_ as *const Signature_CanonicalValueType,
            ) as isize),
        );
        V_FixedArray::new_OpIndex(Self::CallBuiltin_ec62(
            this,
            builtin::IterableToFixedArrayForWasm,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            iterable,
            length,
            context,
        ))
    }

    #[inline]
    pub unsafe fn SafeStore(
        this: *mut Self,
        offset: i32,
        type_: CanonicalValueType,
        base: OpIndex,
        mut value: OpIndex,
    ) {
        let alignment: i32 = rt::rem(offset, type_.base.value_kind_full_size());
        let mut rep = MemoryRepresentation::FromMachineRepresentation(type_.base.machine_representation());
        if rep.IsCompressibleTagged() {
            // We are storing tagged value to off-heap location, so we need to store
            // it as a full word otherwise we will not be able to decompress it.
            rep = MemoryRepresentation::UintPtr();
            value = AssemblerOpInterface_5af8::BitcastTaggedToWordPtr(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                V_Object::new_OpIndex(value),
            )
            .base;
        }
        let store_kind: LoadOp_Kind = if alignment == 0 || SupportedOperations::IsUnalignedStoreSupported(rep) {
            LoadOp_Kind::RawAligned()
        } else {
            LoadOp_Kind::RawUnaligned()
        };
        AssemblerOpInterface_5af8::Store(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            base,
            value,
            store_kind,
            rep,
            kNoWriteBarrier,
            offset,
            false,
            kTrustedPointerNullTag,
        );
    }

    #[inline]
    pub unsafe fn BuildLoadCallTargetFromExportedFunctionData(
        this: *mut Self,
        function_data: V_WasmFunctionData,
    ) -> V_Word64 {
        // TODO(sroettger): this code should do a signature check, but it's only
        // used for CAPI.
        let internal = V_WasmInternalFunction::Cast_Object(AssemblerOpInterface_5af8::LoadProtectedPointerField(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V_Object::new_WasmFunctionData(function_data),
            LoadOp_Kind::TaggedBase().Immutable(),
            offset_of!(WasmFunctionData, protected_internal_) as i32,
        ));
        let code_pointer = V_Word32::new_OpIndex(AssemblerOpInterface_5af8::Load(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            internal.base,
            LoadOp_Kind::TaggedBase().Immutable(),
            MemoryRepresentation::Uint32(),
            offset_of!(WasmInternalFunction, call_target_) as i32,
        ));
        let entry_size_log2: usize = 4;
        V_Word64::new_OpIndex(
            AssemblerOpInterface_5af8::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_f38aa(
                &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                AssemblerOpInterface_5af8::ExternalConstant(
                    &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                    ExternalReference::wasm_code_pointer_table(),
                ),
                OptionalOpIndex::new_OpIndex(
                    AssemblerOpInterface_5af8::ChangeUint32ToUintPtr(
                        &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        code_pointer,
                    )
                    .base,
                ),
                LoadOp_Kind::RawAligned(),
                MemoryRepresentation::UintPtr(),
                0,
                entry_size_log2 as u8,
            ),
        )
    }

    #[inline]
    pub unsafe fn SafeLoad(this: *mut Self, base: OpIndex, offset: i32, type_: CanonicalValueType) -> OpIndex {
        let alignment: i32 = rt::rem(offset, type_.base.value_kind_full_size());
        let mut rep = MemoryRepresentation::FromMachineRepresentation(type_.base.machine_representation());
        if rep.IsCompressibleTagged() {
            // We are loading tagged value from off-heap location, so we need to load
            // it as a full word otherwise we will not be able to decompress it.
            rep = MemoryRepresentation::UintPtr();
        }
        let load_kind: LoadOp_Kind = if alignment == 0 || SupportedOperations::IsUnalignedLoadSupported(rep) {
            LoadOp_Kind::RawAligned()
        } else {
            LoadOp_Kind::RawUnaligned()
        };
        AssemblerOpInterface_5af8::Load(
            &raw mut (*WasmGraphBuilderBase_e0c4::Asm(this as *mut WasmGraphBuilderBase_e0c4))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            base,
            load_kind,
            rep,
            offset,
        )
    }
}
