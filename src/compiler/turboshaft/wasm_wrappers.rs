// Copyright 2024 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/wasm-wrappers-inl.h, src/compiler/turboshaft/wasm-wrappers.cc, src/compiler/turboshaft/wasm-wrappers.h

use crate::instance_types;
use crate::builtin_definitions::builtin;
use crate::include::v8_fast_api_calls::CFunctionInfo;
use crate::include::v8_internal::{Is64, TagRange};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::optional::{__Cr_optional_15d95, __optional_storage_base_WasmInlinedFunctionData};
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, pair_V_Word32_V_ExposedTrustedObject};
use crate::lib::initializer_list::initializer_list;
use crate::lib::tuple::{__Cr_get_T_1102_891b9, __Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::opaque::{CanThrowTag, JSDispatchHandleAliasTag, LazyDeoptOnThrowTag, SharedFlagTag};
use crate::src::base::bit_field::{
    BitField_bool_1_1, BitField_bool_2_1, BitField_bool_3_1, BitField_bool_5_1, BitField_bool_6_1,
};
use crate::src::base::flags::{Flags, base_op_and_T_T_da37f};
use crate::src::base::functional::function_ref::base_FunctionRef_fn_5e21f;
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, CmpGEImpl_usize_i32, FatalNoSecurityImpact, V8_Fatal, kUnimplementedCodeMessage,
};
use crate::src::base::small_vector::{
    SmallVector_OpIndex_1, SmallVector_OpIndex_16, SmallVector_OpIndex_8, SmallVector_RegisterRepresentation_2,
    base_kInlineSize_be768, base_kInlineSize_d423a, base_kInlineSize_d7631, base_kInlineSize_ff5f3,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{
    VectorOf_Vector_OpIndex_ref, base_VectorOf_T_256_260ef, base_VectorOf_T_256_5c07f, base_Vector_02473,
    base_Vector_d161b,
};
use crate::src::builtins::builtins::{Builtin, Builtins};
use crate::src::codegen::bailout_reason::{AbortReason, abort_reason};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    CallInterfaceDescriptor, CallTrampolineDescriptor, IterableToFixedArrayForWasmDescriptor,
    StaticCallInterfaceDescriptor, WasmFXReturnDescriptor, WasmFloat32ToNumberDescriptor,
    WasmFloat64ToTaggedDescriptor,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::{
    FixedSizeSignature_MachineType_1, FixedSizeSignature_MachineType_1_1, FixedSizeSignature_MachineType_1_2,
    Signature, internal_FixedSizeSignature_bf14f,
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
    AssemblerOpInterface, AssemblerOpInterface_ControlFlowHelper_IfState, Assembler_3cdf, Assembler_GraphVisitor_242c,
    CatchScopeImpl, ConditionWithHint, GraphEmitter_2384, GraphEmitter_79b1, ReducerBase, ScopedVar,
    ScopedVar_Float32_23b4, ScopedVar_Float32_5e7f, ScopedVar_Float64_1dd7, ScopedVar_Float64_c933,
    ScopedVar_Number_2c74, ScopedVar_Number_7162, ScopedVar_Word32_bfb1, ScopedVar_Word32_e058, ScopedVar_Word64_6f5f,
    Var, Var_Float32_76c0, Var_Float32_c488, Var_Float64_2448, Var_Float64_d2c3, Var_Number_6525, Var_Number_abfe,
    Var_Word32_1714, Var_Word32_56bb, Var_Word64_4298, kUnknown, turboshaft_Label_12b82, turboshaft_Label_6dde7,
};
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{
    Any, CallTarget, ConstOrV_Float32_f32, ConstOrV_Float64_f64, ConstOrV_Word32_u32, ConstOrV_Word64_usize,
    EagerFrameState, FloatWithBits, LazyFrameState, None_, OpIndex, OptionalOpIndex, OptionalV, Tuple_Word32_Any,
    UntaggedUnion, V, V_Number, WordWithBits,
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
use crate::src::copies::base::logging::CmpLTImpl_usize_u16;
use crate::src::copies::lib::tuple::{get_0_bool_V_HeapObject, get_1_bool_V_HeapObject, get_1_bool_V_Object};
use crate::src::deoptimizer::deoptimize_reason::deoptimize_reason;
use crate::src::execution::frame_constants::TypedFrameConstants;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data_fields::isolate_field_id;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::gen_::intl_wasm::interface_descriptors::{
    WasmAllocateJSArrayDescriptor, WasmInt32ToHeapNumberDescriptor, WasmInternalFunctionCreateExternalDescriptor,
    WasmRethrowExplicitContextDescriptor, WasmTaggedNonSmiToInt32Descriptor, WasmTaggedToFloat64Descriptor,
};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_cef79,
    internal_Cast_T_SourceLocation_520_d1ea1,
};
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::fixed_array::{FixedArray, WeakFixedArray};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, IsJSBoundFunction_Tagged_HeapObject};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::{JSBoundFunction, JSFunction};
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::templates::FunctionTemplateInfo;
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::objects::union::{JSCallable, JSPrimitive, MaybeObject, internal_Union_e13b5};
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
use crate::src::wasm::turboshaft_graph_interface::WasmGraphBuilderBase;
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalValueType, generic_kind, kWasmExternRef, kWasmSharedExternRef, numeric_kind, ref_type_kind,
};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_constants::{
    kArgumentsBuffer, kCEntryFp, kCodeEntry, kInt31MaxValue, kInt31MinValue, kMinimumSupertypeArraySize, kObjectRef,
};
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use crate::src::wasm::wasm_objects::{
    WasmCapiFunctionData, WasmCustomMap, WasmCustomMapWrapper, WasmFuncRef, WasmFunctionData, WasmImportData,
    WasmInstanceObject, WasmInternalFunction, WasmNull, WasmSuspenderObject, WasmTrustedInstanceData, WasmTypeInfo,
};
use crate::src::wasm::wasm_opcodes::IsJSCompatibleSignature;
use crate::src::wasm::wasm_subtyping::IsSubtypeOf;
use crate::src::zone::zone::Zone;
use rt::offset_of;

impl WasmWrapperTSGraphBuilder<Assembler_3cdf> {
    // Include the non-inl header before the rest of the headers.

    pub unsafe fn AbortIfNot(this: *mut Self, condition: V<WordWithBits<32>>, abort_reason: AbortReason) {
        if !FlagValues::debug_code.to_bool() {
            return;
        }
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_79b1>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_aa923(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_3735f(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(condition, branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let message_id =
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_NumberConstant_f64_2e11a(
                            &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                            ))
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
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_WasmCallRuntime_Zone_ptr_FunctionId_initializer_list_const_OpIn_48381(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, Assembler_3cdf::phase_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)), Runtime::kAbort, initializer_list::<OpIndex> { __begin_: &[message_id.base] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 }, AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_NoContextConstant_1a887(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base), StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_cd3db(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
    }

    pub unsafe fn turboshaft_BuildChangeInt32ToNumber_V_Word32_acd0e(
        this: *mut Self,
        value: V<WordWithBits<32>>,
    ) -> V_Number {
        // When inlining into JS, emit a "high-level" JS conversion to allow
        // further optimizations. These are lowered in the MachineLoweringPhase
        // in the JS pipeline.
        if (*this).is_inlining_into_js_ {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ConvertInt32ToNumber_V_Word32_7fdcf(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, value);
        }
        // We expect most integers at runtime to be Smis, so it is important for
        // wrapper performance that Smi conversion be inlined.
        // Double value to test if value can be a Smi, and if so, to convert it.
        let add = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Int32AddCheckOverflow_ConstOrV_Word32_u32_ConstOrV_Word32_u32_229b0(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(value), ConstOrV_Word32_u32::new_Word32(value));
        let ovf = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Projection_T_4349_c9005::<
            32,
            WordWithBits<32>,
            1,
        >(
            &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>))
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
        rt::local!(result, ScopedVar_Number_2c74);
        ScopedVar_Number_2c74::ctor_WasmWrapperTSGraphBuilder_f352_ptr_V_Number(
            result,
            this,
            V_Number::new_OpIndex(OpIndex::Invalid()),
        );
        let _result = rt::guard(result);
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_79b1>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_aa923(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_3735f(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(ovf, branch_hint::kFalse), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // If it didn't overflow, the result is {2 * value} as pointer-sized
                    // value.
                    Var_Number_6525::turboshaft_op_assign_T_cd6c9(result as *mut Var_Number_6525, V_Number::new_T::<Smi>(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_BitcastWord32ToSmi_V_Word32_7c193(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Projection_T_4349_c9005::<32, WordWithBits<32>, 0>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, add))));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_a8f8f(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // Otherwise, call builtin, to convert to a HeapNumber.
                    Var_Number_6525::turboshaft_op_assign_T_cd6c9(
                        result as *mut Var_Number_6525,
                        V_Number::new_OpIndex(Self::CallBuiltin_87bd(
                            this,
                            builtin::WasmInt32ToHeapNumber,
                            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
                            value,
                        )),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_cd3db(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        Var_Number_6525::turboshaft_to_V_Number_Number_const_1055_12287(result as *const Var_Number_6525)
    }

    pub unsafe fn turboshaft_BuildToJSFunctionRef_V_WasmFuncRef_V_Context_c08b0(
        this: *mut Self,
        ret_: V<WasmFuncRef>,
        context: V<Context>,
    ) -> V<Object> {
        let internal =
            WasmGraphBuilderBase::<Assembler_3cdf>::wasm_LoadInternalFunctionFromFuncRef_V_WasmFuncRef_Kind_5ab81(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ret_,
                LoadOp_Kind::TaggedBase().Immutable(),
            );
        let maybe_external = V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_ddcd4(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, internal.base, LoadOp_Kind::TaggedBase(), MemoryRepresentation::TaggedPointer(), offset_of!(WasmInternalFunction, external_) as i32));
        rt::local!(result, ScopedVar<Object, Assembler_3cdf>);
        ScopedVar::<Object, Assembler_3cdf>::ctor_WasmWrapperTSGraphBuilder_f352_ptr_V_Object(
            result,
            this,
            V::<Object>::new_OpIndex(OpIndex::Invalid()),
        );
        let _result = rt::guard(result);
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_79b1>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_aa923(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_958d3(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_f91f2(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(maybe_external), V::<MaybeObject>::new_T::<Undefined>(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadRoot_5128_aa99b::<Undefined, 0>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base))), branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var::<Object, Assembler_3cdf>::turboshaft_op_assign_T_cd6c9(
                        result as *mut Var<Object, Assembler_3cdf>,
                        V::<Object>::new_OpIndex(Self::CallBuiltin_1886(
                            this,
                            builtin::WasmInternalFunctionCreateExternal,
                            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
                            internal,
                            context,
                        )),
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_a8f8f(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var::<Object, Assembler_3cdf>::turboshaft_op_assign_T_cd6c9(
                        result as *mut Var<Object, Assembler_3cdf>,
                        maybe_external,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_cd3db(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        Var::<Object, Assembler_3cdf>::turboshaft_to_V_Object_Object_const_1055_20185(
            result as *const Var<Object, Assembler_3cdf>,
        )
    }

    pub unsafe fn turboshaft_ToJS_OpIndex_CanonicalValueType_V_Context_55637(
        this: *mut Self,
        ret_: OpIndex,
        type_: CanonicalValueType,
        context: V<Context>,
    ) -> V<Object> {
        if type_.base.is_numeric() {
            match type_.base.numeric_kind() {
                numeric_kind::kI32 => {
                    return V::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(
                        Self::turboshaft_BuildChangeInt32ToNumber_V_Word32_acd0e(
                            this,
                            V::<WordWithBits<32>>::new_OpIndex(ret_),
                        ),
                    );
                }
                numeric_kind::kI64 => return V::<Object>::new_T::<BigInt>(
                    WasmGraphBuilderBase::<Assembler_3cdf>::wasm_BuildChangeInt64ToBigInt_V_Word64_StubCallMode_29c28(
                        this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                        V::<WordWithBits<64>>::new_OpIndex(ret_),
                        stub_call_mode::kCallBuiltinPointer,
                    ),
                ),
                numeric_kind::kF32 => {
                    return V::<Object>::new_OpIndex(Self::CallBuiltin_3c16(
                        this,
                        builtin::WasmFloat32ToNumber,
                        Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
                        ret_,
                    ));
                }
                numeric_kind::kF64 => {
                    return V::<Object>::new_OpIndex(Self::CallBuiltin_2a86(
                        this,
                        builtin::WasmFloat64ToNumber,
                        Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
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
                rt::local!(result, ScopedVar<Object, Assembler_3cdf>);
                ScopedVar::<Object, Assembler_3cdf>::ctor_WasmWrapperTSGraphBuilder_f352_ptr_V_Object(
                    result,
                    this,
                    V::<Object>::new_OpIndex(OpIndex::Invalid()),
                );
                let _result = rt::guard(result);
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_79b1>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_aa923(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_958d3(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_f91f2(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<MaybeObject>::new_OpIndex(ret_), V::<MaybeObject>::new_T::<WasmNull>(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadRoot_5128_aa99b::<WasmNull, 204>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base))), branch_hint::kNone), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            Var::<Object, Assembler_3cdf>::turboshaft_op_assign_T_cd6c9(result as *mut Var<Object, Assembler_3cdf>, V::<Object>::new_T::<Null>(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadRoot_5128_aa99b::<Null, 2>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base)));
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_a8f8f(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            Var::<Object, Assembler_3cdf>::turboshaft_op_assign_T_cd6c9(
                                result as *mut Var<Object, Assembler_3cdf>,
                                Self::turboshaft_BuildToJSFunctionRef_V_WasmFuncRef_V_Context_c08b0(
                                    this,
                                    V::<WasmFuncRef>::Cast(ret_),
                                    context,
                                ),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_cd3db(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                return Var::<Object, Assembler_3cdf>::turboshaft_to_V_Object_Object_const_1055_20185(
                    result as *const Var<Object, Assembler_3cdf>,
                );
            } else {
                // Non-nullable funcref.
                return Self::turboshaft_BuildToJSFunctionRef_V_WasmFuncRef_V_Context_c08b0(
                    this,
                    V::<WasmFuncRef>::Cast(ret_),
                    context,
                );
            }
        }
        // Always null.
        if type_.base.is_none_type() {
            return V::<Object>::new_T::<Null>(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadRoot_5128_aa99b::<Null, 2>(
                    &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                        this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                    ))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ),
            );
        }
        rt::local!(done, turboshaft_Label_6dde7<Object>);
        turboshaft_Label_6dde7::<Object>::ctor(
            done,
            WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        rt::local!(runtime, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_eae7(
            runtime,
            WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _runtime = rt::guard(runtime);
        let is_abs = type_.base.is_abstract_ref();
        let is_any = is_abs && type_.base.generic_kind() == generic_kind::kAny;
        let is_eq = is_abs && type_.base.generic_kind() == generic_kind::kEq;
        let is_i31 = is_abs && type_.base.generic_kind() == generic_kind::kI31;
        let is_struct = is_abs && type_.base.generic_kind() == generic_kind::kStruct;
        let is_extern = is_abs && type_.base.generic_kind() == generic_kind::kExtern;
        let can_be_smi = is_any || is_eq || is_i31 || is_extern;
        let can_be_shared_string = IsSubtypeOf(type_, kWasmSharedExternRef.base.to_CanonicalValueType())
            || (*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&type_.base.is_shared()) && is_any);
        let must_be_descriptor =
            type_.base.has_index() && TypeCanonicalizer::is_descriptor(GetTypeCanonicalizer(), type_.ref_index());
        let can_be_descriptor = must_be_descriptor || is_any || is_eq || is_struct;
        if can_be_smi {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_66f61::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_IsSmi_V_Object_44d2b(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(ret_)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Object>>::new_OpIndex_ref(ret_));
        }
        if type_.base.is_nullable() && type_.base.use_wasm_null() {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_66f61::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_f91f2(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<MaybeObject>::new_OpIndex(ret_), V::<MaybeObject>::new_T::<WasmNull>(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadRoot_5128_aa99b::<WasmNull, 204>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base))), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<Null>(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadRoot_5128_aa99b::<Null, 2>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base)));
        }
        // If we don't need the instance type, the load will be eliminated.
        let instance_type = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadInstanceTypeField_V_Map_53918(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadMapField_V_Object_SharedFlag_91f50(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(ret_), StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)));
        // We have to unshare shared strings before passing them to JS.
        if can_be_shared_string {
            let is_string = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_82bc9(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Word32Constant_i32_13a2b(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, instance_types::FIRST_NONSTRING_TYPE as i32)));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_4f269(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(is_string, branch_hint::kNone), runtime, rt::zeroed!(__Cr_tuple_ae173));
        }
        // Indexed and generic types that could be a descriptor struct have to
        // check for {ret} being a descriptor, and load its JS wrapper if so.
        if (*v8_flags.p()).wasm_merged_descriptors.to_bool() && can_be_descriptor {
            if !must_be_descriptor {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Object_ConditionWithHint_Label_Object_ref_tuple_V_Obje_0f52e(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ac3e0(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::WASM_CUSTOM_MAP_TYPE as u32)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Object>>::new_OpIndex_ref(ret_));
            }
            // At this point, it's guaranteed that {ret} is a WasmCustomMap.
            let maybe_wrapper = V::<HeapObject>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_ddcd4(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ret_, LoadOp_Kind::TaggedBase(), MemoryRepresentation::TaggedPointer(), offset_of!(WasmCustomMap, js_wrapper_) as i32));
            // The wrapper is lazily created on first use.
            let no_wrapper = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_f91f2(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<HeapObject>(maybe_wrapper), V::<MaybeObject>::new_T::<Null>(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadRoot_5128_aa99b::<Null, 2>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base)));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_4f269(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(no_wrapper, branch_hint::kFalse), runtime, rt::zeroed!(__Cr_tuple_ae173));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_328b1::<
                Object,
            >(
                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
                done,
                &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<HeapObject>(maybe_wrapper),
            );
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_328b1::<
                Object,
            >(
                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
                done,
                &__Cr_tuple_39ed7::<V<Object>>::new_OpIndex_ref(ret_),
            );
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_252b1(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, runtime, SourceLocation::CurrentIfDebug());
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_328b1::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Object>>::new_OpIndex_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_WasmCallRuntime_Zone_ptr_FunctionId_initializer_list_const_OpIn_48381(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, Assembler_3cdf::phase_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)), Runtime::kWasmWasmToJSObject, initializer_list::<OpIndex> { __begin_: &[ret_] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 }, AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_NoContextConstant_1a887(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base), StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true))));
        let mut parts_2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Bind_Label_Object_Label_Object_ref_SourceLocation_5684_fcaa1(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Object(&raw mut parts_2);
        *result
    }

    pub unsafe fn turboshaft_BuildCallWasmFromWrapper_Zone_ptr_CanonicalSig_ptr_V_Word32_Vector_OpInd_2a886(
        this: *mut Self,
        zone: *mut Zone,
        sig: *const CanonicalSig,
        callee: V<WordWithBits<32>>,
        args: base_Vector_02473<OpIndex>,
        returns: base_Vector_02473<OpIndex>,
        frame_state: OptionalV<LazyFrameState>,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) {
        let needs_frame_state = frame_state.base.base.valid();
        // If we have a current_catch_block() there is a catch handler, the reduction
        // was triggered from AssembleOutputGraphCheckException, and we don't need to
        // lazy-deoptimize. Otherwise we use the LazyDeoptOnThrow value from the call
        // descriptor of the Call we are inlining.
        let descriptor = TSCallDescriptor::Create(
            GetWasmCallDescriptor_CanonicalValueType(
                Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                )),
                sig as *const Signature<CanonicalValueType>,
                kWasmIndirectFunction,
                needs_frame_state,
            ),
            StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true),
            lazy_deopt_on_throw,
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Call_V_CallTarget_OptionalV_LazyFrameState_Vector_co_a8e79::<UntaggedUnion<Any, None_>>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<CallTarget>::new_T::<WordWithBits<32>>(callee), frame_state, VectorOf_Vector_OpIndex_ref(args).to_Vector_const_OpIndex_OpIndex(), descriptor, OpEffects::new().CanCallAnything()).base;
        if Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) == 1 {
            *returns.op_index(0) = call;
        } else if Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) > 1 {
            let mut i: u32 = 0;
            while (i as usize)
                < Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>)
            {
                let type_ =
                    Signature::<CanonicalValueType>::GetReturn(sig as *const Signature<CanonicalValueType>, i as usize);
                *returns.op_index(i as usize) = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_2cdea(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<Any>::new_OpIndex(call), i as u16, WasmGraphBuilderBase::<Assembler_3cdf>::RepresentationFor(this as *mut WasmGraphBuilderBase<Assembler_3cdf>, type_.base)).base;
                i = i.wrapping_add(1);
            }
        }
    }

    pub unsafe fn turboshaft_ConvertWasmResultsToJS_Vector_OpIndex_V_Context_328c9(
        this: *mut Self,
        returns: base_Vector_02473<OpIndex>,
        js_context: V<Context>,
    ) -> V<Object> {
        if Signature::<CanonicalValueType>::return_count((*this).sig_ as *const Signature<CanonicalValueType>) == 0 {
            V::<Object>::new_T::<Undefined>(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadRoot_5128_aa99b::<Undefined, 0>(
                    &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                        this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                    ))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ),
            )
        } else if Signature::<CanonicalValueType>::return_count((*this).sig_ as *const Signature<CanonicalValueType>)
            == 1
        {
            Self::turboshaft_ToJS_OpIndex_CanonicalValueType_V_Context_55637(
                this,
                *returns.op_index(0),
                Signature::<CanonicalValueType>::GetReturn((*this).sig_ as *const Signature<CanonicalValueType>, 0),
                js_context,
            )
        } else {
            // We currently cannot inline Wasm functions with multi-return.
            let return_count =
                Signature::<CanonicalValueType>::return_count((*this).sig_ as *const Signature<CanonicalValueType>)
                    as i32;
            let size = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_SmiConstant_Tagged_Smi_378bb(
                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ))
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
            let jsval =
                V::<Object>::new_T::<JSArray>(Self::turboshaft_BuildCallAllocateJSArray_V_Number_V_Object_9127a(
                    this,
                    V_Number::new_T::<Smi>(size),
                    V::<Object>::new_T::<Context>(js_context),
                ));
            let fixed_array = V::<FixedArray>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_ddcd4(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, jsval.base, LoadOp_Kind::TaggedBase(), MemoryRepresentation::TaggedPointer(), offset_of!(JSObject, elements_) as i32));
            for i in 0..return_count {
                let value = Self::turboshaft_ToJS_OpIndex_CanonicalValueType_V_Context_55637(
                    this,
                    *returns.op_index(i as usize),
                    Signature::<CanonicalValueType>::GetReturn(
                        (*this).sig_ as *const Signature<CanonicalValueType>,
                        i as usize,
                    ),
                    js_context,
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_StoreFixedArrayElement_V_FixedArray_i32_V_Object_WriteBarrierKind_bool_cc13e(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, fixed_array, i, value, kFullWriteBarrier, false);
            }
            jsval
        }
    }

    /// Overload for the inlined JS-to-Wasm wrapper.
    /// Returns the result of the Wasm function converted to a JS value.
    pub unsafe fn turboshaft_BuildJSToWasmWrapper_Handle_WasmInternalFunction_V_Context_Vector_co_5cc5b(
        this: *mut Self,
        inlined_internal_function: Handle<WasmInternalFunction>,
        mut js_context: V<Context>,
        arguments: base_Vector_d161b<OpIndex>,
        lazy_frame_state: OptionalV<LazyFrameState>,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<Any> {
        // JS-to-Wasm wrappers are compiled per isolate, so they can emit
        // isolate-dependent code.
        // All parameters are set if and only if we are inlining the wrapper.
        // We only need a `caller_frame_state` if there actually are arguments to
        // convert.
        let wasm_param_count =
            Signature::<CanonicalValueType>::parameter_count((*this).sig_ as *const Signature<CanonicalValueType>)
                as i32;
        let _cmp = CmpEQImpl_bool_bool(
            (*this).is_inlining_into_js_ && wasm_param_count > 0,
            caller_frame_state.base.base.valid(),
        );
        rt::check!(_cmp, V8_Fatal, c"is_inlining_into_js_ && wasm_param_count > 0 == caller_frame_state.valid()");
        Assembler_3cdf::Bind(
            WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>),
            Assembler_3cdf::NewBlock(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            SourceLocation::CurrentIfDebug(),
        );
        let mut js_closure = V::<JSFunction>::new_OpIndex(OpIndex::Invalid());
        rt::local!(params, SmallVector_OpIndex_16);
        SmallVector_OpIndex_16::ctor_usize_allocator_OpIndex_ref::<{ base_kInlineSize_d7631 }>(
            params,
            wasm_param_count as usize,
            rt::zeroed!(allocator<OpIndex>),
        );
        let _params = rt::guard(params);
        let param_offset: i32 = 1; // Skip the JS receiver.
        if (*this).is_inlining_into_js_ {
            // We only marked this call for inlining in Turbolev if the argument counts
            // matched already there.
            // Note that the JS `CallOp` in Turboshaft contains extra arguments at the
            // end (e.g. argument count, context), see `turbolev-graph-builder.cc`,
            // hence we `CHECK_GE` here.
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
            js_closure = V::<JSFunction>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_49a17(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, Linkage::kJSCallClosureParamIndex, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
            js_context = V::<Context>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_49a17(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, Linkage::GetJSCallContextParamIndex(wasm_param_count.wrapping_add(1)), RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
            // Prepare Param() nodes.
            for i in 0..wasm_param_count {
                *SmallVector_OpIndex_16::op_index(params, i as usize) = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_49a17(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, i.wrapping_add(param_offset), RegisterRepresentation::Tagged(), std::ptr::null::<i8>());
            }
        }
        if !IsJSCompatibleSignature((*this).sig_) {
            // Throw a TypeError. Use the js_context of the calling JavaScript
            // function (passed as a parameter), such that the generated code is
            // js_context independent.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_WasmCallRuntime_Zone_ptr_FunctionId_initializer_list_const_OpIn_48381(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, Assembler_3cdf::phase_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)), Runtime::kWasmThrowJSTypeError, initializer_list::<OpIndex>::new(), js_context, StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Unreachable_1a77a(
                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            );
            return V::<Any>::new_OpIndex(OpIndex::Invalid());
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
        let mut internal = OptionalV::<WasmInternalFunction>::new();
        if !(*this).is_inlining_into_js_ {
            let sfi = Self::turboshaft_LoadSharedFunctionInfo_V_Object_cf690(
                this,
                V::<Object>::new_T::<JSFunction>(js_closure),
            );
            let function_data = V::<WasmFunctionData>::Cast_T::<Object>(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadTrustedPointer_V_HeapObject_Kind_TrustedPointerTagRange_i32_3af3d(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<HeapObject>::new_T::<SharedFunctionInfo>(sfi), LoadOp_Kind::TaggedBase().Immutable(), TagRange::new(kWasmExportedFunctionDataTrustedPointerTag), offset_of!(SharedFunctionInfo, trusted_function_data_) as i32));
            internal = OptionalV::<WasmInternalFunction>::new_T::<WasmInternalFunction>(V::<WasmInternalFunction>::Cast_T::<Object>(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadProtectedPointerField_V_Object_Kind_i32_c4fc3(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<Object>::new_T::<WasmFunctionData>(function_data), LoadOp_Kind::TaggedBase().Immutable(), offset_of!(WasmFunctionData, protected_internal_) as i32)));
        }
        // Convert JS parameters to Wasm values.
        // instance_data
        let args_count = wasm_param_count.wrapping_add(1);
        rt::local!(args, SmallVector_OpIndex_16);
        SmallVector_OpIndex_16::ctor_usize_allocator_OpIndex_ref::<{ base_kInlineSize_d7631 }>(
            args,
            args_count as usize,
            rt::zeroed!(allocator<OpIndex>),
        );
        let _args = rt::guard(args);
        for i in 0..wasm_param_count {
            let arg = Self::turboshaft_FromJS_V_Object_V_Context_CanonicalValueType_OptionalV_8a9fd(
                this,
                V::<Object>::new_OpIndex(*SmallVector_OpIndex_16::op_index(params, i as usize)),
                js_context,
                Signature::<CanonicalValueType>::GetParam(
                    (*this).sig_ as *const Signature<CanonicalValueType>,
                    i as usize,
                ),
                caller_frame_state,
            );
            if !arg.has_value() {
                return V::<Any>::new_OpIndex(OpIndex::Invalid());
            }
            *SmallVector_OpIndex_16::op_index(args, i.wrapping_add(1) as usize) = arg.value();
        }
        // Inline the Wasm function body, if possible.
        rt::local!(returns, SmallVector_OpIndex_1);
        SmallVector_OpIndex_1::ctor_usize_allocator_OpIndex_ref::<{ base_kInlineSize_d423a }>(
            returns,
            Signature::<CanonicalValueType>::return_count((*this).sig_ as *const Signature<CanonicalValueType>),
            rt::zeroed!(allocator<OpIndex>),
        );
        let _returns = rt::guard(returns);
        let inlining_result = WasmBodyInliningResult::new();
        // If the Wasm function was not inlined, we need to call it. Even when we
        // don't inline the Wasm body, we may be inlining the wrapper. In that case,
        // the target Wasm function is statically known, so we can bake in its call
        // target and `implicit_arg` as constants instead of loading them through the
        // JS closure at runtime.
        if !inlining_result.success {
            let mut parts: pair_V_Word32_V_ExposedTrustedObject = if (*this).is_inlining_into_js_ {
                WasmGraphBuilderBase::<Assembler_3cdf>::wasm_BuildFunctionTargetAndImplicitArg_DirectHandle_WasmInternalFunction_ff187(this as *mut WasmGraphBuilderBase<Assembler_3cdf>, DirectHandle::<WasmInternalFunction>::internal_new_T_674_f08ef(inlined_internal_function))
            } else {
                WasmGraphBuilderBase::<Assembler_3cdf>::wasm_BuildFunctionTargetAndImplicitArg_V_WasmInternalFunction_334b0(this as *mut WasmGraphBuilderBase<Assembler_3cdf>, internal.value())
            };
            let target = __Cr_get_T_610_8d36b::<V<WordWithBits<32>>, V<ExposedTrustedObject>>(&raw mut parts);
            let implicit_arg = __Cr_get_T_610_04e97::<V<WordWithBits<32>>, V<ExposedTrustedObject>>(&raw mut parts);
            *SmallVector_OpIndex_16::op_index(args, 0) = (*implicit_arg).base;
            Self::turboshaft_BuildCallWasmFromWrapper_Zone_ptr_CanonicalSig_ptr_V_Word32_Vector_OpInd_2a886(
                this,
                Assembler_3cdf::phase_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                )),
                (*this).sig_,
                *target,
                base_VectorOf_T_256_5c07f::<OpIndex, 16, 64>(args),
                base_VectorOf_T_256_5c07f::<OpIndex, 1, 4>(returns),
                lazy_frame_state,
                lazy_deopt_on_throw,
            );
        }
        // In either case (Wasm body was inlined or not), we need to convert the
        // result(s) to JavaScript value(s).
        V::<Any>::new_T::<Object>(Self::turboshaft_ConvertWasmResultsToJS_Vector_OpIndex_V_Context_328c9(
            this,
            base_VectorOf_T_256_5c07f::<OpIndex, 1, 4>(returns),
            js_context,
        ))
    }

    /// Overload for the "regular" non-inlined compiled JS-to-Wasm wrapper.
    pub unsafe fn BuildJSToWasmWrapper(this: *mut Self) {
        let result = Self::turboshaft_BuildJSToWasmWrapper_Handle_WasmInternalFunction_V_Context_Vector_co_5cc5b(
            this,
            Handle::<WasmInternalFunction>::new(),
            V::<Context>::new_OpIndex(OpIndex::Invalid()),
            base_Vector_d161b::<OpIndex>::new(),
            OptionalV::<LazyFrameState>::new(),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
            OptionalV::<EagerFrameState>::new_OpIndex(OpIndex::Invalid()),
        );
        if result.base.valid() {
            // Invalid signature.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Return_OpIndex_518fb(
                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ))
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
        // Wasm-to-JS wrappers need to be isolate-independent (as of now).
        let wasm_count =
            Signature::<CanonicalValueType>::parameter_count((*this).sig_ as *const Signature<CanonicalValueType>)
                as i32;
        Assembler_3cdf::Bind(
            WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>),
            Assembler_3cdf::NewBlock(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            SourceLocation::CurrentIfDebug(),
        );
        rt::local!(wasm_params, SmallVector_OpIndex_16);
        SmallVector_OpIndex_16::ctor_usize_allocator_OpIndex_ref::<{ base_kInlineSize_d7631 }>(
            wasm_params,
            wasm_count as usize,
            rt::zeroed!(allocator<OpIndex>),
        );
        let _wasm_params = rt::guard(wasm_params);
        let ref_ = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_49a17(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, 0, RegisterRepresentation::Tagged(), std::ptr::null::<i8>());
        for i in 0..wasm_count {
            let rep = WasmGraphBuilderBase::<Assembler_3cdf>::RepresentationFor(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                Signature::<CanonicalValueType>::GetParam(
                    (*this).sig_ as *const Signature<CanonicalValueType>,
                    i as usize,
                )
                .base,
            );
            *SmallVector_OpIndex_16::op_index(wasm_params, i as usize) = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_49a17(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, 1i32.wrapping_add(i), rep, std::ptr::null::<i8>());
        }
        let native_context = V::<Context>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_ddcd4(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ref_, LoadOp_Kind::TaggedBase(), MemoryRepresentation::TaggedPointer(), offset_of!(WasmImportData, native_context_) as i32));
        if kind == import_call_kind::kRuntimeTypeError {
            // =======================================================================
            // === Runtime TypeError =================================================
            // =======================================================================
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_WasmCallRuntime_Zone_ptr_FunctionId_initializer_list_const_OpIn_48381(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, (*this).base.zone_, Runtime::kWasmThrowJSTypeError, initializer_list::<OpIndex>::new(), native_context, StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Unreachable_1a77a(
                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ))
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
        let mut parts = WasmGraphBuilderBase::<Assembler_3cdf>::wasm_BuildSwitchToTheCentralStackIfNeeded_878eb(
            this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
        );
        let old_sp = __Cr_get_T_610_8d36b::<V<WordWithBits<64>>, V<WordWithBits<64>>>(&raw mut parts);
        let old_limit = __Cr_get_T_610_04e97::<V<WordWithBits<64>>, V<WordWithBits<64>>>(&raw mut parts);
        let mut suspender = OpIndex::Invalid();
        if suspend == kSuspend {
            {
                suspender = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_ddcd4(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_IsolateField_IsolateFieldId_34d1b(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, isolate_field_id::kActiveSuspender), LoadOp_Kind::RawAligned(), MemoryRepresentation::AnyUncompressedTagged(), 0);
            }
            if (*v8_flags.p()).stress_wasm_stack_switching.to_bool() {
                let for_stress_testing = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_f91f2(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadTaggedField_V_Object_i32_3274_5404f::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(suspender), offset_of!(WasmSuspenderObject, resume_) as i32)), V::<MaybeObject>::new_T::<Undefined>(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadRoot_5128_aa99b::<Undefined, 0>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base)));
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_79b1>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_aa923(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_958d3(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(for_stress_testing, branch_hint::kNone), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_WasmCallRuntime_Zone_ptr_FunctionId_initializer_list_const_OpIn_48381(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, Assembler_3cdf::phase_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)), Runtime::kThrowWasmJSPISuspendError, initializer_list::<OpIndex>::new(), native_context, StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true));
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Unreachable_1a77a(
                                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                                ))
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
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_cd3db(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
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
            let active_stack_has_js_frames = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_WordPtrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_f807b(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_IntPtrConstant_isize_8b101(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, 0)), ConstOrV_Word64_usize::new_Word64(*old_sp)).base;
            {
                let mut state =
                    rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_79b1>>);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_aa923(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_958d3(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new_OpIndex(active_stack_has_js_frames, branch_hint::kNone), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_WasmCallRuntime_Zone_ptr_FunctionId_initializer_list_const_OpIn_48381(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, Assembler_3cdf::phase_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)), Runtime::kThrowWasmJSPISuspendError, initializer_list::<OpIndex>::new(), native_context, StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true));
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Unreachable_1a77a(
                            &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                            ))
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
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_cd3db(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                    }
                    bound = false as i32;
                    iteration = iteration.wrapping_add(1);
                }
            }
            if (*v8_flags.p()).wasm_wasmfx.to_bool() {
                // Also check that potential inactive WasmFX stacks don't contain host
                // frames.
                let isolate = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_IsolateField_IsolateFieldId_34d1b(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, isolate_field_id::kIsolateAddress);
                let mut sig = rt::room!(FixedSizeSignature_MachineType_1_1);
                {
                    let mut t_1 = rt::room!(FixedSizeSignature_MachineType_1);
                    internal_FixedSizeSignature_bf14f::<MachineType>::Returns_MachineType(
                        &raw mut t_1,
                        MachineType::Int32(),
                    );
                    FixedSizeSignature_MachineType_1::Params_MachineType(
                        &raw mut sig,
                        &raw mut t_1,
                        MachineType::Pointer(),
                    );
                }
                let has_js_frames = WasmGraphBuilderBase::<Assembler_3cdf>::wasm_CallC_MachineSignature_ptr_ExternalReference_initiali_27f11(this as *mut WasmGraphBuilderBase<Assembler_3cdf>, &raw mut sig as *const Signature<MachineType>, ExternalReference::wasm_suspender_has_js_frames(), initializer_list::<OpIndex> { __begin_: &[isolate] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 });
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_79b1>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_aa923(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_958d3(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new_OpIndex(has_js_frames, branch_hint::kNone), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_WasmCallRuntime_Zone_ptr_FunctionId_initializer_list_const_OpIn_48381(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, Assembler_3cdf::phase_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)), Runtime::kThrowWasmJSPISuspendError, initializer_list::<OpIndex>::new(), native_context, StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true));
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Unreachable_1a77a(
                                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                                ))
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
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_cd3db(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
            }
        }
        let pushed_count = expected_arity.max(wasm_count);
        // Check that the central stack has enough space for the outgoing parameters
        // when they exceed the deoptimization stack limit slack (otherwise the JS
        // callee's entry stack check is sufficient).
        if (pushed_count.wrapping_add(1) as isize).wrapping_mul(kSystemPointerSize as isize)
            > kStackLimitSlackForDeoptimizationInBytes as isize
        {
            let stack_limit = V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_ddcd4(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_IsolateField_IsolateFieldId_34d1b(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, isolate_field_id::kRealJsLimit), LoadOp_Kind::NotLoadEliminable(&mut LoadOp_Kind::RawAligned()), MemoryRepresentation::UintPtr(), 0));
            {
                let mut state =
                    rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_79b1>>);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_aa923(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_3735f(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_StackPointerGreaterThan_V_Word64_StackCheckKind_28a96(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, stack_limit, stack_check_kind::kWasm), branch_hint::kTrue), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_WasmCallRuntime_Zone_ptr_FunctionId_initializer_list_const_OpIn_48381(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, Assembler_3cdf::phase_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)), Runtime::kThrowStackOverflow, initializer_list::<OpIndex>::new(), native_context, StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true));
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Unreachable_1a77a(
                            &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                            ))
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
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_cd3db(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                    }
                    bound = false as i32;
                    iteration = iteration.wrapping_add(1);
                }
            }
        }
        let undefined_node = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadRoot_5128_aa99b::<
            Undefined,
            0,
        >(
            &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>))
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
        rt::local!(args, SmallVector_OpIndex_16);
        SmallVector_OpIndex_16::ctor_usize_allocator_OpIndex_ref::<{ base_kInlineSize_d7631 }>(
            args,
            pushed_count.wrapping_add(4).wrapping_add(if has_dispatch_handle { 1 } else { 0 }) as usize,
            rt::zeroed!(allocator<OpIndex>),
        );
        let _args = rt::guard(args);
        let _cmp = CmpLTImpl_usize_u16(SmallVector_OpIndex_16::size(args), u16::MAX);
        rt::check!(
            _cmp,
            V8_Fatal,
            c"args.size() < std::numeric_limits< decltype(compiler::turboshaft::Operation::input_count)>::max()"
        );
        // Position of the first wasm argument in the JS arguments.
        let mut pos: i32 = if kind == import_call_kind::kUseCallBuiltin { 3 } else { 1 };
        {
            rt::temp!(t_2, SmallVector_OpIndex_16);
            pos = Self::AddArgumentNodes(
                this,
                base_VectorOf_T_256_5c07f::<OpIndex, 16, 64>(args),
                pos,
                {
                    SmallVector_OpIndex_16::base_ctor_T_2eba1::<{ base_kInlineSize_d7631 }>(t_2.p(), wasm_params);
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
        let callable_node = V::<JSFunction>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_ddcd4(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ref_, LoadOp_Kind::TaggedBase(), MemoryRepresentation::TaggedPointer(), offset_of!(WasmImportData, callable_) as i32));
        let mut call: OpIndex = match kind {
            import_call_kind::kJSFunction => {
                let call_descriptor = Linkage::GetJSCallDescriptor_u16(
                    Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                        this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                    )),
                    false,
                    pushed_count.wrapping_add(1),
                    JSParameterCount(expected_arity) as u16,
                    Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
                    Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
                );
                let ts_call_descriptor = TSCallDescriptor::Create(
                    call_descriptor,
                    StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true),
                    StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
                    Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                        this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                    )),
                    std::ptr::null::<JSWasmCallParameters>(),
                );
                let callee_context = Self::LoadContextFromJSFunction(this, callable_node);
                // Determine receiver at runtime.
                *SmallVector_OpIndex_16::op_index(args, 0) =
                    Self::BuildReceiverNode(this, callable_node, callee_context, undefined_node).base;
                *SmallVector_OpIndex_16::op_index(args, pos as usize) = undefined_node.base;
                pos = pos.wrapping_add(1); // new target
                *SmallVector_OpIndex_16::op_index(args, pos as usize) =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Word32Constant_i32_13a2b(
                        &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                            this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                        ))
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
                pos = pos.wrapping_add(1); // argument count
                *SmallVector_OpIndex_16::op_index(args, pos as usize) =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Word32Constant_u32_3ab0d(
                        &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                            this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                        ))
                        .base_SelectLoweringReducer_a2e4
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base
                        .base,
                        *StrongAlias::<JSDispatchHandleAliasTag, u32>::value_const(kPlaceholderDispatchHandle_.p()),
                    )
                    .base;
                pos = pos.wrapping_add(1);
                *SmallVector_OpIndex_16::op_index(args, pos as usize) = callee_context.base;
                pos = pos.wrapping_add(1);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Call_V_CallTarget_OptionalV_LazyFrameState_Vector_co_a8e79::<UntaggedUnion<Any, None_>>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<CallTarget>::new_T::<JSFunction>(callable_node), OptionalV::<LazyFrameState>::new_OpIndex(OpIndex::Invalid()), base_VectorOf_T_256_5c07f::<OpIndex, 16, 64>(args).to_Vector_const_OpIndex_OpIndex(), ts_call_descriptor, OpEffects::new().CanCallAnything()).base
            }
            import_call_kind::kUseCallBuiltin => {
                let target = WasmGraphBuilderBase::<Assembler_3cdf>::wasm_GetBuiltinPointerTarget_Builtin_36fa5(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                    builtin::Call_ReceiverIsAny,
                );
                *SmallVector_OpIndex_16::op_index(args, 0) = callable_node.base;
                *SmallVector_OpIndex_16::op_index(args, 1) =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Word32Constant_i32_13a2b(
                        &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                            this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                        ))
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
                    Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                        this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                    )),
                    &CallTrampolineDescriptor::new().base.base,
                    wasm_count.wrapping_add(1),
                    Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
                    Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
                    stub_call_mode::kCallBuiltinPointer,
                );
                let ts_call_descriptor = TSCallDescriptor::Create(
                    call_descriptor,
                    StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true),
                    StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
                    Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                        this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                    )),
                    std::ptr::null::<JSWasmCallParameters>(),
                );
                // The native_context is sufficient here, because all kind of callables
                // which depend on the context provide their own context. The context
                // here is only needed if the target is a constructor to throw a
                // TypeError, if the target is a native function, or if the target is a
                // callable JSObject, which can only be constructed by the runtime.
                *SmallVector_OpIndex_16::op_index(args, pos as usize) = native_context.base;
                pos = pos.wrapping_add(1);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Call_V_CallTarget_OptionalV_LazyFrameState_Vector_co_a8e79::<UntaggedUnion<Any, None_>>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<CallTarget>::new_OpIndex(target), OptionalV::<LazyFrameState>::new_OpIndex(OpIndex::Invalid()), base_VectorOf_T_256_5c07f::<OpIndex, 16, 64>(args).to_Vector_const_OpIndex_OpIndex(), ts_call_descriptor, OpEffects::new().CanCallAnything()).base
            }
            _ => FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!()),
        };
        if suspend == kSuspend {
            call = Self::BuildSuspend(
                this,
                V::<Object>::new_OpIndex(call),
                V::<Object>::new_OpIndex(ref_),
                V::<Object>::new_OpIndex(suspender),
                old_sp,
                *old_limit,
            )
            .base;
        }
        // Convert the return value(s) back.
        let mut val = OpIndex::new();
        rt::local!(wasm_values, SmallVector_OpIndex_8);
        SmallVector_OpIndex_8::ctor::<{ base_kInlineSize_ff5f3 }>(wasm_values);
        let _wasm_values = rt::guard(wasm_values);
        if Signature::<CanonicalValueType>::return_count((*this).sig_ as *const Signature<CanonicalValueType>) == 0 {
            val = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Word32Constant_i32_13a2b(
                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ))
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
        } else if Signature::<CanonicalValueType>::return_count((*this).sig_ as *const Signature<CanonicalValueType>)
            == 1
        {
            let from_js_val = Self::turboshaft_FromJS_V_Object_V_Context_CanonicalValueType_OptionalV_8a9fd(
                this,
                V::<Object>::new_OpIndex(call),
                native_context,
                Signature::<CanonicalValueType>::GetReturn((*this).sig_ as *const Signature<CanonicalValueType>, 0),
                OptionalV::<EagerFrameState>::new(),
            );
            if !from_js_val.has_value() {
                return;
            }
            val = from_js_val.value();
        } else {
            let fixed_array = Self::BuildMultiReturnFixedArrayFromIterable(this, call, native_context);
            SmallVector_OpIndex_8::base_resize_usize_32333(
                wasm_values,
                Signature::<CanonicalValueType>::return_count((*this).sig_ as *const Signature<CanonicalValueType>),
            );
            let mut i: u32 = 0;
            while (i as usize)
                < Signature::<CanonicalValueType>::return_count((*this).sig_ as *const Signature<CanonicalValueType>)
            {
                let from_js_val = Self::turboshaft_FromJS_V_Object_V_Context_CanonicalValueType_OptionalV_8a9fd(this, AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadFixedArrayElement_V_FixedArray_i32_1044d(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, fixed_array, i as i32), native_context, Signature::<CanonicalValueType>::GetReturn((*this).sig_ as *const Signature<CanonicalValueType>, i as usize), OptionalV::<EagerFrameState>::new());
                if !from_js_val.has_value() {
                    return;
                }
                *SmallVector_OpIndex_8::op_index(wasm_values, i as usize) = from_js_val.value();
                i = i.wrapping_add(1);
            }
        }
        WasmGraphBuilderBase::<Assembler_3cdf>::wasm_BuildSwitchBackFromCentralStack_V_Word64_V_Word64_dff19(
            this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            *old_sp,
            *old_limit,
        );
        if Signature::<CanonicalValueType>::return_count((*this).sig_ as *const Signature<CanonicalValueType>) <= 1 {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Return_OpIndex_518fb(
                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ))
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
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Return_V_Word32_Vector_const_OpIndex_63365(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Word32Constant_i32_13a2b(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, 0), base_VectorOf_T_256_5c07f::<OpIndex, 8, 32>(wasm_values).to_Vector_const_OpIndex_OpIndex());
        }
    }

    pub unsafe fn BuildWasmStackEntryWrapper(this: *mut Self) {
        Assembler_3cdf::Bind(
            WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>),
            Assembler_3cdf::NewBlock(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            SourceLocation::CurrentIfDebug(),
        );
        let stack_metadata = V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_49a17(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, 0, RegisterRepresentation::WordPtr(), std::ptr::null::<i8>()));
        let mut arg_buffer = V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_49a17(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, 1, RegisterRepresentation::WordPtr(), std::ptr::null::<i8>()));
        let func_ref = V::<WasmFuncRef>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_ddcd4(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, stack_metadata.base, LoadOp_Kind::RawAligned(), MemoryRepresentation::UncompressedTaggedPointer(), StackMemory::func_ref_offset()));
        // A a shared wasm object could flow here, but we don't need to mark it as
        // shared for TSAN purposes, because we already did so when it flowed into JS.
        Self::AbortIfNot(this, AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_HasInstanceType_V_Object_InstanceType_SharedFlag_ac8f3(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<Object>::new_T::<WasmFuncRef>(func_ref), instance_types::WASM_FUNC_REF_TYPE, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)), abort_reason::kUnexpectedInstanceType);
        let mut parts =
            WasmGraphBuilderBase::<Assembler_3cdf>::wasm_BuildFunctionTargetAndImplicitArg_V_WasmInternalFunction_334b0(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                WasmGraphBuilderBase::<Assembler_3cdf>::wasm_LoadInternalFunctionFromFuncRef_V_WasmFuncRef_Kind_5ab81(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                    func_ref,
                    LoadOp_Kind::TaggedBase().Immutable(),
                ),
            );
        let target = __Cr_get_T_610_8d36b::<V<WordWithBits<32>>, V<ExposedTrustedObject>>(&raw mut parts);
        let instance = __Cr_get_T_610_04e97::<V<WordWithBits<32>>, V<ExposedTrustedObject>>(&raw mut parts);
        let mut args = Zone::AllocateVector::<OpIndex>(
            Assembler_3cdf::phase_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            1usize.wrapping_add(Signature::<CanonicalValueType>::parameter_count(
                (*this).sig_ as *const Signature<CanonicalValueType>,
            )),
        );
        *args.op_index(0) = (*instance).base;
        // Unpack continuation params.
        IterateWasmFXArgBuffer_CanonicalValueType(
            Signature::<CanonicalValueType>::parameters((*this).sig_ as *const Signature<CanonicalValueType>),
            base_FunctionRef_fn_5e21f::base_new_Lambda_Lambda_ref_102_ac45b(
                &WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_675 {
                    this_: this,
                    args: &raw mut args,
                    arg_buffer: &raw mut arg_buffer,
                },
            ),
        );
        let mut returns = Zone::AllocateVector::<OpIndex>(
            Assembler_3cdf::phase_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            Signature::<CanonicalValueType>::return_count((*this).sig_ as *const Signature<CanonicalValueType>),
        );
        Self::turboshaft_BuildCallWasmFromWrapper_Zone_ptr_CanonicalSig_ptr_V_Word32_Vector_OpInd_2a886(
            this,
            Assembler_3cdf::phase_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            (*this).sig_,
            *target,
            args,
            returns,
            OptionalV::<LazyFrameState>::new(),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        );
        let mut parts_2 = GetBufferSizeAndAlignmentFor_CanonicalValueType(Signature::<CanonicalValueType>::returns(
            (*this).sig_ as *const Signature<CanonicalValueType>,
        ));
        let size = __Cr_get_T_610_8d36b::<i32, i32>(&raw mut parts_2);
        let alignment = __Cr_get_T_610_04e97::<i32, i32>(&raw mut parts_2);
        // The stack is not freed immediately on return, so the pointer stays valid
        // until its use in the parent stack.
        let mut result_buffer =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_StackSlot_i32_i32_bool_e656b(
                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ))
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
            Signature::<CanonicalValueType>::returns((*this).sig_ as *const Signature<CanonicalValueType>),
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
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
            result_buffer,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Unreachable_1a77a(
            &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>))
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

    pub unsafe fn BuildCapiCallWrapper(this: *mut Self) {
        Assembler_3cdf::Bind(
            WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>),
            Assembler_3cdf::NewBlock(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            SourceLocation::CurrentIfDebug(),
        );
        rt::local!(incoming_params, SmallVector_OpIndex_8);
        SmallVector_OpIndex_8::ctor::<{ base_kInlineSize_ff5f3 }>(incoming_params);
        let _incoming_params = rt::guard(incoming_params);
        // Instance.
        SmallVector_OpIndex_8::push_back(incoming_params, AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_49a17(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, 0, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        // Wasm parameters.
        let mut i: i32 = 0;
        while i < Signature::<CanonicalValueType>::parameter_count((*this).sig_ as *const Signature<CanonicalValueType>)
            as i32
        {
            SmallVector_OpIndex_8::push_back(incoming_params, AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_49a17(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, i.wrapping_add(1), WasmGraphBuilderBase::<Assembler_3cdf>::RepresentationFor(this as *mut WasmGraphBuilderBase<Assembler_3cdf>, Signature::<CanonicalValueType>::GetParam((*this).sig_ as *const Signature<CanonicalValueType>, i as usize).base), std::ptr::null::<i8>()));
            i = i.wrapping_add(1);
        }
        // Store arguments on our stack, then align the stack for calling to C.
        let mut param_bytes: i32 = 0;
        let range_1 = Signature::<CanonicalValueType>::parameters((*this).sig_ as *const Signature<CanonicalValueType>);
        for type_ in rt::values(range_1.begin(), range_1.end()) {
            param_bytes = param_bytes.wrapping_add(type_.base.value_kind_full_size());
        }
        let mut return_bytes: i32 = 0;
        let range_2 = Signature::<CanonicalValueType>::returns((*this).sig_ as *const Signature<CanonicalValueType>);
        for type_ in rt::values(range_2.begin(), range_2.end()) {
            return_bytes = return_bytes.wrapping_add(type_.base.value_kind_full_size());
        }
        let stack_slot_bytes = param_bytes.max(return_bytes);
        let values = (if stack_slot_bytes == 0 {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_IntPtrConstant_isize_8b101(
                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ))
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
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_StackSlot_i32_i32_bool_e656b(
                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ))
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
        {
            let mut i: usize = 0;
            while i < Signature::<CanonicalValueType>::parameter_count(
                (*this).sig_ as *const Signature<CanonicalValueType>,
            ) {
                let type_ =
                    Signature::<CanonicalValueType>::GetParam((*this).sig_ as *const Signature<CanonicalValueType>, i);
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
        }
        let function_node =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadTaggedField_V_Object_i32_3274_5404f::<
                Object,
            >(
                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
                V::<Object>::new_OpIndex(*SmallVector_OpIndex_8::op_index(incoming_params, 0)),
                offset_of!(WasmImportData, callable_) as i32,
            );
        let shared = V::<HeapObject>::new_T::<SharedFunctionInfo>(
            Self::turboshaft_LoadSharedFunctionInfo_V_Object_cf690(this, function_node),
        );
        let function_data = V::<WasmFunctionData>::Cast_T::<Object>(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadTrustedPointer_V_HeapObject_Kind_TrustedPointerTagRange_i32_3af3d(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, shared, LoadOp_Kind::TaggedBase(), TagRange::new(kWasmCapiFunctionDataTrustedPointerTag), offset_of!(SharedFunctionInfo, trusted_function_data_) as i32));
        let host_data_foreign =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadTaggedField_V_Object_i32_3274_5404f::<
                Object,
            >(
                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
                V::<Object>::new_T::<WasmFunctionData>(function_data),
                offset_of!(WasmCapiFunctionData, embedder_data_) as i32,
            );
        let c_entry_fp = V::<WordWithBits<64>>::new_OpIndex(
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_IsolateField_IsolateFieldId_34d1b(
                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
                isolate_field_id::kCEntryFP,
            ),
        );
        let fp_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_FramePointer_71648(
            &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>))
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
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Store_OpIndex_OpIndex_Kind_MemoryRepresentation_Write_a0e1b(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, c_entry_fp.base, fp_value, LoadOp_Kind::RawAligned(), MemoryRepresentation::UintPtr(), kNoWriteBarrier, 0, false, kTrustedPointerNullTag);
        let call_target = Self::BuildLoadCallTargetFromExportedFunctionData(this, function_data);
        // Parameters: Address host_data_foreign, Address arguments.
        let mut host_sig = rt::room!(FixedSizeSignature_MachineType_1_2);
        {
            let mut t_1 = rt::room!(FixedSizeSignature_MachineType_1);
            internal_FixedSizeSignature_bf14f::<MachineType>::Returns_MachineType(&raw mut t_1, MachineType::Pointer());
            FixedSizeSignature_MachineType_1::Params_MachineType_MachineType(
                &raw mut host_sig,
                &raw mut t_1,
                MachineType::AnyTagged(),
                MachineType::Pointer(),
            );
        }
        let return_value =
            WasmGraphBuilderBase::<Assembler_3cdf>::wasm_CallC_MachineSignature_ptr_OpIndex_initializer_list_O_dcd9c(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                &raw mut host_sig as *const Signature<MachineType>,
                call_target.base,
                initializer_list::<OpIndex> {
                    __begin_: &[host_data_foreign.base, values] as *const [OpIndex; 2] as *const OpIndex,
                    __size_: 2,
                },
            );
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_79b1>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_aa923(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_3735f(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_WordPtrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_f807b(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(return_value), ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_IntPtrConstant_isize_8b101(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, 0))), branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let interface_descriptor = WasmRethrowExplicitContextDescriptor::new();
                    let call_descriptor = Linkage::GetStubCallDescriptor(Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)), &raw const interface_descriptor.base.base, StaticCallInterfaceDescriptor::<WasmRethrowExplicitContextDescriptor>::internal_GetStackParameterCount_aa171::<{ WasmRethrowExplicitContextDescriptor::kParameterCount }, { WasmRethrowExplicitContextDescriptor::kMaxRegisterParams }>(), Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags), Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties), stub_call_mode::kCallBuiltinPointer);
                    let ts_call_descriptor = TSCallDescriptor::Create(
                        call_descriptor,
                        StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true),
                        StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
                        Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                            this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                        )),
                        std::ptr::null::<JSWasmCallParameters>(),
                    );
                    let rethrow_call_target = Self::turboshaft_GetTargetForBuiltinCall_Builtin_04042(
                        this,
                        builtin::WasmRethrowExplicitContext,
                    )
                    .base;
                    let context = V::<Context>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_ddcd4(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, *SmallVector_OpIndex_8::op_index(incoming_params, 0), LoadOp_Kind::TaggedBase(), MemoryRepresentation::TaggedPointer(), offset_of!(WasmImportData, native_context_) as i32));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Call_V_CallTarget_initializer_list_OpIndex_TSCallDes_b33b7::<UntaggedUnion<Any, None_>>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<CallTarget>::new_OpIndex(rethrow_call_target), initializer_list::<OpIndex> { __begin_: &[return_value, context.base] as *const [OpIndex; 2] as *const OpIndex, __size_: 2 }, ts_call_descriptor, OpEffects::new().CanCallAnything());
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Unreachable_1a77a(
                        &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                            this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                        ))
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
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_cd3db(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        let return_count =
            Signature::<CanonicalValueType>::return_count((*this).sig_ as *const Signature<CanonicalValueType>);
        if return_count == 0 {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Return_OpIndex_518fb(
                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Word32Constant_i32_13a2b(
                    &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                        this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                    ))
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
            rt::local!(returns, SmallVector_OpIndex_8);
            SmallVector_OpIndex_8::ctor_usize_allocator_OpIndex_ref::<{ base_kInlineSize_ff5f3 }>(
                returns,
                return_count,
                rt::zeroed!(allocator<OpIndex>),
            );
            let _returns = rt::guard(returns);
            offset = 0;
            for i in 0..return_count {
                let type_ =
                    Signature::<CanonicalValueType>::GetReturn((*this).sig_ as *const Signature<CanonicalValueType>, i);
                let val = Self::SafeLoad(this, values, offset, type_);
                *SmallVector_OpIndex_8::op_index(returns, i) = val;
                offset = offset.wrapping_add(type_.base.value_kind_full_size());
            }
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Return_V_Word32_Vector_const_OpIndex_63365(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Word32Constant_i32_13a2b(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, 0), base_VectorOf_T_256_5c07f::<OpIndex, 8, 32>(returns).to_Vector_const_OpIndex_OpIndex());
        }
    }

    pub unsafe fn BuildCWasmEntryWrapper(this: *mut Self) {
        Assembler_3cdf::Bind(
            WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>),
            Assembler_3cdf::NewBlock(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            SourceLocation::CurrentIfDebug(),
        );
        let code_entry = V::<WordWithBits<32>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_49a17(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, kCodeEntry as i32, RegisterRepresentation::Word32(), std::ptr::null::<i8>()));
        let object_ref = V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_49a17(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, kObjectRef as i32, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        let arg_buffer = V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_49a17(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, kArgumentsBuffer as i32, RegisterRepresentation::WordPtr(), std::ptr::null::<i8>()));
        let c_entry_fp = V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_49a17(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, kCEntryFp as i32, RegisterRepresentation::WordPtr(), std::ptr::null::<i8>()));
        let fp_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_FramePointer_71648(
            &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Store_OpIndex_OpIndex_Kind_MemoryRepresentation_Write_a0e1b(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, fp_value.base, c_entry_fp.base, LoadOp_Kind::RawAligned(), MemoryRepresentation::UintPtr(), kNoWriteBarrier, TypedFrameConstants::kFirstPushedFrameValueOffset, false, kTrustedPointerNullTag);
        let wasm_arg_count =
            Signature::<CanonicalValueType>::parameter_count((*this).sig_ as *const Signature<CanonicalValueType>);
        rt::local!(args, SmallVector_OpIndex_16);
        SmallVector_OpIndex_16::ctor_usize_allocator_OpIndex_ref::<{ base_kInlineSize_d7631 }>(
            args,
            wasm_arg_count.wrapping_add(1),
            rt::zeroed!(allocator<OpIndex>),
        );
        let _args = rt::guard(args); // +1 for instance.
        let mut pos: usize = 0;
        let instance_data = V::<WasmTrustedInstanceData>::Cast_T::<Object>(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadTrustedPointer_V_HeapObject_Kind_TrustedPointerTagRange_i32_3af3d(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<HeapObject>::Cast_T::<Object>(object_ref), LoadOp_Kind::TaggedBase().Immutable(), TagRange::new(kWasmTrustedInstanceDataTrustedPointerTag), offset_of!(WasmInstanceObject, trusted_data_) as i32));
        *SmallVector_OpIndex_16::op_index(args, pos) = instance_data.base;
        pos = pos.wrapping_add(1);
        let mut offset: i32 = 0;
        let range_1 = Signature::<CanonicalValueType>::parameters((*this).sig_ as *const Signature<CanonicalValueType>);
        for type_ in rt::values(range_1.begin(), range_1.end()) {
            *SmallVector_OpIndex_16::op_index(args, pos) = Self::SafeLoad(this, arg_buffer.base, offset, type_);
            pos = pos.wrapping_add(1);
            offset = offset.wrapping_add(type_.base.value_kind_full_size());
        }
        let descriptor = TSCallDescriptor::Create(
            GetWasmCallDescriptor_CanonicalValueType(
                Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                )),
                (*this).sig_ as *const Signature<CanonicalValueType>,
                kWasmIndirectFunction,
                false,
            ),
            StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true),
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let catch_block = Assembler_3cdf::NewBlock(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
            this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
        ));
        let call: OpIndex = {
            let _scope = rt::scoped(CatchScopeImpl::<Assembler_3cdf>::new(
                WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>),
                catch_block,
            ));
            let frame_state = OptionalV::<LazyFrameState>::Nullopt();
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Call_V_CallTarget_OptionalV_LazyFrameState_Vector_co_a8e79::<UntaggedUnion<Any, None_>>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<CallTarget>::new_T::<WordWithBits<32>>(code_entry), frame_state, base_VectorOf_T_256_5c07f::<OpIndex, 16, 64>(args).to_Vector_const_OpIndex_OpIndex(), descriptor, OpEffects::new().CanCallAnything()).base
        };
        // Handle success: store the return value(s).
        let return_count =
            Signature::<CanonicalValueType>::return_count((*this).sig_ as *const Signature<CanonicalValueType>);
        if return_count == 1 {
            Self::SafeStore(
                this,
                0,
                Signature::<CanonicalValueType>::GetReturn((*this).sig_ as *const Signature<CanonicalValueType>, 0),
                arg_buffer.base,
                call,
            );
        } else if return_count > 1 {
            offset = 0;
            for i in 0..return_count {
                let type_ =
                    Signature::<CanonicalValueType>::GetReturn((*this).sig_ as *const Signature<CanonicalValueType>, i);
                let val = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_2cdea(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<Any>::new_OpIndex(call), i as u16, WasmGraphBuilderBase::<Assembler_3cdf>::RepresentationFor(this as *mut WasmGraphBuilderBase<Assembler_3cdf>, type_.base)).base;
                Self::SafeStore(this, offset, type_, arg_buffer.base, val);
                offset = offset.wrapping_add(type_.base.value_kind_full_size());
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Return_OpIndex_518fb(
            &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_IntPtrConstant_isize_8b101(
                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ))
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
            WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>),
            catch_block,
            SourceLocation::CurrentIfDebug(),
        );
        let exception = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_CatchBlockBegin_ec213(
            &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Return_OpIndex_518fb(
            &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>))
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

    pub unsafe fn BuildJSFastApiCallWrapper(this: *mut Self, callable: DirectHandle<JSReceiver>) {
        Assembler_3cdf::Bind(
            WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>),
            Assembler_3cdf::NewBlock(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            SourceLocation::CurrentIfDebug(),
        );
        let import_data = V::<WasmImportData>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_49a17(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, 0, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
        rt::local!(wasm_params, SmallVector_OpIndex_16);
        SmallVector_OpIndex_16::ctor::<{ base_kInlineSize_d7631 }>(wasm_params);
        let _wasm_params = rt::guard(wasm_params);
        {
            let mut i: usize = 0;
            while i < Signature::<CanonicalValueType>::parameter_count(
                (*this).sig_ as *const Signature<CanonicalValueType>,
            ) {
                SmallVector_OpIndex_16::push_back(wasm_params, AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_49a17(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, i.wrapping_add(1) as i32, WasmGraphBuilderBase::<Assembler_3cdf>::RepresentationFor(this as *mut WasmGraphBuilderBase<Assembler_3cdf>, Signature::<CanonicalValueType>::GetParam((*this).sig_ as *const Signature<CanonicalValueType>, i).base), std::ptr::null::<i8>()));
                i = i.wrapping_add(1);
            }
        }
        let native_context =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadTaggedField_V_Object_i32_3274_5404f::<
                NativeContext,
            >(
                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
                V::<Object>::new_T::<WasmImportData>(import_data),
                offset_of!(WasmImportData, native_context_) as i32,
            );
        let context_address = V::<WordWithBits<64>>::new_OpIndex(
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_IsolateField_IsolateFieldId_34d1b(
                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
                isolate_field_id::kContext,
            ),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_4614a(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, context_address.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_BitcastHeapObjectToWordPtr_V_HeapObject_6aac5(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<HeapObject>::new_T::<NativeContext>(native_context)).base, MemoryRepresentation::UintPtr(), 0);
        let callable_node =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadTaggedField_V_Object_i32_3274_5404f::<
                JSReceiver,
            >(
                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
                V::<Object>::new_T::<WasmImportData>(import_data),
                offset_of!(WasmImportData, callable_) as i32,
            );
        let target: internal_Tagged_c3d49<JSFunction, Tagged_HeapObject>;
        let target_node: V<JSFunction>;
        let receiver_node: V<Object>;
        if IsJSBoundFunction_Tagged_HeapObject(callable.internal_op_deref_const_6bcd5().base) {
            {
                target = internal_Cast_T_SourceLocation_520_31341::<JSCallable, JSFunction>(
                    JSBoundFunction::bound_target_function(
                        internal_Cast_T_SourceLocation_520_cef79::<JSReceiver, JSBoundFunction>(
                            callable,
                            SourceLocation::CurrentIfDebug(),
                        )
                        .op_arrow()
                        .internal_op_arrow_const_e867b()
                        .op_arrow(),
                    ),
                    SourceLocation::CurrentIfDebug(),
                );
            }
            {
                target_node = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadTaggedField_V_Object_i32_3274_5404f::<JSFunction>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<Object>::new_T::<JSReceiver>(callable_node), offset_of!(JSBoundFunction, bound_target_function_) as i32);
            }
            receiver_node = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadTaggedField_V_Object_i32_3274_5404f::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<Object>::new_T::<JSReceiver>(callable_node), offset_of!(JSBoundFunction, bound_this_) as i32);
        } else {
            target = internal_Cast_T_SourceLocation_520_d1ea1::<JSReceiver, JSFunction>(
                callable.internal_op_deref_const_6bcd5(),
                SourceLocation::CurrentIfDebug(),
            );
            target_node = V::<JSFunction>::Cast_T::<JSReceiver>(callable_node);
            receiver_node = V::<Object>::new_T::<Undefined>(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadRoot_5128_aa99b::<Undefined, 0>(
                    &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                        this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                    ))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ),
            );
        }
        let shared = JSFunction::shared(target.op_arrow());
        let api_func_data = SharedFunctionInfo::api_func_data(shared.op_arrow());
        // !!! Warning !!! This relies on the preceding logic to validate that this
        // overload matches the expected signature, which is generally unsafe in the
        // sandbox attacker model.
        {
            rt::check!(
                (*v8_flags.p()).wasm_unsafe_fast_api_wrapper.to_bool(),
                V8_Fatal,
                c"v8_flags.wasm_unsafe_fast_api_wrapper"
            );
        }
        let c_function = FunctionTemplateInfo::GetCFunction(api_func_data.op_arrow(), 0);
        let shared_function_info =
            Self::turboshaft_LoadSharedFunctionInfo_V_Object_cf690(this, V::<Object>::new_T::<JSFunction>(target_node));
        let function_template_info =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadTaggedField_V_Object_i32_3274_5404f::<
                FunctionTemplateInfo,
            >(
                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
                V::<Object>::new_T::<SharedFunctionInfo>(shared_function_info),
                offset_of!(SharedFunctionInfo, untrusted_function_data_) as i32,
            );
        let api_data_argument =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadTaggedField_V_Object_i32_3274_5404f::<
                Object,
            >(
                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
                V::<Object>::new_T::<FunctionTemplateInfo>(function_template_info),
                offset_of!(FunctionTemplateInfo, callback_data_) as i32,
            );
        let call_function = FastApiCallFunction { address: c_function.address, signature: c_function.signature };
        let mut parts = WasmGraphBuilderBase::<Assembler_3cdf>::wasm_BuildSwitchToTheCentralStackIfNeeded_878eb(
            this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
        );
        let old_sp = __Cr_get_T_610_8d36b::<V<WordWithBits<64>>, V<WordWithBits<64>>>(&raw mut parts);
        let old_limit = __Cr_get_T_610_04e97::<V<WordWithBits<64>>, V<WordWithBits<64>>>(&raw mut parts);
        rt::local!(args, SmallVector_OpIndex_16);
        SmallVector_OpIndex_16::ctor::<{ base_kInlineSize_d7631 }>(args);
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
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
        );
        // It doesn't really matter what we put into {out_reps}, because we have the
        // FastApiCallLoweringReducer in the assembler stack, and it lowers the node
        // on the fly while ignoring the {out_reps} parameter.
        rt::local!(out_reps, SmallVector_RegisterRepresentation_2);
        SmallVector_RegisterRepresentation_2::ctor::<{ base_kInlineSize_be768 }>(out_reps);
        let _out_reps = rt::guard(out_reps);
        SmallVector_RegisterRepresentation_2::push_back(out_reps, RegisterRepresentation::Word32());
        let return_type = *CFunctionInfo::ReturnInfo(c_function.signature);
        SmallVector_RegisterRepresentation_2::push_back(
            out_reps,
            RegisterRepresentation::FromCTypeInfo(return_type, (*(*params).c_signature()).GetInt64Representation()),
        );
        let fast_call_result = V::<Tuple_Word32_Any>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_FastApiCall_V_LazyFrameState_V_Object_V_Context_Vector_cons_11e29(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<LazyFrameState>::new_OpIndex(OpIndex::Invalid()), api_data_argument, V::<Context>::new_T::<NativeContext>(native_context), base_VectorOf_T_256_5c07f::<OpIndex, 16, 64>(args).to_Vector_const_OpIndex_OpIndex(), params, base_VectorOf_T_256_5c07f::<RegisterRepresentation, 2, 2>(out_reps).to_Vector_const_RegisterRepresentation_RegisterRepresentation()));
        // Projection<0> indicates parameter conversion errors. For Wasm, we only
        // choose to use Fast API Calls when parameter conversion cannot fail, so
        // we don't need to check for that here.
        if FlagValues::debug_code.to_bool() {
            let success = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Projection_T_4349_c9005::<
                32,
                Any,
                0,
            >(
                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ))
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
            let kFailure = FastApiCallOp::kFailureValue;
            {
                let mut state =
                    rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_79b1>>);
                let mut iteration: i32 = 0;
                let mut bound = false as i32;
                while iteration < 3 {
                    if iteration == 2 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_aa923(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                    } else if iteration == 0
                        && {
                            bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_958d3(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ac3e0(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(success), ConstOrV_Word32_u32::new(kFailure)), branch_hint::kFalse), &raw mut state) as i32;
                            bound
                        } != 0
                    {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Unreachable_1a77a(
                            &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                            ))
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
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_cd3db(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                    }
                    bound = false as i32;
                    iteration = iteration.wrapping_add(1);
                }
            }
        }
        let value = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Projection_1_Word32_Any_V_Tuple_Word32_Any_RegisterRepresentation_4358_8632d(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, fast_call_result, *SmallVector_RegisterRepresentation_2::back(out_reps)).base;
        WasmGraphBuilderBase::<Assembler_3cdf>::wasm_BuildSwitchBackFromCentralStack_V_Word64_V_Word64_dff19(
            this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            *old_sp,
            *old_limit,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Return_OpIndex_518fb(
            &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>))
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

    #[inline]
    pub unsafe fn turboshaft_GetTargetForBuiltinCall_Builtin_04042(
        this: *mut Self,
        builtin: Builtin,
    ) -> V<WordWithBits<64>> {
        WasmGraphBuilderBase::<Assembler_3cdf>::wasm_GetTargetForBuiltinCall_Builtin_StubCallMode_935a0(
            this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            builtin,
            stub_call_mode::kCallBuiltinPointer,
        )
    }

    #[inline]
    pub unsafe fn CallBuiltin_ec62(
        this: *mut Self,
        name: Builtin,
        properties: Flags<u8, u8>,
        args: OpIndex,
        args_4: V<Smi>,
        args_5: V<Context>,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            &IterableToFixedArrayForWasmDescriptor::new() as *const IterableToFixedArrayForWasmDescriptor
                as *const CallInterfaceDescriptor,
            0,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(properties, Operator::kNoThrow).base_to_u8_const_a53a3() != 0 {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::turboshaft_GetTargetForBuiltinCall_Builtin_04042(this, name);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Call_V_CallTarget_initializer_list_OpIndex_TSCallDes_b33b7::<UntaggedUnion<Any, None_>>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<CallTarget>::new_T::<WordWithBits<64>>(call_target), initializer_list::<OpIndex> { __begin_: &[args, args_4.base, args_5.base] as *const [OpIndex; 3] as *const OpIndex, __size_: 3 }, ts_call_descriptor, OpEffects::new().CanCallAnything()).base
    }

    #[inline]
    pub unsafe fn CallBuiltin_8f04(
        this: *mut Self,
        name: Builtin,
        properties: Flags<u8, u8>,
        args: V_Number,
        args_4: V<Object>,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            &WasmAllocateJSArrayDescriptor::new() as *const WasmAllocateJSArrayDescriptor
                as *const CallInterfaceDescriptor,
            0,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(properties, Operator::kNoThrow).base_to_u8_const_a53a3() != 0 {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::turboshaft_GetTargetForBuiltinCall_Builtin_04042(this, name);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Call_V_CallTarget_initializer_list_OpIndex_TSCallDes_b33b7::<UntaggedUnion<Any, None_>>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<CallTarget>::new_T::<WordWithBits<64>>(call_target), initializer_list::<OpIndex> { __begin_: &[args.base, args_4.base] as *const [OpIndex; 2] as *const OpIndex, __size_: 2 }, ts_call_descriptor, OpEffects::new().CanCallAnything()).base
    }

    #[inline]
    pub unsafe fn CallBuiltin_WasmFXReturnDescriptor_OpIndex(
        this: *mut Self,
        name: Builtin,
        properties: Flags<u8, u8>,
        args: OpIndex,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            &WasmFXReturnDescriptor::new() as *const WasmFXReturnDescriptor as *const CallInterfaceDescriptor,
            0,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(properties, Operator::kNoThrow).base_to_u8_const_a53a3() != 0 {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::turboshaft_GetTargetForBuiltinCall_Builtin_04042(this, name);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Call_V_CallTarget_initializer_list_OpIndex_TSCallDes_b33b7::<UntaggedUnion<Any, None_>>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<CallTarget>::new_T::<WordWithBits<64>>(call_target), initializer_list::<OpIndex> { __begin_: &[args] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 }, ts_call_descriptor, OpEffects::new().CanCallAnything()).base
    }

    #[inline]
    pub unsafe fn CallBuiltin_3c16(
        this: *mut Self,
        name: Builtin,
        properties: Flags<u8, u8>,
        args: OpIndex,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            &WasmFloat32ToNumberDescriptor::new() as *const WasmFloat32ToNumberDescriptor
                as *const CallInterfaceDescriptor,
            0,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(properties, Operator::kNoThrow).base_to_u8_const_a53a3() != 0 {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::turboshaft_GetTargetForBuiltinCall_Builtin_04042(this, name);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Call_V_CallTarget_initializer_list_OpIndex_TSCallDes_b33b7::<UntaggedUnion<Any, None_>>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<CallTarget>::new_T::<WordWithBits<64>>(call_target), initializer_list::<OpIndex> { __begin_: &[args] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 }, ts_call_descriptor, OpEffects::new().CanCallAnything()).base
    }

    #[inline]
    pub unsafe fn CallBuiltin_2a86(
        this: *mut Self,
        name: Builtin,
        properties: Flags<u8, u8>,
        args: OpIndex,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            &WasmFloat64ToTaggedDescriptor::new() as *const WasmFloat64ToTaggedDescriptor
                as *const CallInterfaceDescriptor,
            0,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(properties, Operator::kNoThrow).base_to_u8_const_a53a3() != 0 {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::turboshaft_GetTargetForBuiltinCall_Builtin_04042(this, name);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Call_V_CallTarget_initializer_list_OpIndex_TSCallDes_b33b7::<UntaggedUnion<Any, None_>>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<CallTarget>::new_T::<WordWithBits<64>>(call_target), initializer_list::<OpIndex> { __begin_: &[args] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 }, ts_call_descriptor, OpEffects::new().CanCallAnything()).base
    }

    #[inline]
    pub unsafe fn CallBuiltin_87bd(
        this: *mut Self,
        name: Builtin,
        properties: Flags<u8, u8>,
        args: V<WordWithBits<32>>,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            &WasmInt32ToHeapNumberDescriptor::new() as *const WasmInt32ToHeapNumberDescriptor
                as *const CallInterfaceDescriptor,
            0,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(properties, Operator::kNoThrow).base_to_u8_const_a53a3() != 0 {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::turboshaft_GetTargetForBuiltinCall_Builtin_04042(this, name);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Call_V_CallTarget_initializer_list_OpIndex_TSCallDes_b33b7::<UntaggedUnion<Any, None_>>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<CallTarget>::new_T::<WordWithBits<64>>(call_target), initializer_list::<OpIndex> { __begin_: &[args.base] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 }, ts_call_descriptor, OpEffects::new().CanCallAnything()).base
    }

    #[inline]
    pub unsafe fn CallBuiltin_1886(
        this: *mut Self,
        name: Builtin,
        properties: Flags<u8, u8>,
        args: V<WasmInternalFunction>,
        args_4: V<Context>,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            &WasmInternalFunctionCreateExternalDescriptor::new() as *const WasmInternalFunctionCreateExternalDescriptor
                as *const CallInterfaceDescriptor,
            0,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(properties, Operator::kNoThrow).base_to_u8_const_a53a3() != 0 {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::turboshaft_GetTargetForBuiltinCall_Builtin_04042(this, name);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Call_V_CallTarget_initializer_list_OpIndex_TSCallDes_b33b7::<UntaggedUnion<Any, None_>>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<CallTarget>::new_T::<WordWithBits<64>>(call_target), initializer_list::<OpIndex> { __begin_: &[args.base, args_4.base] as *const [OpIndex; 2] as *const OpIndex, __size_: 2 }, ts_call_descriptor, OpEffects::new().CanCallAnything()).base
    }

    #[inline]
    pub unsafe fn CallBuiltin_c720(
        this: *mut Self,
        name: Builtin,
        properties: Flags<u8, u8>,
        args: V<Object>,
        args_4: V<Context>,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            &WasmTaggedNonSmiToInt32Descriptor::new() as *const WasmTaggedNonSmiToInt32Descriptor
                as *const CallInterfaceDescriptor,
            0,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(properties, Operator::kNoThrow).base_to_u8_const_a53a3() != 0 {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::turboshaft_GetTargetForBuiltinCall_Builtin_04042(this, name);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Call_V_CallTarget_initializer_list_OpIndex_TSCallDes_b33b7::<UntaggedUnion<Any, None_>>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<CallTarget>::new_T::<WordWithBits<64>>(call_target), initializer_list::<OpIndex> { __begin_: &[args.base, args_4.base] as *const [OpIndex; 2] as *const OpIndex, __size_: 2 }, ts_call_descriptor, OpEffects::new().CanCallAnything()).base
    }

    #[inline]
    pub unsafe fn CallBuiltin_41ac(
        this: *mut Self,
        name: Builtin,
        properties: Flags<u8, u8>,
        args: V<Object>,
        args_4: V<Context>,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            &WasmTaggedToFloat64Descriptor::new() as *const WasmTaggedToFloat64Descriptor
                as *const CallInterfaceDescriptor,
            0,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(properties, Operator::kNoThrow).base_to_u8_const_a53a3() != 0 {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::turboshaft_GetTargetForBuiltinCall_Builtin_04042(this, name);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Call_V_CallTarget_initializer_list_OpIndex_TSCallDes_b33b7::<UntaggedUnion<Any, None_>>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<CallTarget>::new_T::<WordWithBits<64>>(call_target), initializer_list::<OpIndex> { __begin_: &[args.base, args_4.base] as *const [OpIndex; 2] as *const OpIndex, __size_: 2 }, ts_call_descriptor, OpEffects::new().CanCallAnything()).base
    }

    /// Generate a call to the AllocateJSArray builtin.
    #[inline]
    pub unsafe fn turboshaft_BuildCallAllocateJSArray_V_Number_V_Object_9127a(
        this: *mut Self,
        array_length: V_Number,
        context: V<Object>,
    ) -> V<JSArray> {
        // Since we don't check that args will fit in an array,
        // we make sure this is true based on statically known limits.
        V::<JSArray>::new_OpIndex(Self::CallBuiltin_8f04(
            this,
            builtin::WasmAllocateJSArray,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kEliminatable),
            array_length,
            context,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_HeapNumberToFloat64_V_HeapNumber_ce901(
        this: *mut Self,
        input: V<HeapNumber>,
    ) -> V<FloatWithBits<64>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_225cd::<
            FloatWithBits<64>,
        >(
            &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V::<Object>::new_T::<HeapNumber>(input),
            &AccessBuilder::ForHeapNumberValue(),
        )
    }

    /// Jumps to `done` with the Smi value equal to `input` if `input` is in i31
    /// range, otherwise falls through.
    #[inline]
    pub unsafe fn turboshaft_CanonicalizeHeapNumber_V_HeapNumber_Label_Object_ref_77a5f(
        this: *mut Self,
        input: V<HeapNumber>,
        done: *mut turboshaft_Label_6dde7<Object>,
    ) {
        rt::local!(not_i31, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_eae7(
            not_i31,
            WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _not_i31 = rt::guard(not_i31);
        // The heap number might be shared, but we already checked its map, so no
        // need to mark the Load as shared here.
        let float_value =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadHeapNumberValue_V_HeapNumber_3c494(
                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ))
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
        let int_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_TruncateFloat64ToInt32OverflowUndefined_ConstOrV_Float64_f64_1cfb7(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(float_value));
        let is_integral = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_e4a43(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(float_value), ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_0aa51(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(int_value))));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_048bf(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(is_integral, branch_hint::kNone), not_i31, rt::zeroed!(__Cr_tuple_ae173));
        // Check if value is -0.
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_79b1>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_aa923(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_958d3(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ac3e0(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(int_value), ConstOrV_Word32_u32::new(0)), branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let is_minus_zero = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_30e6d(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_ced1f(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(float_value))), ConstOrV_Word32_u32::new(0));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_4f269(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(is_minus_zero, branch_hint::kNone), not_i31, rt::zeroed!(__Cr_tuple_ae173));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_328b1::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<Smi>(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_TagSmi_ConstOrV_Word32_u32_f7617(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(int_value))));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_cd3db(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        // Check i31 range.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_048bf(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Int32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_8cd3e(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(kInt31MinValue as u32), ConstOrV_Word32_u32::new_Word32(int_value)), branch_hint::kNone), not_i31, rt::zeroed!(__Cr_tuple_ae173));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_048bf(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Int32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_8cd3e(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(int_value), ConstOrV_Word32_u32::new(kInt31MaxValue as u32)), branch_hint::kNone), not_i31, rt::zeroed!(__Cr_tuple_ae173));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_328b1::<
            Object,
        >(
            &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            done,
            &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<Smi>(AssemblerOpInterface::<
                ReducerBase<GraphEmitter_79b1>,
            >::turboshaft_TagSmi_ConstOrV_Word32_u32_f7617(
                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ))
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
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_252b1(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, not_i31, SourceLocation::CurrentIfDebug());
    }

    /// If the object is shared, jumps to `done` with `input`, otherwise falls back
    /// to `fallback`.
    #[inline]
    pub unsafe fn turboshaft_EnsureObjectSharedness_V_HeapObject_Label_Object_ref_Label_ref_1f7d4(
        this: *mut Self,
        input: V<HeapObject>,
        done: *mut turboshaft_Label_6dde7<Object>,
        fallback: *mut turboshaft_Label_12b82,
    ) {
        // Bail out for read-only objects.
        let lower32 = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_TruncateWordPtrToWord32_ConstOrV_Word64_usize_6bb6b(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_BitcastTaggedToWordPtr_V_Object_61c46(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<Object>::new_T::<HeapObject>(input))));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_66f61::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_82bc9(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(lower32), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Word32Constant_u32_3ab0d(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, kContiguousReadOnlyReservationSize as u32))), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<HeapObject>(input));
        // Bail out for already-shared objects.
        let flags = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadPageFlags_V_HeapObject_2a866(
            &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>))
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
        let page_flags = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_WordPtrBitwiseAnd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_c5320(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(flags), ConstOrV_Word64_usize::new(MemoryChunk::kInSharedHeap.to_usize()));
        // If it isn't shared yet, use the runtime function.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_4f269(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_WordPtrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_f807b(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(page_flags), ConstOrV_Word64_usize::new(0)), branch_hint::kFalse), fallback, rt::zeroed!(__Cr_tuple_ae173));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_328b1::<
            Object,
        >(
            &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            done,
            &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<HeapObject>(input),
        );
    }

    /// Checks that the object is shared or not according to `type`. If not, jumps
    /// to `type_error`. Assumes the object cannot be allocated in read-only space.
    #[inline]
    pub unsafe fn turboshaft_CheckWasmObjectSharedness_V_HeapObject_CanonicalValueType_Label_ref_c257c(
        this: *mut Self,
        input: V<HeapObject>,
        type_: CanonicalValueType,
        type_error: *mut turboshaft_Label_12b82,
    ) {
        if (*v8_flags.p()).wasm_shared.to_bool() {
            let flags =
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadPageFlags_V_HeapObject_2a866(
                    &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                        this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                    ))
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
            let page_flags = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_WordPtrBitwiseAnd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_c5320(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(flags), ConstOrV_Word64_usize::new(MemoryChunk::kInSharedHeap.to_usize()));
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&type_.base.is_shared()) {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_4f269(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_WordPtrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_f807b(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(page_flags), ConstOrV_Word64_usize::new(0)), branch_hint::kNone), type_error, rt::zeroed!(__Cr_tuple_ae173));
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_048bf(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_WordPtrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_f807b(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(page_flags), ConstOrV_Word64_usize::new(0)), branch_hint::kNone), type_error, rt::zeroed!(__Cr_tuple_ae173));
            }
            // Wasm GC objects (structs/arrays) are currently never allocated in
            // read-only space. Verify this invariant to guard against future changes
            // where constant Wasm objects might be placed in RO space.
            // TSA_DCHECK is only usable in isolate-dependent code.
            if !PipelineData::isolate(Assembler_3cdf::data(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )))
            .is_null()
            {}
        }
    }

    #[inline]
    pub unsafe fn turboshaft_UnwrapCustomMap_V_Object_65ac5(this: *mut Self, wrapper: V<Object>) -> V<WasmCustomMap> {
        let custom_map = V::<WasmCustomMap>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_ddcd4(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, wrapper.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedPointer(), offset_of!(WasmCustomMapWrapper, wrapped_) as i32));
        custom_map
    }

    /// {input} must already be non-i31.
    #[inline]
    pub unsafe fn turboshaft_BuildCheckIndexedStructOrArray_V_Object_CanonicalValueType_Label_Object_ref_La_83fb9(
        this: *mut Self,
        mut input: V<Object>,
        type_: CanonicalValueType,
        done: *mut turboshaft_Label_6dde7<Object>,
        type_error: *mut turboshaft_Label_12b82,
    ) {
        let type_canonicalizer = GetTypeCanonicalizer();
        let is_descriptor = (*v8_flags.p()).wasm_merged_descriptors.to_bool()
            && TypeCanonicalizer::is_descriptor(type_canonicalizer, type_.ref_index());
        if is_descriptor {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_048bf(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_HasInstanceType_V_Object_InstanceType_SharedFlag_ac8f3(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, input, instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)), branch_hint::kNone), type_error, rt::zeroed!(__Cr_tuple_ae173));
            input = V::<Object>::new_T::<WasmCustomMap>(Self::turboshaft_UnwrapCustomMap_V_Object_65ac5(this, input));
        }
        let object_map = Self::turboshaft_LoadMap_V_Object_2be84(this, input);
        // Fetch the canonical-types array from isolate roots.
        let canonical_rtts = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadRoot_5128_aa99b::<
            WeakFixedArray,
            1134,
        >(
            &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
        );
        let cached_map = V::<Object>::Cast_T::<Any>(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_225cd::<Any>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<Object>::new_T::<WeakFixedArray>(canonical_rtts), &AccessBuilder::ForWeakFixedArraySlot(type_.ref_index().base.index as i32)));
        let supertype_rtt = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_BitcastWordPtrToTagged_Map_ConstOrV_Word64_usize_2126_ae498(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_WordPtrBitwiseAnd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_c5320(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_BitcastTaggedToWordPtr_V_Object_61c46(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, cached_map)), ConstOrV_Word64_usize::new(!kWeakHeapObjectMask))));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_66f61::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_f91f2(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(object_map), V::<MaybeObject>::new_T::<Map>(supertype_rtt)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(input));
        if type_.base.is_exact() {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_eb6c0(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, type_error, rt::zeroed!(__Cr_tuple_ae173));
            return;
        }
        if !is_descriptor {
            let instance_type =
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadInstanceTypeField_V_Map_53918(
                    &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                        this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                    ))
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
                    expected_instance_type = instance_types::WASM_STRUCT_TYPE;
                }
                ref_type_kind::kArray => {
                    expected_instance_type = instance_types::WASM_ARRAY_TYPE;
                }
                ref_type_kind::kCont | ref_type_kind::kFunction | ref_type_kind::kOther => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_048bf(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ac3e0(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(expected_instance_type as u32)), branch_hint::kNone), type_error, rt::zeroed!(__Cr_tuple_ae173));
        }
        let rtt_depth = TypeCanonicalizer::GetSubtypingDepth_Slow(type_canonicalizer, type_.ref_index());
        let type_info = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadWasmTypeInfo_V_Map_f6bbb(
            &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>))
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
            let supertypes_length = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_UntagSmi_V_Smi_99e0e(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<Smi>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_ddcd4(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, type_info.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedSigned(), offset_of!(WasmTypeInfo, supertypes_length_) as i32)));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_048bf(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_82bc9(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(rtt_depth as u32), ConstOrV_Word32_u32::new_Word32(supertypes_length)), branch_hint::kNone), type_error, rt::zeroed!(__Cr_tuple_ae173));
        }
        let maybe_match = V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_ddcd4(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, type_info.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedPointer(), WasmTypeInfo::kSupertypesOffset.wrapping_add(kTaggedSize.wrapping_mul(rtt_depth as i32))));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_66f61::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_f91f2(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(maybe_match), V::<MaybeObject>::new_T::<Map>(supertype_rtt)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(input));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_eb6c0(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, type_error, rt::zeroed!(__Cr_tuple_ae173));
    }

    #[inline]
    pub unsafe fn turboshaft_BuildChangeTaggedToFloat32_V_Object_V_Context_OptionalV_EagerFrameState_c50bd(
        this: *mut Self,
        value: V<Object>,
        context: V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<FloatWithBits<32>> {
        let _cmp = CmpEQImpl_bool_bool((*this).is_inlining_into_js_, caller_frame_state.base.base.valid());
        rt::check!(_cmp, V8_Fatal, c"is_inlining_into_js_ == caller_frame_state.valid()");
        rt::local!(result, ScopedVar_Float32_23b4);
        ScopedVar_Float32_23b4::turboshaft_ctor_WasmWrapperTSGraphBuilder_f352_ptr_ConstOrV_Flo_50007(
            result,
            this,
            ConstOrV_Float32_f32::new_Float32(V::<FloatWithBits<32>>::Invalid()),
        );
        let _result = rt::guard(result);
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_79b1>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_aa923(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_958d3(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_IsSmi_V_Object_44d2b(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, value), branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // TODO(dlehmann,wasm-runtime): If `ChangeInt32ToFloat32(x)` is exactly
                    // equivalent to `TruncateFloat64ToFloat32(ChangeInt32ToFloat64(x))`, we
                    // could `TruncateFloat64ToFloat32(BuildChangeTaggedToFloat64(x))` and
                    // get rid of this separate function, but I am not 100% sure whether that
                    // is a valid optimization so we conservatively keep it.
                    Var_Float32_c488::turboshaft_op_assign_ConstOrV_Float32_f32_ff52f(result as *mut Var_Float32_c488, ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ChangeInt32ToFloat32_ConstOrV_Word32_u32_8e4f1(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_UntagSmi_V_Smi_99e0e(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<Object>(value))))));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_a8f8f(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // A a shared wasm object could flow here, but we don't need to mark it as
                    // shared for TSAN purposes, because we already did so when it flowed into
                    // JS.
                    let map = Self::turboshaft_LoadMap_V_Object_2be84(this, value);
                    // TODO(thibaudm): Handle map packing.
                    let is_heap_number = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_IsHeapNumberMap_V_Object_4f0a9(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<Object>::new_T::<Map>(map));
                    if caller_frame_state.base.base.valid() {
                        // When inlining JS-to-Wasm wrappers, eagerly deopt for values that
                        // are not Smi or HeapNumber to avoid calling conversion builtins
                        // that may throw (crbug.com/498709150).
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_8f2f7(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, is_heap_number, caller_frame_state.value(), deoptimize_reason::kNotANumber, &FeedbackSource::new());
                        Var_Float32_c488::turboshaft_op_assign_ConstOrV_Float32_f32_ff52f(result as *mut Var_Float32_c488, ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_TruncateFloat64ToFloat32_ConstOrV_Float64_f64_408a9(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(Self::turboshaft_HeapNumberToFloat64_V_HeapNumber_ce901(this, V::<HeapNumber>::Cast_T::<Object>(value))))));
                    } else {
                        {
                            let mut state = rt::room!(
                                AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_79b1>>
                            );
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_aa923(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_958d3(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(is_heap_number, branch_hint::kTrue), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    Var_Float32_c488::turboshaft_op_assign_ConstOrV_Float32_f32_ff52f(result as *mut Var_Float32_c488, ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_TruncateFloat64ToFloat32_ConstOrV_Float64_f64_408a9(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(Self::turboshaft_HeapNumberToFloat64_V_HeapNumber_ce901(this, V::<HeapNumber>::Cast_T::<Object>(value))))));
                                } else if iteration == 1
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_a8f8f(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    Var_Float32_c488::turboshaft_op_assign_ConstOrV_Float32_f32_ff52f(result as *mut Var_Float32_c488, ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_TruncateFloat64ToFloat32_ConstOrV_Float64_f64_408a9(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::CallBuiltin_41ac(this, builtin::WasmTaggedToFloat64, Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties), value, context)))));
                                }
                                if bound != 0 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_cd3db(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                    }
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_cd3db(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        Var_Float32_c488::turboshaft_to_V_Float32_Float32_const_1055_7eca4(result as *const Var_Float32_c488)
    }

    #[inline]
    pub unsafe fn turboshaft_BuildChangeTaggedToFloat64_V_Object_V_Context_OptionalV_EagerFrameState_342e5(
        this: *mut Self,
        value: V<Object>,
        context: V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<FloatWithBits<64>> {
        let _cmp = CmpEQImpl_bool_bool((*this).is_inlining_into_js_, caller_frame_state.base.base.valid());
        rt::check!(_cmp, V8_Fatal, c"is_inlining_into_js_ == caller_frame_state.valid()");
        rt::local!(result, ScopedVar_Float64_1dd7);
        ScopedVar_Float64_1dd7::turboshaft_ctor_WasmWrapperTSGraphBuilder_f352_ptr_ConstOrV_Flo_4a0a8(
            result,
            this,
            ConstOrV_Float64_f64::new_Float64(V::<FloatWithBits<64>>::Invalid()),
        );
        let _result = rt::guard(result);
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_79b1>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_aa923(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_958d3(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_IsSmi_V_Object_44d2b(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, value), branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var_Float64_d2c3::turboshaft_op_assign_ConstOrV_Float64_f64_b8ac7(result as *mut Var_Float64_d2c3, ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_0aa51(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_UntagSmi_V_Smi_99e0e(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<Object>(value))))));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_a8f8f(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // A a shared wasm object could flow here, but we don't need to mark it as
                    // shared for TSAN purposes, because we already did so when it flowed into
                    // JS.
                    let map = Self::turboshaft_LoadMap_V_Object_2be84(this, value);
                    // TODO(thibaudm): Handle map packing.
                    let is_heap_number = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_IsHeapNumberMap_V_Object_4f0a9(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<Object>::new_T::<Map>(map));
                    if caller_frame_state.base.base.valid() {
                        // When inlining JS-to-Wasm wrappers, eagerly deopt for values that
                        // are not Smi or HeapNumber to avoid calling conversion builtins
                        // that may throw (crbug.com/498709150).
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_8f2f7(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, is_heap_number, caller_frame_state.value(), deoptimize_reason::kNotANumber, &FeedbackSource::new());
                        Var_Float64_d2c3::turboshaft_op_assign_ConstOrV_Float64_f64_b8ac7(
                            result as *mut Var_Float64_d2c3,
                            ConstOrV_Float64_f64::new_Float64(Self::turboshaft_HeapNumberToFloat64_V_HeapNumber_ce901(
                                this,
                                V::<HeapNumber>::Cast_T::<Object>(value),
                            )),
                        );
                    } else {
                        {
                            let mut state = rt::room!(
                                AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_79b1>>
                            );
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_aa923(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_958d3(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(is_heap_number, branch_hint::kTrue), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    Var_Float64_d2c3::turboshaft_op_assign_ConstOrV_Float64_f64_b8ac7(
                                        result as *mut Var_Float64_d2c3,
                                        ConstOrV_Float64_f64::new_Float64(
                                            Self::turboshaft_HeapNumberToFloat64_V_HeapNumber_ce901(
                                                this,
                                                V::<HeapNumber>::Cast_T::<Object>(value),
                                            ),
                                        ),
                                    );
                                } else if iteration == 1
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_a8f8f(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    Var_Float64_d2c3::turboshaft_op_assign_ConstOrV_Float64_f64_b8ac7(
                                        result as *mut Var_Float64_d2c3,
                                        ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(
                                            Self::CallBuiltin_41ac(
                                                this,
                                                builtin::WasmTaggedToFloat64,
                                                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
                                                value,
                                                context,
                                            ),
                                        ),
                                    );
                                }
                                if bound != 0 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_cd3db(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                    }
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_cd3db(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        Var_Float64_d2c3::turboshaft_to_V_Float64_Float64_const_1055_0775b(result as *const Var_Float64_d2c3)
    }

    #[inline]
    pub unsafe fn turboshaft_BuildChangeTaggedToInt32_V_Object_V_Context_OptionalV_EagerFrameState_fe6b4(
        this: *mut Self,
        value: V<Object>,
        context: V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<WordWithBits<32>> {
        let _cmp = CmpEQImpl_bool_bool((*this).is_inlining_into_js_, caller_frame_state.base.base.valid());
        rt::check!(_cmp, V8_Fatal, c"is_inlining_into_js_ == caller_frame_state.valid()");
        if (*this).is_inlining_into_js_ {
            // When inlining into JS, emit a "high-level" JS conversion to allow
            // further optimizations. These are lowered in the MachineLoweringPhase
            // in the JS pipeline.
            // Also, this makes sure we eagerly deopt for values that are not Smi or
            // HeapNumber to avoid calling conversion builtins that may throw
            // (crbug.com/498709150).
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_TruncateJSPrimitiveToWord32OrDeopt_V_JSPrimitive_V_EagerFrameState_JSPrimitiveKind_01036(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<JSPrimitive>::Cast_T::<Object>(value), caller_frame_state.value(), convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumber, FeedbackSource::new());
        }
        // We expect most integers at runtime to be Smis, so it is important for
        // wrapper performance that Smi conversion be inlined.
        rt::local!(result, ScopedVar_Word32_e058);
        ScopedVar_Word32_e058::turboshaft_ctor_WasmWrapperTSGraphBuilder_f352_ptr_ConstOrV_Wor_443de(
            result,
            this,
            ConstOrV_Word32_u32::new_Word32(V::<WordWithBits<32>>::Invalid()),
        );
        let _result = rt::guard(result);
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_79b1>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_aa923(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_958d3(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_IsSmi_V_Object_44d2b(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, value), branch_hint::kTrue), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var_Word32_56bb::turboshaft_op_assign_ConstOrV_Word32_u32_8bb96(
                        result as *mut Var_Word32_56bb,
                        ConstOrV_Word32_u32::new_Word32(
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_UntagSmi_V_Smi_99e0e(
                                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                                ))
                                .base_SelectLoweringReducer_a2e4
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                                V::<Smi>::Cast_T::<Object>(value),
                            ),
                        ),
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_a8f8f(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var_Word32_56bb::turboshaft_op_assign_ConstOrV_Word32_u32_8bb96(
                        result as *mut Var_Word32_56bb,
                        ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::CallBuiltin_c720(
                            this,
                            builtin::WasmTaggedNonSmiToInt32,
                            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
                            value,
                            context,
                        )),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_cd3db(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        Var_Word32_56bb::turboshaft_to_V_Word32_Word32_const_1055_a7b8c(result as *const Var_Word32_56bb)
    }

    #[inline]
    pub unsafe fn turboshaft_BuildChangeBigIntToInt64_V_Object_V_Context_OptionalV_EagerFrameState_d38db(
        this: *mut Self,
        input: V<Object>,
        context: V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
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
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_8f2f7(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ObjectIsBigInt_V_Object_7796b(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, input), caller_frame_state.value(), deoptimize_reason::kNotABigInt, &FeedbackSource::new());
        }
        let target: OpIndex = if Is64() {
            Self::turboshaft_GetTargetForBuiltinCall_Builtin_04042(this, builtin::BigIntToI64).base
        } else {
            // On 32-bit platforms we already set the target to the
            // BigIntToI32Pair builtin here, so that we don't have to replace the
            // target in the int64-lowering.
            Self::turboshaft_GetTargetForBuiltinCall_Builtin_04042(this, builtin::BigIntToI32Pair).base
        };
        // When inlining (caller_frame_state valid), the eager deopt above
        // guarantees the input is a BigInt, so the builtin cannot throw.
        // No frame state or lazy deopt needed for the call.
        // When not inlining, no frame state is available either.
        let call_descriptor = Self::GetBigIntToI64CallDescriptor(this, /* needs_frame_state= */ false);
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            if caller_frame_state.base.base.valid() {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            },
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let mut call_args: [OpIndex; 2] = [input.base, context.base];
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Call_V_CallTarget_OptionalV_LazyFrameState_Vector_co_a8e79::<UntaggedUnion<Any, None_>>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<CallTarget>::new_OpIndex(target), OptionalV::<LazyFrameState>::new(), base_VectorOf_T_256_260ef::<OpIndex, 2>(&raw mut call_args).to_Vector_const_OpIndex_OpIndex(), ts_call_descriptor, OpEffects::new().CanCallAnything()).base
    }

    /// Converts a JS value to the appropriate Wasm value.
    /// If {caller_frame_state} is valid (i.e., when inlining JS-to-Wasm wrappers):
    /// - For i32/f32/f64: Eager deopt guard ensures the value is Smi or
    ///   HeapNumber, making the conversion trivially inlineable without calling
    ///   any builtin. (crbug.com/493307329)
    /// - For BigInt->i64: Eager deopt guard ensures the value is a BigInt,
    ///   preventing ToBigInt from running user JS (valueOf). Once the guard
    ///   passes, the BigIntToI64 builtin cannot throw (ToBigInt short-circuits
    ///   for BigInt inputs, and the conversion is modular truncation).
    ///   (crbug.com/498709150)
    #[inline]
    pub unsafe fn turboshaft_FromJS_V_Object_V_Context_CanonicalValueType_OptionalV_8a9fd(
        this: *mut Self,
        input: V<Object>,
        context: V<Context>,
        type_: CanonicalValueType,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> OptionalOpIndex {
        if type_.base.is_numeric() {
            match type_.base.numeric_kind() {
                numeric_kind::kI32 => {
                    return OptionalOpIndex::new_OpIndex(
                        Self::turboshaft_BuildChangeTaggedToInt32_V_Object_V_Context_OptionalV_EagerFrameState_fe6b4(
                            this,
                            input,
                            context,
                            caller_frame_state,
                        )
                        .base,
                    );
                }
                numeric_kind::kI64 => {
                    // i64 values can only come from BigInt.
                    return OptionalOpIndex::new_OpIndex(
                        Self::turboshaft_BuildChangeBigIntToInt64_V_Object_V_Context_OptionalV_EagerFrameState_d38db(
                            this,
                            input,
                            context,
                            caller_frame_state,
                        ),
                    );
                }
                numeric_kind::kF32 => {
                    return OptionalOpIndex::new_OpIndex(
                        Self::turboshaft_BuildChangeTaggedToFloat32_V_Object_V_Context_OptionalV_EagerFrameState_c50bd(
                            this,
                            input,
                            context,
                            caller_frame_state,
                        )
                        .base,
                    );
                }
                numeric_kind::kF64 => {
                    return OptionalOpIndex::new_OpIndex(
                        Self::turboshaft_BuildChangeTaggedToFloat64_V_Object_V_Context_OptionalV_EagerFrameState_342e5(
                            this,
                            input,
                            context,
                            caller_frame_state,
                        )
                        .base,
                    );
                }
                numeric_kind::kS128 | numeric_kind::kI8 | numeric_kind::kI16 | numeric_kind::kF16 => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
        }
        // When inlining JS-to-Wasm wrappers, CanInlineJSToWasmCall() only
        // allows nullable, non-shared externref, so none of the paths below
        // that call runtime functions (which can throw) are reachable.
        // If CanInlineJSToWasmCall() is ever extended to allow more reference
        // types, the throwing paths would need a frame state to support
        // lazy deopt on throw.
        if kWasmExternRef.base.op_eq_CanonicalValueType(type_) {
            return OptionalOpIndex::new_OpIndex(input.base);
        }
        let mut want_extern = false;
        let mut want_any = false;
        let mut want_eq = false;
        let mut want_i31 = false;
        let mut want_struct = false;
        let mut want_array = false;
        let mut want_string = false;
        let mut want_none = false;
        let mut want_func = false;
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
                    // If this is reached, then IsJSCompatibleSignature() is too
                    // permissive.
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
            *(&raw mut t_1 as *mut OpIndex).add(1) =
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_SmiConstant_Tagged_Smi_378bb(
                    &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                        this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                    ))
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
            let inputs = initializer_list::<OpIndex> { __begin_: &raw mut t_1 as *const OpIndex, __size_: 2 };
            return OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_WasmCallRuntime_Zone_ptr_FunctionId_initializer_list_const_OpIn_48381(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, Assembler_3cdf::phase_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)), Runtime::kWasmJSToWasmObject, inputs, context, StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)));
        }
        rt::local!(done, turboshaft_Label_6dde7<Object>);
        turboshaft_Label_6dde7::<Object>::ctor(
            done,
            WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        rt::local!(type_error, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_eae7(
            type_error,
            WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _type_error = rt::guard(type_error);
        rt::local!(runtime, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_eae7(
            runtime,
            WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _runtime = rt::guard(runtime);
        rt::local!(process_smi, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_eae7(
            process_smi,
            WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _process_smi = rt::guard(process_smi);
        rt::local!(process_heap_number, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_eae7(
            process_heap_number,
            WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _process_heap_number = rt::guard(process_heap_number);
        rt::local!(unwrap_custom_map, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_eae7(
            unwrap_custom_map,
            WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _unwrap_custom_map = rt::guard(unwrap_custom_map);
        rt::local!(check_sharedness, turboshaft_Label_6dde7<HeapObject>);
        turboshaft_Label_6dde7::<HeapObject>::ctor(
            check_sharedness,
            WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _check_sharedness = rt::guard(check_sharedness);
        // We could skip the Smi check when {want_none}, but that case is not
        // relevant for real-world performance.
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_79b1>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_aa923(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_958d3(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_IsSmi_V_Object_44d2b(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, input), branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    if want_extern {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_328b1::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(input));
                    } else if want_any || want_eq || want_i31 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_328b1::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(input));
                    } else {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_eb6c0(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, type_error, rt::zeroed!(__Cr_tuple_ae173));
                    }
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_cd3db(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        // For non-nullable target types, only perform explicit null checks if
        // they're not implicitly handled by the instance type check later.
        if type_.base.is_nullable() {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_66f61::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_f91f2(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(input), V::<MaybeObject>::new_T::<Null>(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadRoot_5128_aa99b::<Null, 2>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base))), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(if type_.base.use_wasm_null() { V::<Object>::new_T::<WasmNull>(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadRoot_5128_aa99b::<WasmNull, 204>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base)) } else { input }));
        } else if want_any || want_extern {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_4f269(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_f91f2(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(input), V::<MaybeObject>::new_T::<Null>(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadRoot_5128_aa99b::<Null, 2>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base))), branch_hint::kFalse), type_error, rt::zeroed!(__Cr_tuple_ae173));
        }
        if want_none {
            // Null values have already been handled, anything else fails.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_eb6c0(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, type_error, rt::zeroed!(__Cr_tuple_ae173));
        } else if want_extern {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_328b1::<
                HeapObject,
            >(
                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
                check_sharedness,
                &__Cr_tuple_39ed7::<V<HeapObject>>::__Cr_new_T_617_7c417(V::<HeapObject>::Cast_T::<Object>(input)),
            );
        } else if type_.base.has_index() {
            Self::turboshaft_BuildCheckIndexedStructOrArray_V_Object_CanonicalValueType_Label_Object_ref_La_83fb9(
                this, input, type_, done, type_error,
            );
        } else {
            let map = Self::turboshaft_LoadMap_V_Object_2be84(this, input);
            let instance_type =
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadInstanceTypeField_V_Map_53918(
                    &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                        this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                    ))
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
                let is_str = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_82bc9(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::FIRST_NONSTRING_TYPE as u32));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_66f61::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(is_str, branch_hint::kTrue), done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(input));
            }
            if want_struct || want_eq {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_66f61::<HeapObject>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ac3e0(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::WASM_STRUCT_TYPE as u32)), branch_hint::kNone), check_sharedness, &__Cr_tuple_39ed7::<V<HeapObject>>::__Cr_new_T_617_7c417(V::<HeapObject>::Cast_T::<Object>(input)));
            }
            if want_array || want_eq {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_66f61::<HeapObject>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ac3e0(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::WASM_ARRAY_TYPE as u32)), branch_hint::kNone), check_sharedness, &__Cr_tuple_39ed7::<V<HeapObject>>::__Cr_new_T_617_7c417(V::<HeapObject>::Cast_T::<Object>(input)));
            }
            if want_any || want_eq || want_i31 {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_4f269(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ac3e0(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::HEAP_NUMBER_TYPE as u32)), branch_hint::kNone), process_heap_number, rt::zeroed!(__Cr_tuple_ae173));
            }
            if (*v8_flags.p()).wasm_merged_descriptors.to_bool() && (want_any || want_eq || want_struct) {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_4f269(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ac3e0(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as u32)), branch_hint::kNone), unwrap_custom_map, rt::zeroed!(__Cr_tuple_ae173));
            }
            if want_any {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_328b1::<HeapObject>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, check_sharedness, &__Cr_tuple_39ed7::<V<HeapObject>>::__Cr_new_T_617_7c417(V::<HeapObject>::Cast_T::<Object>(input)));
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_eb6c0(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, type_error, rt::zeroed!(__Cr_tuple_ae173));
            }
        }
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_252b1(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, process_heap_number, SourceLocation::CurrentIfDebug());
        let is_bound_698 = __Cr_get_T_1102_891b9::<bool>(&raw mut parts);
        if *is_bound_698 {
            Self::turboshaft_CanonicalizeHeapNumber_V_HeapNumber_Label_Object_ref_77a5f(
                this,
                V::<HeapNumber>::Cast_T::<Object>(input),
                done,
            );
            if want_any {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_328b1::<HeapObject>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, check_sharedness, &__Cr_tuple_39ed7::<V<HeapObject>>::__Cr_new_T_617_7c417(V::<HeapObject>::Cast_T::<Object>(input)));
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_eb6c0(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, type_error, rt::zeroed!(__Cr_tuple_ae173));
            }
        }
        let mut parts_2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_252b1(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, unwrap_custom_map, SourceLocation::CurrentIfDebug());
        let is_bound_707 = __Cr_get_T_1102_891b9::<bool>(&raw mut parts_2);
        if *is_bound_707 {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_328b1::<
                HeapObject,
            >(
                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
                check_sharedness,
                &__Cr_tuple_39ed7::<V<HeapObject>>::__Cr_new_T_617_128eb::<WasmCustomMap>(
                    Self::turboshaft_UnwrapCustomMap_V_Object_65ac5(this, input),
                ),
            );
        }
        let mut parts_3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Bind_Label_HeapObject_Label_HeapObject_ref_SourceLocation_5684_1f1b9(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, check_sharedness, SourceLocation::CurrentIfDebug());
        let is_bound_711 = get_0_bool_V_HeapObject(&raw mut parts_3);
        let heap_obj = get_1_bool_V_HeapObject(&raw mut parts_3);
        if *is_bound_711 {
            if want_any || want_extern {
                if (*v8_flags.p()).wasm_shared.to_bool()
                    && *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&type_.base.is_shared())
                {
                    Self::turboshaft_EnsureObjectSharedness_V_HeapObject_Label_Object_ref_Label_ref_1f7d4(
                        this, *heap_obj, done, runtime,
                    );
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_328b1::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<HeapObject>(*heap_obj));
                }
            } else {
                Self::turboshaft_CheckWasmObjectSharedness_V_HeapObject_CanonicalValueType_Label_ref_c257c(
                    this, *heap_obj, type_, type_error,
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_328b1::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<HeapObject>(*heap_obj));
            }
        }
        let mut parts_4 = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_252b1(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, runtime, SourceLocation::CurrentIfDebug());
        let is_bound_724 = __Cr_get_T_1102_891b9::<bool>(&raw mut parts_4);
        if *is_bound_724 {
            let mut t_5 = rt::room!([OpIndex; 2]);
            *(&raw mut t_5 as *mut OpIndex) = input.base;
            *(&raw mut t_5 as *mut OpIndex).add(1) =
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_SmiConstant_Tagged_Smi_378bb(
                    &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                        this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                    ))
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
            let inputs = initializer_list::<OpIndex> { __begin_: &raw mut t_5 as *const OpIndex, __size_: 2 };
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_328b1::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Object>>::new_OpIndex_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_WasmCallRuntime_Zone_ptr_FunctionId_initializer_list_const_OpIn_48381(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, Assembler_3cdf::phase_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)), Runtime::kWasmJSToWasmObject, inputs, context, StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true))));
        }
        let mut parts_5 = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_252b1(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, type_error, SourceLocation::CurrentIfDebug());
        let is_bound_733 = __Cr_get_T_1102_891b9::<bool>(&raw mut parts_5);
        if *is_bound_733 {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_WasmCallRuntime_Zone_ptr_FunctionId_initializer_list_const_OpIn_48381(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, Assembler_3cdf::phase_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)), Runtime::kWasmThrowJSTypeError, initializer_list::<OpIndex>::new(), context, StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Unreachable_1a77a(
                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ))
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
        let mut parts_6 = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Bind_Label_Object_Label_Object_ref_SourceLocation_5684_fcaa1(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Object(&raw mut parts_6);
        OptionalOpIndex::new_OpIndex((*result).base)
    }

    #[inline]
    pub unsafe fn turboshaft_LoadMap_V_Object_2be84(this: *mut Self, object: V<Object>) -> V<Map> {
        // TODO(thibaudm): Handle map packing.
        let map_word =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadMapField_V_Object_SharedFlag_91f50(
                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
                object,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            );
        map_word
    }

    #[inline]
    pub unsafe fn AddArgumentNodes(
        this: *mut Self,
        args: base_Vector_02473<OpIndex>,
        mut pos: i32,
        wasm_params: *mut SmallVector_OpIndex_16,
        sig: *const CanonicalSig,
        context: V<Context>,
    ) -> i32 {
        // Convert wasm numbers to JS values.
        let mut i: usize = 0;
        while i < SmallVector_OpIndex_16::size(wasm_params) {
            *args.op_index(pos as usize) = Self::turboshaft_ToJS_OpIndex_CanonicalValueType_V_Context_55637(
                this,
                *SmallVector_OpIndex_16::op_index(wasm_params, i),
                Signature::<CanonicalValueType>::GetParam(sig as *const Signature<CanonicalValueType>, i),
                context,
            )
            .base;
            pos = pos.wrapping_add(1);
            i = i.wrapping_add(1);
        }
        pos
    }

    #[inline]
    pub unsafe fn turboshaft_LoadSharedFunctionInfo_V_Object_cf690(
        this: *mut Self,
        js_function: V<Object>,
    ) -> V<SharedFunctionInfo> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_225cd::<
            SharedFunctionInfo,
        >(
            &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>))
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
        callable_node: V<JSFunction>,
        callee_context: V<Context>,
        undefined_node: V<Undefined>,
    ) -> V<Object> {
        // Check function strict bit.
        let shared_function_info = Self::turboshaft_LoadSharedFunctionInfo_V_Object_cf690(
            this,
            V::<Object>::new_T::<JSFunction>(callable_node),
        );
        let flags = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_ddcd4(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, shared_function_info.base, LoadOp_Kind::TaggedBase(), MemoryRepresentation::Int32(), offset_of!(SharedFunctionInfo, flags_) as i32);
        let strict_check = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_d49af(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(flags), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Word32Constant_u32_3ab0d(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, BitField_bool_5_1::base_kMask_1b288 | BitField_bool_6_1::base_kMask_f0941))).base;
        // Load global receiver if sloppy else use undefined.
        rt::local!(strict_d, ScopedVar<Object, Assembler_3cdf>);
        ScopedVar::<Object, Assembler_3cdf>::ctor_WasmWrapperTSGraphBuilder_f352_ptr_V_Object(
            strict_d,
            this,
            V::<Object>::new_OpIndex(OpIndex::Invalid()),
        );
        let _strict_d = rt::guard(strict_d);
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_79b1>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_aa923(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_958d3(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new_OpIndex(strict_check, branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var::<Object, Assembler_3cdf>::turboshaft_op_assign_T_cd6c9(
                        strict_d as *mut Var<Object, Assembler_3cdf>,
                        V::<Object>::new_T::<Undefined>(undefined_node),
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_a8f8f(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let context_map =
                        Self::turboshaft_LoadMap_V_Object_2be84(this, V::<Object>::new_T::<Context>(callee_context));
                    let callee_native_context = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_225cd::<NativeContext>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<Object>::new_T::<Map>(context_map), &AccessBuilder::ForMapNativeContext());
                    Var::<Object, Assembler_3cdf>::turboshaft_op_assign_T_cd6c9(strict_d as *mut Var<Object, Assembler_3cdf>, AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_225cd::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<Object>::new_T::<NativeContext>(callee_native_context), &AccessBuilder::ForContextSlotKnownPointer(Context::GLOBAL_PROXY_INDEX as usize)));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_cd3db(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        Var::<Object, Assembler_3cdf>::turboshaft_to_V_Object_Object_const_1055_20185(
            strict_d as *const Var<Object, Assembler_3cdf>,
        )
    }

    #[inline]
    pub unsafe fn LoadContextFromJSFunction(this: *mut Self, js_function: V<JSFunction>) -> V<Context> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_225cd::<
            Context,
        >(
            &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            V::<Object>::new_T::<JSFunction>(js_function),
            &AccessBuilder::ForJSFunctionContext(),
        )
    }

    #[inline]
    pub unsafe fn BuildSuspend(
        this: *mut Self,
        value: V<Object>,
        import_data: V<Object>,
        suspender: V<Object>,
        old_sp: *mut V<WordWithBits<64>>,
        old_limit: V<WordWithBits<64>>,
    ) -> V<Object> {
        // If value is a promise, suspend to the js-to-wasm prompt, and resume later
        // with the promise's resolved value.
        rt::local!(result, ScopedVar<Object, Assembler_3cdf>);
        ScopedVar::<Object, Assembler_3cdf>::ctor_WasmWrapperTSGraphBuilder_f352_ptr_V_Object(result, this, value);
        let _result = rt::guard(result);
        rt::local!(old_sp_var, ScopedVar_Word64_6f5f);
        ScopedVar_Word64_6f5f::turboshaft_ctor_WasmWrapperTSGraphBuilder_f352_ptr_ConstOrV_Wor_c54cd(
            old_sp_var,
            this,
            ConstOrV_Word64_usize::new_Word64(*old_sp),
        );
        let _old_sp_var = rt::guard(old_sp_var);
        let native_context = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_ddcd4(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, import_data.base, LoadOp_Kind::TaggedBase(), MemoryRepresentation::TaggedPointer(), offset_of!(WasmImportData, native_context_) as i32);
        let promise_ctor = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadFixedArrayElement_V_FixedArray_i32_1044d(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<FixedArray>::new_OpIndex(native_context), Context::PROMISE_FUNCTION_INDEX as i32).base;
        let promise_resolve = WasmGraphBuilderBase::<Assembler_3cdf>::wasm_GetBuiltinPointerTarget_Builtin_36fa5(
            this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            builtin::PromiseResolve,
        );
        let resolve_call_desc = GetBuiltinCallDescriptor(
            builtin::PromiseResolve,
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
        );
        rt::local!(resolve_args, SmallVector_OpIndex_16);
        SmallVector_OpIndex_16::base_ctor_T_T_d881b::<{ base_kInlineSize_d7631 }>(
            resolve_args,
            initializer_list::<OpIndex> {
                __begin_: &[promise_ctor, value.base, native_context] as *const [OpIndex; 3] as *const OpIndex,
                __size_: 3,
            },
            rt::zeroed!(allocator<OpIndex>),
        );
        let _resolve_args = rt::guard(resolve_args);
        let promise = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Call_V_CallTarget_OptionalV_LazyFrameState_Vector_co_a8e79::<UntaggedUnion<Any, None_>>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<CallTarget>::new_OpIndex(promise_resolve), OptionalV::<LazyFrameState>::new_OpIndex(OpIndex::Invalid()), base_VectorOf_T_256_5c07f::<OpIndex, 16, 64>(resolve_args).to_Vector_const_OpIndex_OpIndex(), resolve_call_desc, OpEffects::new().CanCallAnything()).base;
        let on_fulfilled = V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_ddcd4(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, suspender.base, LoadOp_Kind::TaggedBase(), MemoryRepresentation::TaggedPointer(), offset_of!(WasmSuspenderObject, resume_) as i32));
        let on_rejected = V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_ddcd4(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, suspender.base, LoadOp_Kind::TaggedBase(), MemoryRepresentation::TaggedPointer(), offset_of!(WasmSuspenderObject, reject_) as i32));
        let promise_then = WasmGraphBuilderBase::<Assembler_3cdf>::wasm_GetBuiltinPointerTarget_Builtin_36fa5(
            this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            builtin::PerformPromiseThen,
        );
        let then_call_desc = GetBuiltinCallDescriptor(
            builtin::PerformPromiseThen,
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
        );
        let isolate = V::<WordWithBits<64>>::new_OpIndex(
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_IsolateField_IsolateFieldId_34d1b(
                &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                ))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
                isolate_field_id::kIsolateAddress,
            ),
        );
        let promise_hook_flags = V::<WordWithBits<32>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_ddcd4(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, isolate.base, LoadOp_Kind::NotLoadEliminable(&mut LoadOp_Kind::RawAligned()), MemoryRepresentation::Uint32(), Isolate::promise_hook_flags_offset()));
        // LINT.IfChange(PromiseHookFlags)
        let kHookMask = BitField_bool_1_1::base_kMask_abb4b
            | BitField_bool_2_1::base_kMask_79836
            | BitField_bool_3_1::base_kMask_5ca20;
        // LINT.ThenChange(../../codegen/code-stub-assembler.cc:PromiseHookFlags)
        let needs_hook = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_d49af(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(promise_hook_flags), ConstOrV_Word32_u32::new(kHookMask));
        rt::local!(var_throwaway, ScopedVar<Object, Assembler_3cdf>);
        ScopedVar::<Object, Assembler_3cdf>::ctor_WasmWrapperTSGraphBuilder_f352_ptr_V_Object(
            var_throwaway,
            this,
            V::<Object>::new_T::<Undefined>(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_UndefinedConstant_039ae(
                    &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                        this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                    ))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ),
            ),
        );
        let _var_throwaway = rt::guard(var_throwaway);
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_79b1>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_aa923(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_958d3(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(needs_hook, branch_hint::kFalse), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var::<Object, Assembler_3cdf>::turboshaft_op_assign_T_cd6c9(var_throwaway as *mut Var<Object, Assembler_3cdf>, V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_WasmCallRuntime_Zone_ptr_FunctionId_initializer_list_const_OpIn_48381(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)), Runtime::kWasmSuspended, initializer_list::<OpIndex> { __begin_: &[promise, suspender.base] as *const [OpIndex; 2] as *const OpIndex, __size_: 2 }, V::<Context>::new_OpIndex(native_context), StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true))));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_cd3db(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        rt::local!(args, SmallVector_OpIndex_16);
        SmallVector_OpIndex_16::base_ctor_T_T_d881b::<{ base_kInlineSize_d7631 }>(
            args,
            initializer_list::<OpIndex> {
                __begin_: &[
                    promise,
                    on_fulfilled.base,
                    on_rejected.base,
                    Var::<Object, Assembler_3cdf>::turboshaft_to_OpIndex_const_77406(
                        var_throwaway as *const Var<Object, Assembler_3cdf>,
                    ),
                    native_context,
                ] as *const [OpIndex; 5] as *const OpIndex,
                __size_: 5,
            },
            rt::zeroed!(allocator<OpIndex>),
        );
        let _args = rt::guard(args);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Call_V_CallTarget_OptionalV_LazyFrameState_Vector_co_a8e79::<UntaggedUnion<Any, None_>>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<CallTarget>::new_OpIndex(promise_then), OptionalV::<LazyFrameState>::new_OpIndex(OpIndex::Invalid()), base_VectorOf_T_256_5c07f::<OpIndex, 16, 64>(args).to_Vector_const_OpIndex_OpIndex(), then_call_desc, OpEffects::new().CanCallAnything());
        let suspend = Self::turboshaft_GetTargetForBuiltinCall_Builtin_04042(this, builtin::WasmSuspend).base;
        let suspend_call_descriptor = GetBuiltinCallDescriptor(
            builtin::WasmSuspend,
            Assembler_3cdf::graph_zone(WasmGraphBuilderBase::<Assembler_3cdf>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            )),
        );
        WasmGraphBuilderBase::<Assembler_3cdf>::wasm_BuildSwitchBackFromCentralStack_V_Word64_V_Word64_dff19(
            this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
            *old_sp,
            old_limit,
        );
        let resolved = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Call_V_CallTarget_initializer_list_OpIndex_TSCallDes_b33b7::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<CallTarget>::new_OpIndex(suspend), initializer_list::<OpIndex> { __begin_: &[suspender.base] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 }, suspend_call_descriptor, OpEffects::new().CanCallAnything());
        Var_Word64_4298::turboshaft_op_assign_ConstOrV_Word64_usize_051d3(
            old_sp_var as *mut Var_Word64_4298,
            ConstOrV_Word64_usize::new_Word64(
                WasmGraphBuilderBase::<Assembler_3cdf>::wasm_BuildSwitchToTheCentralStack_V_Word64_f9fba(
                    this as *mut WasmGraphBuilderBase<Assembler_3cdf>,
                    old_limit,
                ),
            ),
        );
        Var::<Object, Assembler_3cdf>::turboshaft_op_assign_T_cd6c9(
            result as *mut Var<Object, Assembler_3cdf>,
            resolved,
        );
        *old_sp = Var_Word64_4298::turboshaft_to_V_Word64_Word64_const_1055_afb2f(old_sp_var as *const Var_Word64_4298);
        Var::<Object, Assembler_3cdf>::turboshaft_to_V_Object_Object_const_1055_20185(
            result as *const Var<Object, Assembler_3cdf>,
        )
    }

    #[inline]
    pub unsafe fn BuildMultiReturnFixedArrayFromIterable(
        this: *mut Self,
        iterable: OpIndex,
        context: V<Context>,
    ) -> V<FixedArray> {
        let length = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_SmiConstant_Tagged_Smi_378bb(
            &raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            Smi::FromIntptr(Signature::<CanonicalValueType>::return_count(
                (*this).sig_ as *const Signature<CanonicalValueType>,
            ) as isize),
        );
        V::<FixedArray>::new_OpIndex(Self::CallBuiltin_ec62(
            this,
            builtin::IterableToFixedArrayForWasm,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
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
            value = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_BitcastTaggedToWordPtr_V_Object_61c46(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(value)).base;
        }
        let store_kind: LoadOp_Kind = if alignment == 0 || SupportedOperations::IsUnalignedStoreSupported(rep) {
            LoadOp_Kind::RawAligned()
        } else {
            LoadOp_Kind::RawUnaligned()
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Store_OpIndex_OpIndex_Kind_MemoryRepresentation_Write_a0e1b(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, base, value, store_kind, rep, kNoWriteBarrier, offset, false, kTrustedPointerNullTag);
    }

    #[inline]
    pub unsafe fn BuildLoadCallTargetFromExportedFunctionData(
        this: *mut Self,
        function_data: V<WasmFunctionData>,
    ) -> V<WordWithBits<64>> {
        // TODO(sroettger): this code should do a signature check, but it's only
        // used for CAPI.
        let internal = V::<WasmInternalFunction>::Cast_T::<Object>(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadProtectedPointerField_V_Object_Kind_i32_c4fc3(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<Object>::new_T::<WasmFunctionData>(function_data), LoadOp_Kind::TaggedBase().Immutable(), offset_of!(WasmFunctionData, protected_internal_) as i32));
        let code_pointer = V::<WordWithBits<32>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_ddcd4(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, internal.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::Uint32(), offset_of!(WasmInternalFunction, call_target_) as i32));
        let entry_size_log2: usize = 4;
        V::<WordWithBits<64>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_f38aa(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ExternalConstant_ExternalReference_9fd1e(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ExternalReference::wasm_code_pointer_table()), OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ChangeUint32ToUintPtr_V_Word32_07ced(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, code_pointer).base), LoadOp_Kind::RawAligned(), MemoryRepresentation::UintPtr(), 0, entry_size_log2 as u8))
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
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_ddcd4(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm(this as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, base, load_kind, rep, offset)
    }
}

impl WasmWrapperTSGraphBuilder<Assembler_GraphVisitor_242c> {
    pub unsafe fn turboshaft_BuildChangeInt32ToNumber_V_Word32_6b032(
        this: *mut Self,
        value: V<WordWithBits<32>>,
    ) -> V_Number {
        // When inlining into JS, emit a "high-level" JS conversion to allow
        // further optimizations. These are lowered in the MachineLoweringPhase
        // in the JS pipeline.
        if (*this).is_inlining_into_js_ {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ConvertInt32ToNumber_V_Word32_afb70(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, value);
        }
        // We expect most integers at runtime to be Smis, so it is important for
        // wrapper performance that Smi conversion be inlined.
        // Double value to test if value can be a Smi, and if so, to convert it.
        let add = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Int32AddCheckOverflow_ConstOrV_Word32_u32_ConstOrV_Word32_u32_f5ca8(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(value), ConstOrV_Word32_u32::new_Word32(value));
        let ovf =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Projection_V_Word32Pair_4349_9cea1::<1>(
                &raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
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
                add,
            );
        rt::local!(result, ScopedVar_Number_7162);
        ScopedVar_Number_7162::ctor_WasmWrapperTSGraphBuilder_7f7d_ptr_V_Number(
            result,
            this,
            V_Number::new_OpIndex(OpIndex::Invalid()),
        );
        let _result = rt::guard(result);
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_2384>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_5f689(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_BindIfNot_ConditionWithHint_ControlFlowHelper_IfState_ptr_27ec3(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(ovf, branch_hint::kFalse), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // If it didn't overflow, the result is {2 * value} as pointer-sized
                    // value.
                    Var_Number_abfe::turboshaft_op_assign_T_c7129(result as *mut Var_Number_abfe, V_Number::new_T::<Smi>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_BitcastWord32ToSmi_V_Word32_9a2e4(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Projection_V_Word32Pair_4349_9cea1::<0>(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, add))));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_904e7(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // Otherwise, call builtin, to convert to a HeapNumber.
                    Var_Number_abfe::turboshaft_op_assign_T_c7129(
                        result as *mut Var_Number_abfe,
                        V_Number::new_OpIndex(Self::CallBuiltin_aaae(
                            this,
                            builtin::WasmInt32ToHeapNumber,
                            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
                            value,
                        )),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_06275(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        Var_Number_abfe::turboshaft_to_V_Number_Number_const_1055_86500(result as *const Var_Number_abfe)
    }

    pub unsafe fn turboshaft_BuildToJSFunctionRef_V_WasmFuncRef_V_Context_45549(
        this: *mut Self,
        ret_: V<WasmFuncRef>,
        context: V<Context>,
    ) -> V<Object> {
        let internal = WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::wasm_LoadInternalFunctionFromFuncRef_V_WasmFuncRef_Kind_76e5b(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>, ret_, LoadOp_Kind::TaggedBase().Immutable());
        let maybe_external = V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_c8491(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, internal.base, LoadOp_Kind::TaggedBase(), MemoryRepresentation::TaggedPointer(), offset_of!(WasmInternalFunction, external_) as i32));
        rt::local!(result, ScopedVar<Object, Assembler_GraphVisitor_242c>);
        ScopedVar::<Object, Assembler_GraphVisitor_242c>::ctor_WasmWrapperTSGraphBuilder_7f7d_ptr_V_Object(
            result,
            this,
            V::<Object>::new_OpIndex(OpIndex::Invalid()),
        );
        let _result = rt::guard(result);
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_2384>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_5f689(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_03def(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_7d2cc(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(maybe_external), V::<MaybeObject>::new_T::<Undefined>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_LoadRoot_5128_8a55d::<Undefined, 0>(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base))), branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var::<Object, Assembler_GraphVisitor_242c>::turboshaft_op_assign_T_c7129(
                        result as *mut Var<Object, Assembler_GraphVisitor_242c>,
                        V::<Object>::new_OpIndex(Self::CallBuiltin_1864(
                            this,
                            builtin::WasmInternalFunctionCreateExternal,
                            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
                            internal,
                            context,
                        )),
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_904e7(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var::<Object, Assembler_GraphVisitor_242c>::turboshaft_op_assign_T_c7129(
                        result as *mut Var<Object, Assembler_GraphVisitor_242c>,
                        maybe_external,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_06275(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        Var::<Object, Assembler_GraphVisitor_242c>::turboshaft_to_V_Object_Object_const_1055_2fecf(
            result as *const Var<Object, Assembler_GraphVisitor_242c>,
        )
    }

    pub unsafe fn turboshaft_ToJS_OpIndex_CanonicalValueType_V_Context_877cc(
        this: *mut Self,
        ret_: OpIndex,
        type_: CanonicalValueType,
        context: V<Context>,
    ) -> V<Object> {
        if type_.base.is_numeric() {
            match type_.base.numeric_kind() {
                numeric_kind::kI32 => return V::<Object>::new_T::<internal_Union_e13b5<Smi, HeapNumber>>(Self::turboshaft_BuildChangeInt32ToNumber_V_Word32_6b032(this, V::<WordWithBits<32>>::new_OpIndex(ret_))),
                numeric_kind::kI64 => return V::<Object>::new_T::<BigInt>(WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::wasm_BuildChangeInt64ToBigInt_V_Word64_StubCallMode_9d3ec(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>, V::<WordWithBits<64>>::new_OpIndex(ret_), stub_call_mode::kCallBuiltinPointer)),
                numeric_kind::kF32 => return V::<Object>::new_OpIndex(Self::CallBuiltin_0da5(this, builtin::WasmFloat32ToNumber, Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties), ret_)),
                numeric_kind::kF64 => return V::<Object>::new_OpIndex(Self::CallBuiltin_19e2(this, builtin::WasmFloat64ToNumber, Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties), ret_)),
                numeric_kind::kS128 | numeric_kind::kI8 | numeric_kind::kI16 | numeric_kind::kF16 => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
        }
        if type_.base.ref_type_kind() == ref_type_kind::kFunction {
            // Function reference. Extract the external function.
            if type_.base.is_nullable() {
                rt::local!(result, ScopedVar<Object, Assembler_GraphVisitor_242c>);
                ScopedVar::<Object, Assembler_GraphVisitor_242c>::ctor_WasmWrapperTSGraphBuilder_7f7d_ptr_V_Object(
                    result,
                    this,
                    V::<Object>::new_OpIndex(OpIndex::Invalid()),
                );
                let _result = rt::guard(result);
                {
                    let mut state =
                        rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_2384>>);
                    let mut iteration: i32 = 0;
                    let mut bound = false as i32;
                    while iteration < 3 {
                        if iteration == 2 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_5f689(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, &raw mut state);
                        } else if iteration == 0
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_03def(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_7d2cc(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_OpIndex(ret_), V::<MaybeObject>::new_T::<WasmNull>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_LoadRoot_5128_8a55d::<WasmNull, 204>(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base))), branch_hint::kNone), &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            Var::<Object, Assembler_GraphVisitor_242c>::turboshaft_op_assign_T_c7129(result as *mut Var<Object, Assembler_GraphVisitor_242c>, V::<Object>::new_T::<Null>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_LoadRoot_5128_8a55d::<Null, 2>(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base)));
                        } else if iteration == 1
                            && {
                                bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_904e7(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                                bound
                            } != 0
                        {
                            Var::<Object, Assembler_GraphVisitor_242c>::turboshaft_op_assign_T_c7129(
                                result as *mut Var<Object, Assembler_GraphVisitor_242c>,
                                Self::turboshaft_BuildToJSFunctionRef_V_WasmFuncRef_V_Context_45549(
                                    this,
                                    V::<WasmFuncRef>::Cast(ret_),
                                    context,
                                ),
                            );
                        }
                        if bound != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_06275(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, &raw mut state);
                        }
                        bound = false as i32;
                        iteration = iteration.wrapping_add(1);
                    }
                }
                return Var::<Object, Assembler_GraphVisitor_242c>::turboshaft_to_V_Object_Object_const_1055_2fecf(
                    result as *const Var<Object, Assembler_GraphVisitor_242c>,
                );
            } else {
                // Non-nullable funcref.
                return Self::turboshaft_BuildToJSFunctionRef_V_WasmFuncRef_V_Context_45549(
                    this,
                    V::<WasmFuncRef>::Cast(ret_),
                    context,
                );
            }
        }
        // Always null.
        if type_.base.is_none_type() {
            return V::<Object>::new_T::<Null>(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_LoadRoot_5128_8a55d::<Null, 2>(
                    &raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                        this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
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
                ),
            );
        }
        rt::local!(done, turboshaft_Label_6dde7<Object>);
        turboshaft_Label_6dde7::<Object>::ctor_Assembler_GraphVisitor_242c_ptr(
            done,
            WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            ),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        rt::local!(runtime, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_3c35(
            runtime,
            WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            ),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _runtime = rt::guard(runtime);
        let is_abs = type_.base.is_abstract_ref();
        let is_any = is_abs && type_.base.generic_kind() == generic_kind::kAny;
        let is_eq = is_abs && type_.base.generic_kind() == generic_kind::kEq;
        let is_i31 = is_abs && type_.base.generic_kind() == generic_kind::kI31;
        let is_struct = is_abs && type_.base.generic_kind() == generic_kind::kStruct;
        let is_extern = is_abs && type_.base.generic_kind() == generic_kind::kExtern;
        let can_be_smi = is_any || is_eq || is_i31 || is_extern;
        let can_be_shared_string = IsSubtypeOf(type_, kWasmSharedExternRef.base.to_CanonicalValueType())
            || (*StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&type_.base.is_shared()) && is_any);
        let must_be_descriptor =
            type_.base.has_index() && TypeCanonicalizer::is_descriptor(GetTypeCanonicalizer(), type_.ref_index());
        let can_be_descriptor = must_be_descriptor || is_any || is_eq || is_struct;
        if can_be_smi {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_c57a5::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_IsSmi_V_Object_3b22c(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(ret_)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Object>>::new_OpIndex_ref(ret_));
        }
        if type_.base.is_nullable() && type_.base.use_wasm_null() {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_c57a5::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_7d2cc(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_OpIndex(ret_), V::<MaybeObject>::new_T::<WasmNull>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_LoadRoot_5128_8a55d::<WasmNull, 204>(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base))), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<Null>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_LoadRoot_5128_8a55d::<Null, 2>(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base)));
        }
        // If we don't need the instance type, the load will be eliminated.
        let instance_type = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_LoadInstanceTypeField_V_Map_b84b2(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_LoadMapField_V_Object_SharedFlag_e5be3(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(ret_), StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)));
        // We have to unshare shared strings before passing them to JS.
        if can_be_shared_string {
            let is_string = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_94b6d(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32Constant_i32_de6fa(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, instance_types::FIRST_NONSTRING_TYPE as i32)));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_e5514(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(is_string, branch_hint::kNone), runtime, rt::zeroed!(__Cr_tuple_ae173));
        }
        // Indexed and generic types that could be a descriptor struct have to
        // check for {ret} being a descriptor, and load its JS wrapper if so.
        if (*v8_flags.p()).wasm_merged_descriptors.to_bool() && can_be_descriptor {
            if !must_be_descriptor {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_Object_ConditionWithHint_Label_Object_ref_tuple_V_Obje_db618(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0acd2(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::WASM_CUSTOM_MAP_TYPE as u32)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Object>>::new_OpIndex_ref(ret_));
            }
            // At this point, it's guaranteed that {ret} is a WasmCustomMap.
            let maybe_wrapper = V::<HeapObject>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_c8491(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ret_, LoadOp_Kind::TaggedBase(), MemoryRepresentation::TaggedPointer(), offset_of!(WasmCustomMap, js_wrapper_) as i32));
            // The wrapper is lazily created on first use.
            let no_wrapper = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_7d2cc(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<HeapObject>(maybe_wrapper), V::<MaybeObject>::new_T::<Null>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_LoadRoot_5128_8a55d::<Null, 2>(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base)));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_e5514(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(no_wrapper, branch_hint::kFalse), runtime, rt::zeroed!(__Cr_tuple_ae173));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_75e1b::<
                Object,
            >(
                &raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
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
                done,
                &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<HeapObject>(maybe_wrapper),
            );
        } else {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_75e1b::<
                Object,
            >(
                &raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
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
                done,
                &__Cr_tuple_39ed7::<V<Object>>::new_OpIndex_ref(ret_),
            );
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_88ae8(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, runtime, SourceLocation::CurrentIfDebug());
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_75e1b::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Object>>::new_OpIndex_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_WasmCallRuntime_Zone_ptr_FunctionId_initializer_list_const_OpIn_4a96c(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, Assembler_GraphVisitor_242c::phase_zone(WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)), Runtime::kWasmWasmToJSObject, initializer_list::<OpIndex> { __begin_: &[ret_] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 }, AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_NoContextConstant_2065e(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base), StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true))));
        let mut parts_2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Bind_Label_Object_Label_Object_ref_SourceLocation_5684_472ab(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Object(&raw mut parts_2);
        *result
    }

    pub unsafe fn turboshaft_BuildCallWasmFromWrapper_Zone_ptr_CanonicalSig_ptr_V_Word32_Vector_OpInd_e640e(
        this: *mut Self,
        zone: *mut Zone,
        sig: *const CanonicalSig,
        callee: V<WordWithBits<32>>,
        args: base_Vector_02473<OpIndex>,
        returns: base_Vector_02473<OpIndex>,
        frame_state: OptionalV<LazyFrameState>,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) {
        let needs_frame_state = frame_state.base.base.valid();
        // If we have a current_catch_block() there is a catch handler, the reduction
        // was triggered from AssembleOutputGraphCheckException, and we don't need to
        // lazy-deoptimize. Otherwise we use the LazyDeoptOnThrow value from the call
        // descriptor of the Call we are inlining.
        let descriptor = TSCallDescriptor::Create(
            GetWasmCallDescriptor_CanonicalValueType(
                Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
                )),
                sig as *const Signature<CanonicalValueType>,
                kWasmIndirectFunction,
                needs_frame_state,
            ),
            StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true),
            lazy_deopt_on_throw,
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Call_AnyOrNone_V_CallTarget_OptionalV_LazyFrameState_Vector_co_accb2(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<CallTarget>::new_T::<WordWithBits<32>>(callee), frame_state, VectorOf_Vector_OpIndex_ref(args).to_Vector_const_OpIndex_OpIndex(), descriptor, OpEffects::new().CanCallAnything()).base;
        if Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) == 1 {
            *returns.op_index(0) = call;
        } else if Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>) > 1 {
            let mut i: u32 = 0;
            while (i as usize)
                < Signature::<CanonicalValueType>::return_count(sig as *const Signature<CanonicalValueType>)
            {
                let type_ =
                    Signature::<CanonicalValueType>::GetReturn(sig as *const Signature<CanonicalValueType>, i as usize);
                *returns.op_index(i as usize) = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_e53af(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<Any>::new_OpIndex(call), i as u16, WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::RepresentationFor(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>, type_.base)).base;
                i = i.wrapping_add(1);
            }
        }
    }

    pub unsafe fn turboshaft_ConvertWasmResultsToJS_Vector_OpIndex_V_Context_e98fb(
        this: *mut Self,
        returns: base_Vector_02473<OpIndex>,
        js_context: V<Context>,
    ) -> V<Object> {
        if Signature::<CanonicalValueType>::return_count((*this).sig_ as *const Signature<CanonicalValueType>) == 0 {
            V::<Object>::new_T::<Undefined>(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_LoadRoot_5128_8a55d::<Undefined, 0>(
                    &raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                        this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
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
                ),
            )
        } else if Signature::<CanonicalValueType>::return_count((*this).sig_ as *const Signature<CanonicalValueType>)
            == 1
        {
            Self::turboshaft_ToJS_OpIndex_CanonicalValueType_V_Context_877cc(
                this,
                *returns.op_index(0),
                Signature::<CanonicalValueType>::GetReturn((*this).sig_ as *const Signature<CanonicalValueType>, 0),
                js_context,
            )
        } else {
            // We currently cannot inline Wasm functions with multi-return.
            let return_count =
                Signature::<CanonicalValueType>::return_count((*this).sig_ as *const Signature<CanonicalValueType>)
                    as i32;
            let size = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_SmiConstant_Tagged_Smi_dd49c(
                &raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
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
                Smi::FromInt(return_count),
            );
            let jsval =
                V::<Object>::new_T::<JSArray>(Self::turboshaft_BuildCallAllocateJSArray_V_Number_V_Object_0107f(
                    this,
                    V_Number::new_T::<Smi>(size),
                    V::<Object>::new_T::<Context>(js_context),
                ));
            let fixed_array = V::<FixedArray>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_c8491(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, jsval.base, LoadOp_Kind::TaggedBase(), MemoryRepresentation::TaggedPointer(), offset_of!(JSObject, elements_) as i32));
            for i in 0..return_count {
                let value = Self::turboshaft_ToJS_OpIndex_CanonicalValueType_V_Context_877cc(
                    this,
                    *returns.op_index(i as usize),
                    Signature::<CanonicalValueType>::GetReturn(
                        (*this).sig_ as *const Signature<CanonicalValueType>,
                        i as usize,
                    ),
                    js_context,
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_StoreFixedArrayElement_V_FixedArray_i32_V_Object_WriteBarrierKind_bool_c374a(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, fixed_array, i, value, kFullWriteBarrier, false);
            }
            jsval
        }
    }

    pub unsafe fn turboshaft_BuildJSToWasmWrapper_Handle_WasmInternalFunction_V_Context_Vector_co_be7fe(
        this: *mut Self,
        inlined_internal_function: Handle<WasmInternalFunction>,
        mut js_context: V<Context>,
        arguments: base_Vector_d161b<OpIndex>,
        lazy_frame_state: OptionalV<LazyFrameState>,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<Any> {
        // JS-to-Wasm wrappers are compiled per isolate, so they can emit
        // isolate-dependent code.
        // All parameters are set if and only if we are inlining the wrapper.
        // We only need a `caller_frame_state` if there actually are arguments to
        // convert.
        let wasm_param_count =
            Signature::<CanonicalValueType>::parameter_count((*this).sig_ as *const Signature<CanonicalValueType>)
                as i32;
        let _cmp = CmpEQImpl_bool_bool(
            (*this).is_inlining_into_js_ && wasm_param_count > 0,
            caller_frame_state.base.base.valid(),
        );
        rt::check!(_cmp, V8_Fatal, c"is_inlining_into_js_ && wasm_param_count > 0 == caller_frame_state.valid()");
        Assembler_GraphVisitor_242c::Bind(
            WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            ),
            Assembler_GraphVisitor_242c::NewBlock(WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            )),
            SourceLocation::CurrentIfDebug(),
        );
        let mut js_closure = V::<JSFunction>::new_OpIndex(OpIndex::Invalid());
        rt::local!(params, SmallVector_OpIndex_16);
        SmallVector_OpIndex_16::ctor_usize_allocator_OpIndex_ref::<{ base_kInlineSize_d7631 }>(
            params,
            wasm_param_count as usize,
            rt::zeroed!(allocator<OpIndex>),
        );
        let _params = rt::guard(params);
        let param_offset: i32 = 1; // Skip the JS receiver.
        if (*this).is_inlining_into_js_ {
            // We only marked this call for inlining in Turbolev if the argument counts
            // matched already there.
            // Note that the JS `CallOp` in Turboshaft contains extra arguments at the
            // end (e.g. argument count, context), see `turbolev-graph-builder.cc`,
            // hence we `CHECK_GE` here.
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
            js_closure = V::<JSFunction>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_c77ad(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, Linkage::kJSCallClosureParamIndex, RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
            js_context = V::<Context>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_c77ad(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, Linkage::GetJSCallContextParamIndex(wasm_param_count.wrapping_add(1)), RegisterRepresentation::Tagged(), std::ptr::null::<i8>()));
            // Prepare Param() nodes.
            for i in 0..wasm_param_count {
                *SmallVector_OpIndex_16::op_index(params, i as usize) = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_c77ad(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, i.wrapping_add(param_offset), RegisterRepresentation::Tagged(), std::ptr::null::<i8>());
            }
        }
        if !IsJSCompatibleSignature((*this).sig_) {
            // Throw a TypeError. Use the js_context of the calling JavaScript
            // function (passed as a parameter), such that the generated code is
            // js_context independent.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_WasmCallRuntime_Zone_ptr_FunctionId_initializer_list_const_OpIn_4a96c(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, Assembler_GraphVisitor_242c::phase_zone(WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)), Runtime::kWasmThrowJSTypeError, initializer_list::<OpIndex>::new(), js_context, StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Unreachable_ab69e(
                &raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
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
            );
            return V::<Any>::new_OpIndex(OpIndex::Invalid());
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
        let mut internal = OptionalV::<WasmInternalFunction>::new();
        if !(*this).is_inlining_into_js_ {
            let sfi = Self::turboshaft_LoadSharedFunctionInfo_V_Object_81d3d(
                this,
                V::<Object>::new_T::<JSFunction>(js_closure),
            );
            let function_data = V::<WasmFunctionData>::Cast_T::<Object>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_LoadTrustedPointer_V_HeapObject_Kind_TrustedPointerTagRange_i32_ecec6(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<HeapObject>::new_T::<SharedFunctionInfo>(sfi), LoadOp_Kind::TaggedBase().Immutable(), TagRange::new(kWasmExportedFunctionDataTrustedPointerTag), offset_of!(SharedFunctionInfo, trusted_function_data_) as i32));
            internal = OptionalV::<WasmInternalFunction>::new_T::<WasmInternalFunction>(V::<WasmInternalFunction>::Cast_T::<Object>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_LoadProtectedPointerField_V_Object_Kind_i32_13767(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<Object>::new_T::<WasmFunctionData>(function_data), LoadOp_Kind::TaggedBase().Immutable(), offset_of!(WasmFunctionData, protected_internal_) as i32)));
        }
        // Convert JS parameters to Wasm values.
        // instance_data
        let args_count = wasm_param_count.wrapping_add(1);
        rt::local!(args, SmallVector_OpIndex_16);
        SmallVector_OpIndex_16::ctor_usize_allocator_OpIndex_ref::<{ base_kInlineSize_d7631 }>(
            args,
            args_count as usize,
            rt::zeroed!(allocator<OpIndex>),
        );
        let _args = rt::guard(args);
        for i in 0..wasm_param_count {
            let arg = Self::turboshaft_FromJS_V_Object_V_Context_CanonicalValueType_OptionalV_0dca1(
                this,
                V::<Object>::new_OpIndex(*SmallVector_OpIndex_16::op_index(params, i as usize)),
                js_context,
                Signature::<CanonicalValueType>::GetParam(
                    (*this).sig_ as *const Signature<CanonicalValueType>,
                    i as usize,
                ),
                caller_frame_state,
            );
            if !arg.has_value() {
                return V::<Any>::new_OpIndex(OpIndex::Invalid());
            }
            *SmallVector_OpIndex_16::op_index(args, i.wrapping_add(1) as usize) = arg.value();
        }
        // Inline the Wasm function body, if possible.
        rt::local!(returns, SmallVector_OpIndex_1);
        SmallVector_OpIndex_1::ctor_usize_allocator_OpIndex_ref::<{ base_kInlineSize_d423a }>(
            returns,
            Signature::<CanonicalValueType>::return_count((*this).sig_ as *const Signature<CanonicalValueType>),
            rt::zeroed!(allocator<OpIndex>),
        );
        let _returns = rt::guard(returns);
        let mut inlining_result = WasmBodyInliningResult::new();
        if __optional_storage_base_WasmInlinedFunctionData::__Cr_has_value_const_8f61d(
            &raw const (*this).inlined_function_data_.base.base.base.base.base,
        ) {
            rt::check!(
                (*v8_flags.p()).wasm_in_js_inlining_body.to_bool(),
                V8_Fatal,
                c"v8_flags.wasm_in_js_inlining_body"
            );
            *SmallVector_OpIndex_16::op_index(args, 0) =
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_WasmInstanceData_84f8f(
                    &raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                        this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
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
                )
                .base;
            inlining_result = WasmInJSInliningReducer_25a5::TryInlineWasmBody(
                &raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
                ))
                .base_GraphVisitor_6ba4
                .base
                .base
                .base
                .base,
                __Cr_optional_15d95::<WasmInlinedFunctionData>::__Cr_value_8f9cf(
                    &raw mut (*this).inlined_function_data_,
                ),
                base_VectorOf_T_256_5c07f::<OpIndex, 16, 64>(args).to_Vector_const_OpIndex_OpIndex(),
                lazy_deopt_on_throw,
            );
            // If the body inlining traps unconditionally (e.g., due to an
            // unreachable) no need to produce/convert a result.
            if Assembler_GraphVisitor_242c::generating_unreachable_operations(WasmGraphBuilderBase::<
                Assembler_GraphVisitor_242c,
            >::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            )) {
                return V::<Any>::new_OpIndex(OpIndex::Invalid());
            } else if inlining_result.result.base.base.valid() {
                *SmallVector_OpIndex_1::op_index(returns, 0) = inlining_result.result.value().base;
            }
        }
        // If the Wasm function was not inlined, we need to call it. Even when we
        // don't inline the Wasm body, we may be inlining the wrapper. In that case,
        // the target Wasm function is statically known, so we can bake in its call
        // target and `implicit_arg` as constants instead of loading them through the
        // JS closure at runtime.
        if !inlining_result.success {
            let mut parts: pair_V_Word32_V_ExposedTrustedObject = if (*this).is_inlining_into_js_ {
                WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::wasm_BuildFunctionTargetAndImplicitArg_DirectHandle_WasmInternalFunction_0e5dd(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>, DirectHandle::<WasmInternalFunction>::internal_new_T_674_f08ef(inlined_internal_function))
            } else {
                WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::wasm_BuildFunctionTargetAndImplicitArg_V_WasmInternalFunction_a0218(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>, internal.value())
            };
            let target = __Cr_get_T_610_8d36b::<V<WordWithBits<32>>, V<ExposedTrustedObject>>(&raw mut parts);
            let implicit_arg = __Cr_get_T_610_04e97::<V<WordWithBits<32>>, V<ExposedTrustedObject>>(&raw mut parts);
            *SmallVector_OpIndex_16::op_index(args, 0) = (*implicit_arg).base;
            Self::turboshaft_BuildCallWasmFromWrapper_Zone_ptr_CanonicalSig_ptr_V_Word32_Vector_OpInd_e640e(
                this,
                Assembler_GraphVisitor_242c::phase_zone(WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
                )),
                (*this).sig_,
                *target,
                base_VectorOf_T_256_5c07f::<OpIndex, 16, 64>(args),
                base_VectorOf_T_256_5c07f::<OpIndex, 1, 4>(returns),
                lazy_frame_state,
                lazy_deopt_on_throw,
            );
        }
        // In either case (Wasm body was inlined or not), we need to convert the
        // result(s) to JavaScript value(s).
        V::<Any>::new_T::<Object>(Self::turboshaft_ConvertWasmResultsToJS_Vector_OpIndex_V_Context_e98fb(
            this,
            base_VectorOf_T_256_5c07f::<OpIndex, 1, 4>(returns),
            js_context,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_GetTargetForBuiltinCall_Builtin_3c197(
        this: *mut Self,
        builtin: Builtin,
    ) -> V<WordWithBits<64>> {
        WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::wasm_GetTargetForBuiltinCall_Builtin_StubCallMode_7dd8e(
            this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            builtin,
            stub_call_mode::kCallBuiltinPointer,
        )
    }

    #[inline]
    pub unsafe fn CallBuiltin_d1fa(
        this: *mut Self,
        name: Builtin,
        properties: Flags<u8, u8>,
        args: V_Number,
        args_4: V<Object>,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            )),
            &WasmAllocateJSArrayDescriptor::new() as *const WasmAllocateJSArrayDescriptor
                as *const CallInterfaceDescriptor,
            0,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(properties, Operator::kNoThrow).base_to_u8_const_a53a3() != 0 {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::turboshaft_GetTargetForBuiltinCall_Builtin_3c197(this, name);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Call_AnyOrNone_V_CallTarget_initializer_list_OpIndex_TSCallDes_bb694(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<CallTarget>::new_T::<WordWithBits<64>>(call_target), initializer_list::<OpIndex> { __begin_: &[args.base, args_4.base] as *const [OpIndex; 2] as *const OpIndex, __size_: 2 }, ts_call_descriptor, OpEffects::new().CanCallAnything()).base
    }

    #[inline]
    pub unsafe fn CallBuiltin_0da5(
        this: *mut Self,
        name: Builtin,
        properties: Flags<u8, u8>,
        args: OpIndex,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            )),
            &WasmFloat32ToNumberDescriptor::new() as *const WasmFloat32ToNumberDescriptor
                as *const CallInterfaceDescriptor,
            0,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(properties, Operator::kNoThrow).base_to_u8_const_a53a3() != 0 {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::turboshaft_GetTargetForBuiltinCall_Builtin_3c197(this, name);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Call_AnyOrNone_V_CallTarget_initializer_list_OpIndex_TSCallDes_bb694(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<CallTarget>::new_T::<WordWithBits<64>>(call_target), initializer_list::<OpIndex> { __begin_: &[args] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 }, ts_call_descriptor, OpEffects::new().CanCallAnything()).base
    }

    #[inline]
    pub unsafe fn CallBuiltin_19e2(
        this: *mut Self,
        name: Builtin,
        properties: Flags<u8, u8>,
        args: OpIndex,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            )),
            &WasmFloat64ToTaggedDescriptor::new() as *const WasmFloat64ToTaggedDescriptor
                as *const CallInterfaceDescriptor,
            0,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(properties, Operator::kNoThrow).base_to_u8_const_a53a3() != 0 {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::turboshaft_GetTargetForBuiltinCall_Builtin_3c197(this, name);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Call_AnyOrNone_V_CallTarget_initializer_list_OpIndex_TSCallDes_bb694(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<CallTarget>::new_T::<WordWithBits<64>>(call_target), initializer_list::<OpIndex> { __begin_: &[args] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 }, ts_call_descriptor, OpEffects::new().CanCallAnything()).base
    }

    #[inline]
    pub unsafe fn CallBuiltin_aaae(
        this: *mut Self,
        name: Builtin,
        properties: Flags<u8, u8>,
        args: V<WordWithBits<32>>,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            )),
            &WasmInt32ToHeapNumberDescriptor::new() as *const WasmInt32ToHeapNumberDescriptor
                as *const CallInterfaceDescriptor,
            0,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(properties, Operator::kNoThrow).base_to_u8_const_a53a3() != 0 {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::turboshaft_GetTargetForBuiltinCall_Builtin_3c197(this, name);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Call_AnyOrNone_V_CallTarget_initializer_list_OpIndex_TSCallDes_bb694(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<CallTarget>::new_T::<WordWithBits<64>>(call_target), initializer_list::<OpIndex> { __begin_: &[args.base] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 }, ts_call_descriptor, OpEffects::new().CanCallAnything()).base
    }

    #[inline]
    pub unsafe fn CallBuiltin_1864(
        this: *mut Self,
        name: Builtin,
        properties: Flags<u8, u8>,
        args: V<WasmInternalFunction>,
        args_4: V<Context>,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            )),
            &WasmInternalFunctionCreateExternalDescriptor::new() as *const WasmInternalFunctionCreateExternalDescriptor
                as *const CallInterfaceDescriptor,
            0,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(properties, Operator::kNoThrow).base_to_u8_const_a53a3() != 0 {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::turboshaft_GetTargetForBuiltinCall_Builtin_3c197(this, name);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Call_AnyOrNone_V_CallTarget_initializer_list_OpIndex_TSCallDes_bb694(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<CallTarget>::new_T::<WordWithBits<64>>(call_target), initializer_list::<OpIndex> { __begin_: &[args.base, args_4.base] as *const [OpIndex; 2] as *const OpIndex, __size_: 2 }, ts_call_descriptor, OpEffects::new().CanCallAnything()).base
    }

    #[inline]
    pub unsafe fn CallBuiltin_07ed(
        this: *mut Self,
        name: Builtin,
        properties: Flags<u8, u8>,
        args: V<Object>,
        args_4: V<Context>,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            )),
            &WasmTaggedNonSmiToInt32Descriptor::new() as *const WasmTaggedNonSmiToInt32Descriptor
                as *const CallInterfaceDescriptor,
            0,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(properties, Operator::kNoThrow).base_to_u8_const_a53a3() != 0 {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::turboshaft_GetTargetForBuiltinCall_Builtin_3c197(this, name);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Call_AnyOrNone_V_CallTarget_initializer_list_OpIndex_TSCallDes_bb694(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<CallTarget>::new_T::<WordWithBits<64>>(call_target), initializer_list::<OpIndex> { __begin_: &[args.base, args_4.base] as *const [OpIndex; 2] as *const OpIndex, __size_: 2 }, ts_call_descriptor, OpEffects::new().CanCallAnything()).base
    }

    #[inline]
    pub unsafe fn CallBuiltin_950d(
        this: *mut Self,
        name: Builtin,
        properties: Flags<u8, u8>,
        args: V<Object>,
        args_4: V<Context>,
    ) -> OpIndex {
        let call_descriptor = Linkage::GetStubCallDescriptor(
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            )),
            &WasmTaggedToFloat64Descriptor::new() as *const WasmTaggedToFloat64Descriptor
                as *const CallInterfaceDescriptor,
            0,
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            properties,
            stub_call_mode::kCallBuiltinPointer,
        );
        let can_throw: StrongAlias<CanThrowTag, bool> =
            if base_op_and_T_T_da37f(properties, Operator::kNoThrow).base_to_u8_const_a53a3() != 0 {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            };
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            can_throw,
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let call_target = Self::turboshaft_GetTargetForBuiltinCall_Builtin_3c197(this, name);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Call_AnyOrNone_V_CallTarget_initializer_list_OpIndex_TSCallDes_bb694(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<CallTarget>::new_T::<WordWithBits<64>>(call_target), initializer_list::<OpIndex> { __begin_: &[args.base, args_4.base] as *const [OpIndex; 2] as *const OpIndex, __size_: 2 }, ts_call_descriptor, OpEffects::new().CanCallAnything()).base
    }

    #[inline]
    pub unsafe fn turboshaft_BuildCallAllocateJSArray_V_Number_V_Object_0107f(
        this: *mut Self,
        array_length: V_Number,
        context: V<Object>,
    ) -> V<JSArray> {
        // Since we don't check that args will fit in an array,
        // we make sure this is true based on statically known limits.
        V::<JSArray>::new_OpIndex(Self::CallBuiltin_d1fa(
            this,
            builtin::WasmAllocateJSArray,
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kEliminatable),
            array_length,
            context,
        ))
    }

    #[inline]
    pub unsafe fn turboshaft_HeapNumberToFloat64_V_HeapNumber_0a088(
        this: *mut Self,
        input: V<HeapNumber>,
    ) -> V<FloatWithBits<64>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_3253d::<
            FloatWithBits<64>,
        >(
            &raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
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
            V::<Object>::new_T::<HeapNumber>(input),
            &AccessBuilder::ForHeapNumberValue(),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_CanonicalizeHeapNumber_V_HeapNumber_Label_Object_ref_9c82b(
        this: *mut Self,
        input: V<HeapNumber>,
        done: *mut turboshaft_Label_6dde7<Object>,
    ) {
        rt::local!(not_i31, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_3c35(
            not_i31,
            WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            ),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _not_i31 = rt::guard(not_i31);
        // The heap number might be shared, but we already checked its map, so no
        // need to mark the Load as shared here.
        let float_value =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_LoadHeapNumberValue_V_HeapNumber_dec5a(
                &raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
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
                input,
            );
        // Check if value is integral.
        let int_value = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_TruncateFloat64ToInt32OverflowUndefined_ConstOrV_Float64_f64_3f09b(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(float_value));
        let is_integral = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_7af3d(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(float_value), ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_18fe8(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(int_value))));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_42d87(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(is_integral, branch_hint::kNone), not_i31, rt::zeroed!(__Cr_tuple_ae173));
        // Check if value is -0.
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_2384>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_5f689(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_03def(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0acd2(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(int_value), ConstOrV_Word32_u32::new(0)), branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    let is_minus_zero = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_48777(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Float64ExtractHighWord32_ConstOrV_Float64_f64_23b61(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(float_value))), ConstOrV_Word32_u32::new(0));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_e5514(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(is_minus_zero, branch_hint::kNone), not_i31, rt::zeroed!(__Cr_tuple_ae173));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_75e1b::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<Smi>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_TagSmi_ConstOrV_Word32_u32_c5a71(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(int_value))));
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_06275(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        // Check i31 range.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_42d87(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Int32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_45f64(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(kInt31MinValue as u32), ConstOrV_Word32_u32::new_Word32(int_value)), branch_hint::kNone), not_i31, rt::zeroed!(__Cr_tuple_ae173));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_42d87(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Int32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_45f64(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(int_value), ConstOrV_Word32_u32::new(kInt31MaxValue as u32)), branch_hint::kNone), not_i31, rt::zeroed!(__Cr_tuple_ae173));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_75e1b::<
            Object,
        >(
            &raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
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
            done,
            &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<Smi>(AssemblerOpInterface::<
                ReducerBase<GraphEmitter_2384>,
            >::turboshaft_TagSmi_ConstOrV_Word32_u32_c5a71(
                &raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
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
                ConstOrV_Word32_u32::new_Word32(int_value),
            )),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_88ae8(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, not_i31, SourceLocation::CurrentIfDebug());
    }

    #[inline]
    pub unsafe fn turboshaft_EnsureObjectSharedness_V_HeapObject_Label_Object_ref_Label_ref_8144f(
        this: *mut Self,
        input: V<HeapObject>,
        done: *mut turboshaft_Label_6dde7<Object>,
        fallback: *mut turboshaft_Label_12b82,
    ) {
        // Bail out for read-only objects.
        let lower32 = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_TruncateWordPtrToWord32_ConstOrV_Word64_usize_97c44(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_BitcastTaggedToWordPtr_V_Object_b5e4b(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<Object>::new_T::<HeapObject>(input))));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_c57a5::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_94b6d(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(lower32), ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32Constant_u32_fbefd(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, kContiguousReadOnlyReservationSize as u32))), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<HeapObject>(input));
        // Bail out for already-shared objects.
        let flags = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_LoadPageFlags_V_HeapObject_4c555(
            &raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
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
            input,
        );
        let page_flags = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_WordPtrBitwiseAnd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_e1372(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(flags), ConstOrV_Word64_usize::new(MemoryChunk::kInSharedHeap.to_usize()));
        // If it isn't shared yet, use the runtime function.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_e5514(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_WordPtrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_4379f(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(page_flags), ConstOrV_Word64_usize::new(0)), branch_hint::kFalse), fallback, rt::zeroed!(__Cr_tuple_ae173));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_75e1b::<
            Object,
        >(
            &raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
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
            done,
            &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<HeapObject>(input),
        );
    }

    #[inline]
    pub unsafe fn turboshaft_CheckWasmObjectSharedness_V_HeapObject_CanonicalValueType_Label_ref_4bac1(
        this: *mut Self,
        input: V<HeapObject>,
        type_: CanonicalValueType,
        type_error: *mut turboshaft_Label_12b82,
    ) {
        if (*v8_flags.p()).wasm_shared.to_bool() {
            let flags =
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_LoadPageFlags_V_HeapObject_4c555(
                    &raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                        this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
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
                    input,
                );
            let page_flags = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_WordPtrBitwiseAnd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_e1372(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(flags), ConstOrV_Word64_usize::new(MemoryChunk::kInSharedHeap.to_usize()));
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&type_.base.is_shared()) {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_e5514(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_WordPtrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_4379f(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(page_flags), ConstOrV_Word64_usize::new(0)), branch_hint::kNone), type_error, rt::zeroed!(__Cr_tuple_ae173));
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_42d87(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_WordPtrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_4379f(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(page_flags), ConstOrV_Word64_usize::new(0)), branch_hint::kNone), type_error, rt::zeroed!(__Cr_tuple_ae173));
            }
            // Wasm GC objects (structs/arrays) are currently never allocated in
            // read-only space. Verify this invariant to guard against future changes
            // where constant Wasm objects might be placed in RO space.
            // TSA_DCHECK is only usable in isolate-dependent code.
            if !PipelineData::isolate(Assembler_GraphVisitor_242c::data(WasmGraphBuilderBase::<
                Assembler_GraphVisitor_242c,
            >::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            )))
            .is_null()
            {}
        }
    }

    #[inline]
    pub unsafe fn turboshaft_UnwrapCustomMap_V_Object_cb7c3(this: *mut Self, wrapper: V<Object>) -> V<WasmCustomMap> {
        let custom_map = V::<WasmCustomMap>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_c8491(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, wrapper.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedPointer(), offset_of!(WasmCustomMapWrapper, wrapped_) as i32));
        custom_map
    }

    #[inline]
    pub unsafe fn turboshaft_BuildCheckIndexedStructOrArray_V_Object_CanonicalValueType_Label_Object_ref_La_2d4ba(
        this: *mut Self,
        mut input: V<Object>,
        type_: CanonicalValueType,
        done: *mut turboshaft_Label_6dde7<Object>,
        type_error: *mut turboshaft_Label_12b82,
    ) {
        let type_canonicalizer = GetTypeCanonicalizer();
        let is_descriptor = (*v8_flags.p()).wasm_merged_descriptors.to_bool()
            && TypeCanonicalizer::is_descriptor(type_canonicalizer, type_.ref_index());
        if is_descriptor {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_42d87(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_HasInstanceType_V_Object_InstanceType_SharedFlag_86244(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, input, instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)), branch_hint::kNone), type_error, rt::zeroed!(__Cr_tuple_ae173));
            input = V::<Object>::new_T::<WasmCustomMap>(Self::turboshaft_UnwrapCustomMap_V_Object_cb7c3(this, input));
        }
        let object_map = Self::turboshaft_LoadMap_V_Object_2fb8d(this, input);
        // Fetch the canonical-types array from isolate roots.
        let canonical_rtts = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_LoadRoot_5128_8a55d::<
            WeakFixedArray,
            1134,
        >(
            &raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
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
        );
        let cached_map = V::<Object>::Cast_T::<Any>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_3253d::<Any>(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<Object>::new_T::<WeakFixedArray>(canonical_rtts), &AccessBuilder::ForWeakFixedArraySlot(type_.ref_index().base.index as i32)));
        let supertype_rtt = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_BitcastWordPtrToTagged_Map_ConstOrV_Word64_usize_2126_223e1(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_WordPtrBitwiseAnd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_e1372(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_BitcastTaggedToWordPtr_V_Object_b5e4b(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, cached_map)), ConstOrV_Word64_usize::new(!kWeakHeapObjectMask))));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_c57a5::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_7d2cc(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(object_map), V::<MaybeObject>::new_T::<Map>(supertype_rtt)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(input));
        if type_.base.is_exact() {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_3a02c(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, type_error, rt::zeroed!(__Cr_tuple_ae173));
            return;
        }
        if !is_descriptor {
            let instance_type =
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_LoadInstanceTypeField_V_Map_b84b2(
                    &raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                        this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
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
                    object_map,
                );
            let mut expected_instance_type: InstanceType = 0;
            match type_.base.ref_type_kind() {
                ref_type_kind::kStruct => {
                    expected_instance_type = instance_types::WASM_STRUCT_TYPE;
                }
                ref_type_kind::kArray => {
                    expected_instance_type = instance_types::WASM_ARRAY_TYPE;
                }
                ref_type_kind::kCont | ref_type_kind::kFunction | ref_type_kind::kOther => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_42d87(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0acd2(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(expected_instance_type as u32)), branch_hint::kNone), type_error, rt::zeroed!(__Cr_tuple_ae173));
        }
        let rtt_depth = TypeCanonicalizer::GetSubtypingDepth_Slow(type_canonicalizer, type_.ref_index());
        let type_info = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_LoadWasmTypeInfo_V_Map_ae6ee(
            &raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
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
            object_map,
        );
        if rtt_depth as u32 >= kMinimumSupertypeArraySize {
            let supertypes_length = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_UntagSmi_V_Smi_1dea0(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<Smi>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_c8491(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, type_info.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedSigned(), offset_of!(WasmTypeInfo, supertypes_length_) as i32)));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_42d87(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_94b6d(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new(rtt_depth as u32), ConstOrV_Word32_u32::new_Word32(supertypes_length)), branch_hint::kNone), type_error, rt::zeroed!(__Cr_tuple_ae173));
        }
        let maybe_match = V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_c8491(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, type_info.base, LoadOp_Kind::TaggedBase().Immutable(), MemoryRepresentation::TaggedPointer(), WasmTypeInfo::kSupertypesOffset.wrapping_add(kTaggedSize.wrapping_mul(rtt_depth as i32))));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_c57a5::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_7d2cc(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(maybe_match), V::<MaybeObject>::new_T::<Map>(supertype_rtt)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(input));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_3a02c(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, type_error, rt::zeroed!(__Cr_tuple_ae173));
    }

    #[inline]
    pub unsafe fn turboshaft_BuildChangeTaggedToFloat32_V_Object_V_Context_OptionalV_EagerFrameState_5ebb0(
        this: *mut Self,
        value: V<Object>,
        context: V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<FloatWithBits<32>> {
        let _cmp = CmpEQImpl_bool_bool((*this).is_inlining_into_js_, caller_frame_state.base.base.valid());
        rt::check!(_cmp, V8_Fatal, c"is_inlining_into_js_ == caller_frame_state.valid()");
        rt::local!(result, ScopedVar_Float32_5e7f);
        ScopedVar_Float32_5e7f::turboshaft_ctor_WasmWrapperTSGraphBuilder_7f7d_ptr_ConstOrV_Flo_8fce1(
            result,
            this,
            ConstOrV_Float32_f32::new_Float32(V::<FloatWithBits<32>>::Invalid()),
        );
        let _result = rt::guard(result);
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_2384>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_5f689(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_03def(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_IsSmi_V_Object_3b22c(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, value), branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // TODO(dlehmann,wasm-runtime): If `ChangeInt32ToFloat32(x)` is exactly
                    // equivalent to `TruncateFloat64ToFloat32(ChangeInt32ToFloat64(x))`, we
                    // could `TruncateFloat64ToFloat32(BuildChangeTaggedToFloat64(x))` and
                    // get rid of this separate function, but I am not 100% sure whether that
                    // is a valid optimization so we conservatively keep it.
                    Var_Float32_76c0::turboshaft_op_assign_ConstOrV_Float32_f32_4030c(result as *mut Var_Float32_76c0, ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ChangeInt32ToFloat32_ConstOrV_Word32_u32_71783(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_UntagSmi_V_Smi_1dea0(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<Object>(value))))));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_904e7(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // A a shared wasm object could flow here, but we don't need to mark it as
                    // shared for TSAN purposes, because we already did so when it flowed into
                    // JS.
                    let map = Self::turboshaft_LoadMap_V_Object_2fb8d(this, value);
                    // TODO(thibaudm): Handle map packing.
                    let is_heap_number = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_IsHeapNumberMap_V_Object_f1945(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<Object>::new_T::<Map>(map));
                    if caller_frame_state.base.base.valid() {
                        // When inlining JS-to-Wasm wrappers, eagerly deopt for values that
                        // are not Smi or HeapNumber to avoid calling conversion builtins
                        // that may throw (crbug.com/498709150).
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_6a6f5(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, is_heap_number, caller_frame_state.value(), deoptimize_reason::kNotANumber, &FeedbackSource::new());
                        Var_Float32_76c0::turboshaft_op_assign_ConstOrV_Float32_f32_4030c(result as *mut Var_Float32_76c0, ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_TruncateFloat64ToFloat32_ConstOrV_Float64_f64_36629(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(Self::turboshaft_HeapNumberToFloat64_V_HeapNumber_0a088(this, V::<HeapNumber>::Cast_T::<Object>(value))))));
                    } else {
                        {
                            let mut state = rt::room!(
                                AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_2384>>
                            );
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_5f689(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_03def(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(is_heap_number, branch_hint::kTrue), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    Var_Float32_76c0::turboshaft_op_assign_ConstOrV_Float32_f32_4030c(result as *mut Var_Float32_76c0, ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_TruncateFloat64ToFloat32_ConstOrV_Float64_f64_36629(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(Self::turboshaft_HeapNumberToFloat64_V_HeapNumber_0a088(this, V::<HeapNumber>::Cast_T::<Object>(value))))));
                                } else if iteration == 1
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_904e7(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    Var_Float32_76c0::turboshaft_op_assign_ConstOrV_Float32_f32_4030c(result as *mut Var_Float32_76c0, ConstOrV_Float32_f32::new_Float32(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_TruncateFloat64ToFloat32_ConstOrV_Float64_f64_36629(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(Self::CallBuiltin_950d(this, builtin::WasmTaggedToFloat64, Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties), value, context)))));
                                }
                                if bound != 0 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_06275(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, &raw mut state);
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                    }
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_06275(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        Var_Float32_76c0::turboshaft_to_V_Float32_Float32_const_1055_7fb30(result as *const Var_Float32_76c0)
    }

    #[inline]
    pub unsafe fn turboshaft_BuildChangeTaggedToFloat64_V_Object_V_Context_OptionalV_EagerFrameState_64364(
        this: *mut Self,
        value: V<Object>,
        context: V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<FloatWithBits<64>> {
        let _cmp = CmpEQImpl_bool_bool((*this).is_inlining_into_js_, caller_frame_state.base.base.valid());
        rt::check!(_cmp, V8_Fatal, c"is_inlining_into_js_ == caller_frame_state.valid()");
        rt::local!(result, ScopedVar_Float64_c933);
        ScopedVar_Float64_c933::turboshaft_ctor_WasmWrapperTSGraphBuilder_7f7d_ptr_ConstOrV_Flo_66895(
            result,
            this,
            ConstOrV_Float64_f64::new_Float64(V::<FloatWithBits<64>>::Invalid()),
        );
        let _result = rt::guard(result);
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_2384>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_5f689(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_03def(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_IsSmi_V_Object_3b22c(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, value), branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var_Float64_2448::turboshaft_op_assign_ConstOrV_Float64_f64_618fb(result as *mut Var_Float64_2448, ConstOrV_Float64_f64::new_Float64(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ChangeInt32ToFloat64_ConstOrV_Word32_u32_18fe8(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_UntagSmi_V_Smi_1dea0(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<Object>(value))))));
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_904e7(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    // A a shared wasm object could flow here, but we don't need to mark it as
                    // shared for TSAN purposes, because we already did so when it flowed into
                    // JS.
                    let map = Self::turboshaft_LoadMap_V_Object_2fb8d(this, value);
                    // TODO(thibaudm): Handle map packing.
                    let is_heap_number = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_IsHeapNumberMap_V_Object_f1945(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<Object>::new_T::<Map>(map));
                    if caller_frame_state.base.base.valid() {
                        // When inlining JS-to-Wasm wrappers, eagerly deopt for values that
                        // are not Smi or HeapNumber to avoid calling conversion builtins
                        // that may throw (crbug.com/498709150).
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_6a6f5(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, is_heap_number, caller_frame_state.value(), deoptimize_reason::kNotANumber, &FeedbackSource::new());
                        Var_Float64_2448::turboshaft_op_assign_ConstOrV_Float64_f64_618fb(
                            result as *mut Var_Float64_2448,
                            ConstOrV_Float64_f64::new_Float64(Self::turboshaft_HeapNumberToFloat64_V_HeapNumber_0a088(
                                this,
                                V::<HeapNumber>::Cast_T::<Object>(value),
                            )),
                        );
                    } else {
                        {
                            let mut state = rt::room!(
                                AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_2384>>
                            );
                            let mut iteration: i32 = 0;
                            let mut bound = false as i32;
                            while iteration < 3 {
                                if iteration == 2 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_5f689(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, &raw mut state);
                                } else if iteration == 0
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_03def(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(is_heap_number, branch_hint::kTrue), &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    Var_Float64_2448::turboshaft_op_assign_ConstOrV_Float64_f64_618fb(
                                        result as *mut Var_Float64_2448,
                                        ConstOrV_Float64_f64::new_Float64(
                                            Self::turboshaft_HeapNumberToFloat64_V_HeapNumber_0a088(
                                                this,
                                                V::<HeapNumber>::Cast_T::<Object>(value),
                                            ),
                                        ),
                                    );
                                } else if iteration == 1
                                    && {
                                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_904e7(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                                        bound
                                    } != 0
                                {
                                    Var_Float64_2448::turboshaft_op_assign_ConstOrV_Float64_f64_618fb(
                                        result as *mut Var_Float64_2448,
                                        ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(
                                            Self::CallBuiltin_950d(
                                                this,
                                                builtin::WasmTaggedToFloat64,
                                                Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
                                                value,
                                                context,
                                            ),
                                        ),
                                    );
                                }
                                if bound != 0 {
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_06275(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, &raw mut state);
                                }
                                bound = false as i32;
                                iteration = iteration.wrapping_add(1);
                            }
                        }
                    }
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_06275(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        Var_Float64_2448::turboshaft_to_V_Float64_Float64_const_1055_6ce3e(result as *const Var_Float64_2448)
    }

    #[inline]
    pub unsafe fn turboshaft_BuildChangeTaggedToInt32_V_Object_V_Context_OptionalV_EagerFrameState_57293(
        this: *mut Self,
        value: V<Object>,
        context: V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> V<WordWithBits<32>> {
        let _cmp = CmpEQImpl_bool_bool((*this).is_inlining_into_js_, caller_frame_state.base.base.valid());
        rt::check!(_cmp, V8_Fatal, c"is_inlining_into_js_ == caller_frame_state.valid()");
        if (*this).is_inlining_into_js_ {
            // When inlining into JS, emit a "high-level" JS conversion to allow
            // further optimizations. These are lowered in the MachineLoweringPhase
            // in the JS pipeline.
            // Also, this makes sure we eagerly deopt for values that are not Smi or
            // HeapNumber to avoid calling conversion builtins that may throw
            // (crbug.com/498709150).
            return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_TruncateJSPrimitiveToWord32OrDeopt_V_JSPrimitive_V_EagerFrameState_JSPrimitiveKind_3dd8c(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<JSPrimitive>::Cast_T::<Object>(value), caller_frame_state.value(), convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kNumber, FeedbackSource::new());
        }
        // We expect most integers at runtime to be Smis, so it is important for
        // wrapper performance that Smi conversion be inlined.
        rt::local!(result, ScopedVar_Word32_bfb1);
        ScopedVar_Word32_bfb1::ctor_WasmWrapperTSGraphBuilder_7f7d_ptr_ConstOrV_Wor(
            result,
            this,
            ConstOrV_Word32_u32::new_Word32(V::<WordWithBits<32>>::Invalid()),
        );
        let _result = rt::guard(result);
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_2384>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_5f689(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_03def(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_IsSmi_V_Object_3b22c(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, value), branch_hint::kTrue), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var_Word32_1714::turboshaft_op_assign_ConstOrV_Word32_u32_ade17(
                        result as *mut Var_Word32_1714,
                        ConstOrV_Word32_u32::new_Word32(
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_UntagSmi_V_Smi_1dea0(
                                &raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                                    this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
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
                                V::<Smi>::Cast_T::<Object>(value),
                            ),
                        ),
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_BindElse_ControlFlowHelper_IfState_ptr_904e7(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    Var_Word32_1714::turboshaft_op_assign_ConstOrV_Word32_u32_ade17(
                        result as *mut Var_Word32_1714,
                        ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(Self::CallBuiltin_07ed(
                            this,
                            builtin::WasmTaggedNonSmiToInt32,
                            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoProperties),
                            value,
                            context,
                        )),
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_06275(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        Var_Word32_1714::turboshaft_to_V_Word32_Word32_const_1055_af200(result as *const Var_Word32_1714)
    }

    #[inline]
    pub unsafe fn turboshaft_BuildChangeBigIntToInt64_V_Object_V_Context_OptionalV_EagerFrameState_13468(
        this: *mut Self,
        input: V<Object>,
        context: V<Context>,
        caller_frame_state: OptionalV<EagerFrameState>,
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
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_DeoptimizeIfNot_V_Word32_V_EagerFrameState_DeoptimizeReason_Fee_6a6f5(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ObjectIsBigInt_V_Object_98cb0(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, input), caller_frame_state.value(), deoptimize_reason::kNotABigInt, &FeedbackSource::new());
        }
        let target: OpIndex = if Is64() {
            Self::turboshaft_GetTargetForBuiltinCall_Builtin_3c197(this, builtin::BigIntToI64).base
        } else {
            // On 32-bit platforms we already set the target to the
            // BigIntToI32Pair builtin here, so that we don't have to replace the
            // target in the int64-lowering.
            Self::turboshaft_GetTargetForBuiltinCall_Builtin_3c197(this, builtin::BigIntToI32Pair).base
        };
        // When inlining (caller_frame_state valid), the eager deopt above
        // guarantees the input is a BigInt, so the builtin cannot throw.
        // No frame state or lazy deopt needed for the call.
        // When not inlining, no frame state is available either.
        let call_descriptor = Self::GetBigIntToI64CallDescriptor(this, /* needs_frame_state= */ false);
        let ts_call_descriptor = TSCallDescriptor::Create(
            call_descriptor,
            if caller_frame_state.base.base.valid() {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false)
            } else {
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)
            },
            StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
            Assembler_GraphVisitor_242c::graph_zone(WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            )),
            std::ptr::null::<JSWasmCallParameters>(),
        );
        let mut call_args: [OpIndex; 2] = [input.base, context.base];
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Call_AnyOrNone_V_CallTarget_OptionalV_LazyFrameState_Vector_co_accb2(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<CallTarget>::new_OpIndex(target), OptionalV::<LazyFrameState>::new(), base_VectorOf_T_256_260ef::<OpIndex, 2>(&raw mut call_args).to_Vector_const_OpIndex_OpIndex(), ts_call_descriptor, OpEffects::new().CanCallAnything()).base
    }

    #[inline]
    pub unsafe fn turboshaft_FromJS_V_Object_V_Context_CanonicalValueType_OptionalV_0dca1(
        this: *mut Self,
        input: V<Object>,
        context: V<Context>,
        type_: CanonicalValueType,
        caller_frame_state: OptionalV<EagerFrameState>,
    ) -> OptionalOpIndex {
        if type_.base.is_numeric() {
            match type_.base.numeric_kind() {
                numeric_kind::kI32 => {
                    return OptionalOpIndex::new_OpIndex(
                        Self::turboshaft_BuildChangeTaggedToInt32_V_Object_V_Context_OptionalV_EagerFrameState_57293(
                            this,
                            input,
                            context,
                            caller_frame_state,
                        )
                        .base,
                    );
                }
                numeric_kind::kI64 => {
                    // i64 values can only come from BigInt.
                    return OptionalOpIndex::new_OpIndex(
                        Self::turboshaft_BuildChangeBigIntToInt64_V_Object_V_Context_OptionalV_EagerFrameState_13468(
                            this,
                            input,
                            context,
                            caller_frame_state,
                        ),
                    );
                }
                numeric_kind::kF32 => {
                    return OptionalOpIndex::new_OpIndex(
                        Self::turboshaft_BuildChangeTaggedToFloat32_V_Object_V_Context_OptionalV_EagerFrameState_5ebb0(
                            this,
                            input,
                            context,
                            caller_frame_state,
                        )
                        .base,
                    );
                }
                numeric_kind::kF64 => {
                    return OptionalOpIndex::new_OpIndex(
                        Self::turboshaft_BuildChangeTaggedToFloat64_V_Object_V_Context_OptionalV_EagerFrameState_64364(
                            this,
                            input,
                            context,
                            caller_frame_state,
                        )
                        .base,
                    );
                }
                numeric_kind::kS128 | numeric_kind::kI8 | numeric_kind::kI16 | numeric_kind::kF16 => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
        }
        // When inlining JS-to-Wasm wrappers, CanInlineJSToWasmCall() only
        // allows nullable, non-shared externref, so none of the paths below
        // that call runtime functions (which can throw) are reachable.
        // If CanInlineJSToWasmCall() is ever extended to allow more reference
        // types, the throwing paths would need a frame state to support
        // lazy deopt on throw.
        if kWasmExternRef.base.op_eq_CanonicalValueType(type_) {
            return OptionalOpIndex::new_OpIndex(input.base);
        }
        let mut want_extern = false;
        let mut want_any = false;
        let mut want_eq = false;
        let mut want_i31 = false;
        let mut want_struct = false;
        let mut want_array = false;
        let mut want_string = false;
        let mut want_none = false;
        let mut want_func = false;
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
                    // If this is reached, then IsJSCompatibleSignature() is too
                    // permissive.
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
            *(&raw mut t_1 as *mut OpIndex).add(1) =
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_SmiConstant_Tagged_Smi_dd49c(
                    &raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                        this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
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
                    Smi::FromInt(type_.base.raw_bit_field() as i32),
                )
                .base;
            let inputs = initializer_list::<OpIndex> { __begin_: &raw mut t_1 as *const OpIndex, __size_: 2 };
            return OptionalOpIndex::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_WasmCallRuntime_Zone_ptr_FunctionId_initializer_list_const_OpIn_4a96c(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, Assembler_GraphVisitor_242c::phase_zone(WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)), Runtime::kWasmJSToWasmObject, inputs, context, StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true)));
        }
        rt::local!(done, turboshaft_Label_6dde7<Object>);
        turboshaft_Label_6dde7::<Object>::ctor_Assembler_GraphVisitor_242c_ptr(
            done,
            WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            ),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        rt::local!(type_error, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_3c35(
            type_error,
            WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            ),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _type_error = rt::guard(type_error);
        rt::local!(runtime, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_3c35(
            runtime,
            WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            ),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _runtime = rt::guard(runtime);
        rt::local!(process_smi, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_3c35(
            process_smi,
            WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            ),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _process_smi = rt::guard(process_smi);
        rt::local!(process_heap_number, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_3c35(
            process_heap_number,
            WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            ),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _process_heap_number = rt::guard(process_heap_number);
        rt::local!(unwrap_custom_map, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_3c35(
            unwrap_custom_map,
            WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            ),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _unwrap_custom_map = rt::guard(unwrap_custom_map);
        rt::local!(check_sharedness, turboshaft_Label_6dde7<HeapObject>);
        turboshaft_Label_6dde7::<HeapObject>::ctor_Assembler_GraphVisitor_242c_ptr(
            check_sharedness,
            WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
            ),
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _check_sharedness = rt::guard(check_sharedness);
        // We could skip the Smi check when {want_none}, but that case is not
        // relevant for real-world performance.
        {
            let mut state = rt::room!(AssemblerOpInterface_ControlFlowHelper_IfState<ReducerBase<GraphEmitter_2384>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_EndIf_ControlFlowHelper_IfState_ptr_5f689(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_BindIf_ConditionWithHint_ControlFlowHelper_IfState_ptr_03def(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_IsSmi_V_Object_3b22c(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, input), branch_hint::kNone), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    if want_extern {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_75e1b::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(input));
                    } else if want_any || want_eq || want_i31 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_75e1b::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(input));
                    } else {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_3a02c(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, type_error, rt::zeroed!(__Cr_tuple_ae173));
                    }
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_FinishIfBlock_ControlFlowHelper_IfState_ptr_06275(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, &raw mut state);
                }
                bound = false as i32;
                iteration = iteration.wrapping_add(1);
            }
        }
        // For non-nullable target types, only perform explicit null checks if
        // they're not implicitly handled by the instance type check later.
        if type_.base.is_nullable() {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_c57a5::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_7d2cc(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(input), V::<MaybeObject>::new_T::<Null>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_LoadRoot_5128_8a55d::<Null, 2>(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base))), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(if type_.base.use_wasm_null() { V::<Object>::new_T::<WasmNull>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_LoadRoot_5128_8a55d::<WasmNull, 204>(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base)) } else { input }));
        } else if want_any || want_extern {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_e5514(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_7d2cc(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(input), V::<MaybeObject>::new_T::<Null>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_LoadRoot_5128_8a55d::<Null, 2>(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base))), branch_hint::kFalse), type_error, rt::zeroed!(__Cr_tuple_ae173));
        }
        if want_none {
            // Null values have already been handled, anything else fails.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_3a02c(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, type_error, rt::zeroed!(__Cr_tuple_ae173));
        } else if want_extern {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_75e1b::<
                HeapObject,
            >(
                &raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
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
                check_sharedness,
                &__Cr_tuple_39ed7::<V<HeapObject>>::__Cr_new_T_617_7c417(V::<HeapObject>::Cast_T::<Object>(input)),
            );
        } else if type_.base.has_index() {
            Self::turboshaft_BuildCheckIndexedStructOrArray_V_Object_CanonicalValueType_Label_Object_ref_La_2d4ba(
                this, input, type_, done, type_error,
            );
        } else {
            let map = Self::turboshaft_LoadMap_V_Object_2fb8d(this, input);
            let instance_type =
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_LoadInstanceTypeField_V_Map_b84b2(
                    &raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                        this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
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
                    map,
                );
            if want_string {
                let is_str = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_94b6d(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::FIRST_NONSTRING_TYPE as u32));
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_c57a5::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(is_str, branch_hint::kTrue), done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_7c417(input));
            }
            if want_struct || want_eq {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_c57a5::<HeapObject>(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0acd2(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::WASM_STRUCT_TYPE as u32)), branch_hint::kNone), check_sharedness, &__Cr_tuple_39ed7::<V<HeapObject>>::__Cr_new_T_617_7c417(V::<HeapObject>::Cast_T::<Object>(input)));
            }
            if want_array || want_eq {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_c57a5::<HeapObject>(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0acd2(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::WASM_ARRAY_TYPE as u32)), branch_hint::kNone), check_sharedness, &__Cr_tuple_39ed7::<V<HeapObject>>::__Cr_new_T_617_7c417(V::<HeapObject>::Cast_T::<Object>(input)));
            }
            if want_any || want_eq || want_i31 {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_e5514(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0acd2(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::HEAP_NUMBER_TYPE as u32)), branch_hint::kNone), process_heap_number, rt::zeroed!(__Cr_tuple_ae173));
            }
            if (*v8_flags.p()).wasm_merged_descriptors.to_bool() && (want_any || want_eq || want_struct) {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_e5514(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0acd2(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(instance_types::WASM_CUSTOM_MAP_WRAPPER_TYPE as u32)), branch_hint::kNone), unwrap_custom_map, rt::zeroed!(__Cr_tuple_ae173));
            }
            if want_any {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_75e1b::<HeapObject>(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, check_sharedness, &__Cr_tuple_39ed7::<V<HeapObject>>::__Cr_new_T_617_7c417(V::<HeapObject>::Cast_T::<Object>(input)));
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_3a02c(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, type_error, rt::zeroed!(__Cr_tuple_ae173));
            }
        }
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_88ae8(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, process_heap_number, SourceLocation::CurrentIfDebug());
        let is_bound_698 = __Cr_get_T_1102_891b9::<bool>(&raw mut parts);
        if *is_bound_698 {
            Self::turboshaft_CanonicalizeHeapNumber_V_HeapNumber_Label_Object_ref_9c82b(
                this,
                V::<HeapNumber>::Cast_T::<Object>(input),
                done,
            );
            if want_any {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_75e1b::<HeapObject>(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, check_sharedness, &__Cr_tuple_39ed7::<V<HeapObject>>::__Cr_new_T_617_7c417(V::<HeapObject>::Cast_T::<Object>(input)));
            } else {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_3a02c(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, type_error, rt::zeroed!(__Cr_tuple_ae173));
            }
        }
        let mut parts_2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_88ae8(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, unwrap_custom_map, SourceLocation::CurrentIfDebug());
        let is_bound_707 = __Cr_get_T_1102_891b9::<bool>(&raw mut parts_2);
        if *is_bound_707 {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_75e1b::<
                HeapObject,
            >(
                &raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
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
                check_sharedness,
                &__Cr_tuple_39ed7::<V<HeapObject>>::__Cr_new_T_617_128eb::<WasmCustomMap>(
                    Self::turboshaft_UnwrapCustomMap_V_Object_cb7c3(this, input),
                ),
            );
        }
        let mut parts_3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Bind_Label_HeapObject_Label_HeapObject_ref_SourceLocation_5684_bdc1f(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, check_sharedness, SourceLocation::CurrentIfDebug());
        let is_bound_711 = get_0_bool_V_HeapObject(&raw mut parts_3);
        let heap_obj = get_1_bool_V_HeapObject(&raw mut parts_3);
        if *is_bound_711 {
            if want_any || want_extern {
                if (*v8_flags.p()).wasm_shared.to_bool()
                    && *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&type_.base.is_shared())
                {
                    Self::turboshaft_EnsureObjectSharedness_V_HeapObject_Label_Object_ref_Label_ref_8144f(
                        this, *heap_obj, done, runtime,
                    );
                } else {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_75e1b::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<HeapObject>(*heap_obj));
                }
            } else {
                Self::turboshaft_CheckWasmObjectSharedness_V_HeapObject_CanonicalValueType_Label_ref_4bac1(
                    this, *heap_obj, type_, type_error,
                );
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_75e1b::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Object>>::__Cr_new_T_617_128eb::<HeapObject>(*heap_obj));
            }
        }
        let mut parts_4 = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_88ae8(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, runtime, SourceLocation::CurrentIfDebug());
        let is_bound_724 = __Cr_get_T_1102_891b9::<bool>(&raw mut parts_4);
        if *is_bound_724 {
            let mut t_5 = rt::room!([OpIndex; 2]);
            *(&raw mut t_5 as *mut OpIndex) = input.base;
            *(&raw mut t_5 as *mut OpIndex).add(1) =
                AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_SmiConstant_Tagged_Smi_dd49c(
                    &raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                        this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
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
                    Smi::FromInt(type_.base.raw_bit_field() as i32),
                )
                .base;
            let inputs = initializer_list::<OpIndex> { __begin_: &raw mut t_5 as *const OpIndex, __size_: 2 };
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_75e1b::<Object>(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<V<Object>>::new_OpIndex_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_WasmCallRuntime_Zone_ptr_FunctionId_initializer_list_const_OpIn_4a96c(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, Assembler_GraphVisitor_242c::phase_zone(WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)), Runtime::kWasmJSToWasmObject, inputs, context, StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true))));
        }
        let mut parts_5 = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_88ae8(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, type_error, SourceLocation::CurrentIfDebug());
        let is_bound_733 = __Cr_get_T_1102_891b9::<bool>(&raw mut parts_5);
        if *is_bound_733 {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_WasmCallRuntime_Zone_ptr_FunctionId_initializer_list_const_OpIn_4a96c(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, Assembler_GraphVisitor_242c::phase_zone(WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)), Runtime::kWasmThrowJSTypeError, initializer_list::<OpIndex>::new(), context, StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Unreachable_ab69e(
                &raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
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
            );
        }
        let mut parts_6 = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ControlFlowHelper_Bind_Label_Object_Label_Object_ref_SourceLocation_5684_472ab(&raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_Object(&raw mut parts_6);
        OptionalOpIndex::new_OpIndex((*result).base)
    }

    #[inline]
    pub unsafe fn turboshaft_LoadMap_V_Object_2fb8d(this: *mut Self, object: V<Object>) -> V<Map> {
        // TODO(thibaudm): Handle map packing.
        let map_word =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_LoadMapField_V_Object_SharedFlag_e5be3(
                &raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                    this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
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
                object,
                StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            );
        map_word
    }

    #[inline]
    pub unsafe fn turboshaft_LoadSharedFunctionInfo_V_Object_81d3d(
        this: *mut Self,
        js_function: V<Object>,
    ) -> V<SharedFunctionInfo> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_3253d::<
            SharedFunctionInfo,
        >(
            &raw mut (*WasmGraphBuilderBase::<Assembler_GraphVisitor_242c>::Asm(
                this as *mut WasmGraphBuilderBase<Assembler_GraphVisitor_242c>,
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
            js_function,
            &AccessBuilder::ForJSFunctionSharedFunctionInfo(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_675 {
    pub this_: *mut WasmWrapperTSGraphBuilder<Assembler_3cdf>,
    pub args: *mut base_Vector_02473<OpIndex>,
    pub arg_buffer: *mut V<WordWithBits<64>>,
}

impl WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_675 {
    #[inline]
    pub unsafe fn call(this: *const Self, index: usize, offset: i32) {
        let type_ = Signature::<CanonicalValueType>::GetParam(
            (*(*this).this_).sig_ as *const Signature<CanonicalValueType>,
            index,
        );
        // On-stack refs are uncompressed.
        let rep: MemoryRepresentation = if type_.base.is_ref() {
            MemoryRepresentation::AnyUncompressedTagged()
        } else {
            MemoryRepresentation::FromMachineType(type_.base.machine_type())
        };
        *(*(*this).args).op_index(index.wrapping_add(1)) = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadOffHeap_OpIndex_i32_MemoryRepresentation_d561f(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm((*this).this_ as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, (*(*this).arg_buffer).base, offset, rep);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_695 {
    pub this_: *mut WasmWrapperTSGraphBuilder<Assembler_3cdf>,
    pub result_buffer: *mut OpIndex,
    pub returns: *mut base_Vector_02473<OpIndex>,
}

impl WasmWrapperTSGraphBuilder_f352_BuildWasmStackEntryWrapper_Lambda_695 {
    #[inline]
    pub unsafe fn call(this: *const Self, index: usize, offset: i32) {
        let type_ = Signature::<CanonicalValueType>::GetReturn(
            (*(*this).this_).sig_ as *const Signature<CanonicalValueType>,
            index,
        );
        // On-stack refs are uncompressed.
        let rep: MemoryRepresentation = if type_.base.is_ref() {
            MemoryRepresentation::AnyUncompressedTagged()
        } else {
            MemoryRepresentation::FromMachineType(type_.base.machine_type())
        };
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_4614a(&raw mut (*WasmGraphBuilderBase::<Assembler_3cdf>::Asm((*this).this_ as *mut WasmGraphBuilderBase<Assembler_3cdf>)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, *(*this).result_buffer, *(*(*this).returns).op_index(index), rep, offset);
    }
}

pub unsafe fn GetBuiltinCallDescriptor(name: Builtin, zone: *mut Zone) -> *const TSCallDescriptor {
    let interface_descriptor = Builtins::CallInterfaceDescriptorFor(name);
    let call_desc = Linkage::GetStubCallDescriptor(
        /* zone */ zone,
        /* descriptor */ &raw const interface_descriptor,
        /* stack parameter count */ interface_descriptor.GetStackParameterCount(),
        Flags::<u32, u32>::base_new_T_a7beb(/* flags */ CallDescriptor::kNoFlags),
        Flags::<u8, u8>::base_new_T_a7beb(/* properties */ Operator::kNoProperties),
        stub_call_mode::kCallBuiltinPointer,
    ); // stub call mode
    TSCallDescriptor::Create(
        call_desc,
        StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false),
        StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
        zone,
        std::ptr::null::<JSWasmCallParameters>(),
    )
}

pub unsafe fn BuildWasmWrapper(
    data: *mut PipelineData,
    graph: *mut Graph,
    sig: *const CanonicalSig,
    wrapper_info: WrapperCompilationInfo,
    callable: DirectHandle<JSReceiver>,
) {
    rt::local!(zone, Zone);
    Zone::ctor(zone, PipelineData::allocator(data), c"BuildWasmWrapper".as_ptr());
    let _zone = rt::guard(zone);
    rt::local!(assembler, Assembler_3cdf);
    Assembler_3cdf::ctor(assembler, data, graph, graph, zone);
    let _assembler = rt::guard(assembler);
    rt::local!(builder, WasmWrapperTSGraphBuilder<Assembler_3cdf>);
    WasmWrapperTSGraphBuilder::<Assembler_3cdf>::ctor(
        builder,
        zone,
        assembler,
        sig,
        /* is_inlining_into_js */ false,
        __Cr_optional_15d95::<WasmInlinedFunctionData>::__Cr_new_0c043(),
    );
    match wrapper_info.code_kind {
        code_kind::JS_TO_WASM_FUNCTION => {
            WasmWrapperTSGraphBuilder::<Assembler_3cdf>::BuildJSToWasmWrapper(builder);
        }
        code_kind::WASM_TO_JS_FUNCTION => {
            if wrapper_info.import_kind == import_call_kind::kWasmToJSFastApi {
                WasmWrapperTSGraphBuilder::<Assembler_3cdf>::BuildJSFastApiCallWrapper(builder, callable);
                return;
            }
            WasmWrapperTSGraphBuilder::<Assembler_3cdf>::BuildWasmToJSWrapper(
                builder,
                wrapper_info.import_kind,
                wrapper_info.expected_arity,
                wrapper_info.suspend,
            );
        }
        code_kind::WASM_TO_CAPI_FUNCTION => {
            WasmWrapperTSGraphBuilder::<Assembler_3cdf>::BuildCapiCallWrapper(builder);
        }
        code_kind::C_WASM_ENTRY => {
            WasmWrapperTSGraphBuilder::<Assembler_3cdf>::BuildCWasmEntryWrapper(builder);
        }
        code_kind::WASM_STACK_ENTRY => {
            WasmWrapperTSGraphBuilder::<Assembler_3cdf>::BuildWasmStackEntryWrapper(builder);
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
    pub js_caller_frame_state: V<EagerFrameState>,
    pub shared_fct_info: Handle<SharedFunctionInfo>,
    pub call_pos: SourcePosition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmBodyInliningResult {
    pub success: bool,
    pub result: OptionalV<Any>,
}

impl WasmBodyInliningResult {
    #[inline]
    pub unsafe fn new() -> Self { Self { success: false, result: OptionalV::<Any>::Nullopt() } }

    #[inline]
    pub unsafe fn Failed() -> Self { Self { success: false, result: OptionalV::<Any>::Nullopt() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmWrapperTSGraphBuilder<Assembler> {
    pub base: WasmGraphBuilderBase<Assembler>,
    pub is_inlining_into_js_: bool,
    pub sig_: *const CanonicalSig,
    pub inlined_function_data_: __Cr_optional_15d95<WasmInlinedFunctionData>,
}

impl<Assembler: Copy> WasmWrapperTSGraphBuilder<Assembler> {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        assembler: *mut Assembler,
        sig: *const CanonicalSig,
        is_inlining_into_js: bool,
        inlined_function_data: __Cr_optional_15d95<WasmInlinedFunctionData>,
    ) {
        *(this as *mut WasmGraphBuilderBase<Assembler>) = WasmGraphBuilderBase::<Assembler>::new(zone, assembler);
        (*this).is_inlining_into_js_ = is_inlining_into_js;
        (*this).sig_ = sig;
        (*this).inlined_function_data_ = inlined_function_data;
    }

    #[inline]
    pub unsafe fn GetBigIntToI64CallDescriptor(this: *mut Self, needs_frame_state: bool) -> *mut CallDescriptor {
        WasmCallDescriptors::GetBigIntToI64Descriptor(WasmEngine::call_descriptors(GetWasmEngine()), needs_frame_state)
    }
}
