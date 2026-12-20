// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/fast-api-call-lowering-reducer.h

use crate::include::v8_fast_api_calls::{
    CFunctionInfo, CTypeInfo, CTypeInfo_Type, FastApiCallbackOptions, FastOneByteString,
    c_function_info_int64_representation, c_type_info_flags, c_type_info_type,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::initializer_list::initializer_list;
use crate::lib::tuple::{__Cr_get_T_1102_891b9, __Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::opaque::{CanThrowTag, LazyDeoptOnThrowTag, SharedFlagTag};
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::{SmallVector_OpIndex_16, base_kInlineSize_d7631};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{base_VectorOf_T_256_5c07f, base_Vector_d161b};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::SignatureBuilder_MachineSignature_MachineType;
use crate::src::common::globals::{
    allocation_type, branch_hint, kMaxSafeInteger, kMinSafeInteger, kTaggedAligned, stub_call_mode,
};
use crate::src::compiler::access_builder::AccessBuilder;
use crate::src::compiler::js_operator::JSWasmCallParameters;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, Assembler_3cdf, Assembler_GraphVisitor_bef9, ConditionWithHint, EmitProjectionReducer_06b8,
    GraphEmitter_79b1, GraphEmitter_f57e, ReducerBase, kUnknown, turboshaft_Label_12b82, turboshaft_Label_6dde7,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{
    BuiltinCallDescriptor_Descriptor, BuiltinCallDescriptor_WasmPropagateException,
};
use crate::src::compiler::turboshaft::call_descriptors_util::CallDescriptorBuilder_NoArguments;
use crate::src::compiler::turboshaft::index::{
    Any, CallTarget, ConstOrV_Float64_f64, ConstOrV_Word32_u32, ConstOrV_Word64_usize, FloatWithBits, LazyFrameState,
    None_, OpIndex, OptionalV, Tuple_Word64_Word32, UntaggedUnion, V, Word32Pair, WordWithBits,
};
use crate::src::compiler::turboshaft::operations::{
    FastApiCallOp, FastApiCallParameters, LoadOp_Kind, OpEffects, Operation, TSCallDescriptor, TryChangeOp,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::{
    MemoryRepresentation, RegisterRepresentation, op_eq_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducer_4c77;
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer_6c3f;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::compiler::write_barrier_kind::kMapWriteBarrier;
use crate::src::copies::lib::tuple::{
    get_1_bool_V_Float64, get_1_bool_V_HeapObject, get_1_bool_V_Word32, get_1_bool_V_Word64_1102,
};
use crate::src::execution::isolate_data_fields::isolate_field_id;
use crate::src::objects::contexts::Context;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::TheHole;
use crate::src::objects::instance_type::{kIsNotStringMask, kSeqOneByteStringTag, kStringRepresentationAndEncodingMask};
use crate::src::objects::js_objects::JSExternalObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Null, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::union::MaybeObject;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastApiCallLoweringReducer<Next> {
    pub base: Next,
}

impl FastApiCallLoweringReducer<VariableReducer<EmitProjectionReducer_06b8>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_90059(this: *mut Self) {
        VariableReducer::<EmitProjectionReducer_06b8>::turboshaft_ctor_ffdc0(
            this as *mut VariableReducer<EmitProjectionReducer_06b8>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_52ad0(this: *mut Self) {
        VariableReducer::<EmitProjectionReducer_06b8>::turboshaft_dtor_0502f(
            this as *mut VariableReducer<EmitProjectionReducer_06b8>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceFastApiCall_V_LazyFrameState_V_Object_V_Context_Vector_cons_361a9(
        this: *mut Self,
        frame_state: V<LazyFrameState>,
        data_argument: V<Object>,
        context: V<Context>,
        arguments: base_Vector_d161b<OpIndex>,
        parameters: *const FastApiCallParameters,
        out_reps: base_Vector_d161b<RegisterRepresentation>,
    ) -> OpIndex {
        PipelineData::set_graph_has_lowered_fast_api_calls(Assembler_3cdf::data(Self::Asm::<Assembler_3cdf>(this)));
        let c_function = (*parameters).c_function;
        let c_signature = (*parameters).c_signature();
        let c_arg_count = (*c_signature).ArgumentCount() as i32;
        rt::local!(handle_error, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_de0e(handle_error, this, kUnknown, SourceLocation::CurrentIfDebug());
        let _handle_error = rt::guard(handle_error);
        rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
        turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_FastApiCallLoweringReducer_e5ed_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        let result = VariableReducer::<EmitProjectionReducer_06b8>::NewVariable(
            &raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base,
            RegisterRepresentation::FromCTypeInfo(
                *CFunctionInfo::ReturnInfo(c_signature),
                (*c_signature).GetInt64Representation(),
            )
            .base,
        );
        let callee =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ExternalConstant_ExternalReference_9fd1e(
                &raw mut (*Self::Asm::<Assembler_3cdf>(this))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ExternalReference::Create_usize(c_function.address, ExternalReference::FAST_C_CALL),
            );
        rt::local!(args, SmallVector_OpIndex_16);
        SmallVector_OpIndex_16::ctor::<{ base_kInlineSize_d7631 }>(args);
        let _args = rt::guard(args);
        for i in 0..c_arg_count {
            let type_ = *CFunctionInfo::ArgumentInfo(c_signature, i as u32);
            SmallVector_OpIndex_16::push_back(
                args,
                Self::turboshaft_AdaptFastCallArgument_OpIndex_CTypeInfo_Label_ref_9c99a(
                    this,
                    *arguments.op_index(i as usize),
                    type_,
                    handle_error,
                ),
            );
        }
        // While adapting the arguments, we might have noticed an inconsistency that
        // lead to unconditionally jumping to {handle_error}. If this happens, then
        // we don't emit the call.
        if !Assembler_3cdf::generating_unreachable_operations(Self::Asm::<Assembler_3cdf>(this)) {
            let mut builder = SignatureBuilder_MachineSignature_MachineType::new(
                Assembler_3cdf::graph_zone(Self::Asm::<Assembler_3cdf>(this)),
                1,
                c_arg_count.wrapping_add(if (*c_signature).HasOptions() { 1 } else { 0 }) as usize,
            );
            SignatureBuilder_MachineSignature_MachineType::AddReturn(
                &raw mut builder,
                MachineType::TypeForCType(*CFunctionInfo::ReturnInfo(c_signature)),
            );
            for i in 0..c_arg_count {
                let type_ = *CFunctionInfo::ArgumentInfo(c_signature, i as u32);
                let machine_type = MachineType::TypeForCType(type_);
                SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, machine_type);
            }
            let mut stack_slot = OpIndex::new();
            if (*c_signature).HasOptions() {
                let kAlign = align_of::<FastApiCallbackOptions>() as i32;
                let kSize = size_of::<FastApiCallbackOptions>() as i32;
                // If this check fails, you've probably added new fields to
                // v8::FastApiCallbackOptions, which means you'll need to write code
                // that initializes and reads from them too.
                stack_slot =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_StackSlot_i32_i32_bool_e656b(
                        &raw mut (*Self::Asm::<Assembler_3cdf>(this))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        kSize,
                        kAlign,
                        false,
                    )
                    .base;
                // isolate
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_4614a(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, stack_slot, AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ExternalConstant_ExternalReference_9fd1e(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ExternalReference::isolate_address()), MemoryRepresentation::UintPtr(), offset_of!(FastApiCallbackOptions, isolate) as i32);
                // data = data_argument
                let data_argument_to_pass = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_AdaptLocalArgument_V_Object_430f2(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, data_argument).base;
                let data_offset: usize = offset_of!(FastApiCallbackOptions, data_);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_4614a(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, stack_slot, data_argument_to_pass, MemoryRepresentation::UintPtr(), data_offset as i32);
                SmallVector_OpIndex_16::push_back(args, stack_slot);
                SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, MachineType::Pointer());
            }
            // Build the actual call.
            // For Wasm Fast API Call wrappers, we don't have a frame state, and
            // avoid the need for it by calling the WasmPropagateException builtin
            // below.
            let call_descriptor = TSCallDescriptor::Create(
                Linkage::GetSimplifiedCDescriptor(
                    Assembler_3cdf::graph_zone(Self::Asm::<Assembler_3cdf>(this)),
                    SignatureBuilder_MachineSignature_MachineType::Get(&raw const builder),
                    Flags::<u32, u32>::base_new_T_a7beb(if frame_state.base.valid() {
                        CallDescriptor::kNeedsFrameState
                    } else {
                        CallDescriptor::kNoFlags
                    }),
                    Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
                ),
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true),
                StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
                Assembler_3cdf::graph_zone(Self::Asm::<Assembler_3cdf>(this)),
                std::ptr::null::<JSWasmCallParameters>(),
            );
            let c_call_result = Self::turboshaft_WrapFastCall_TSCallDescriptor_ptr_OpIndex_V_LazyFrameState_V_971ad(
                this,
                call_descriptor,
                callee,
                frame_state,
                context,
                base_VectorOf_T_256_5c07f::<OpIndex, 16, 64>(args).to_Vector_const_OpIndex_OpIndex(),
            );
            rt::local!(trigger_exception, turboshaft_Label_12b82);
            turboshaft_Label_12b82::ctor_de0e(trigger_exception, this, kUnknown, SourceLocation::CurrentIfDebug());
            let _trigger_exception = rt::guard(trigger_exception);
            let exception = V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_ddcd4(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_IsolateField_IsolateFieldId_34d1b(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, isolate_field_id::kException), LoadOp_Kind::RawAligned(), MemoryRepresentation::AnyUncompressedTagged(), 0));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_048bf(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_f91f2(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(exception), V::<MaybeObject>::new_T::<TheHole>(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadRoot_5128_aa99b::<TheHole, 1>(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base))), branch_hint::kTrue), trigger_exception, rt::zeroed!(__Cr_tuple_ae173));
            let fast_call_result =
                Self::turboshaft_ConvertReturnValue_CFunctionInfo_ptr_OpIndex_17003(this, c_signature, c_call_result);
            VariableReducer::<EmitProjectionReducer_06b8>::turboshaft_SetVariable_Variable_OpIndex_69c7e(
                &raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base,
                result,
                fast_call_result.base,
            );
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__2fec7(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_T_617_96fd7(FastApiCallOp::kSuccessValue));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_252b1(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, trigger_exception, SourceLocation::CurrentIfDebug());
            if frame_state.base.valid() {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_CallRuntime_PropagateException_OptionalV_LazyFrameState_V_Context_NoArguments__06857(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state), context, &CallDescriptorBuilder_NoArguments { _empty: 0 }, StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false));
            } else {
                let propagate_exception_builtin =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_SmiConstant_Tagged_Smi_378bb(
                        &raw mut (*Self::Asm::<Assembler_3cdf>(this))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        Smi::FromInt(BuiltinCallDescriptor_WasmPropagateException::kFunction),
                    )
                    .base;
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Call_V_CallTarget_OptionalV_LazyFrameState_Vector_co_a8e79::<UntaggedUnion<Any, None_>>(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<CallTarget>::new_OpIndex(propagate_exception_builtin), OptionalV::<LazyFrameState>::new_OpIndex(OpIndex::Invalid()), base_Vector_d161b::<OpIndex>::new(), BuiltinCallDescriptor_Descriptor::<BuiltinCallDescriptor_WasmPropagateException>::deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_36dc0(stub_call_mode::kCallBuiltinPointer, Assembler_3cdf::graph_zone(Self::Asm::<Assembler_3cdf>(this)), StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false), false), BuiltinCallDescriptor_WasmPropagateException::kEffects);
            }
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Unreachable_1a77a(
                &raw mut (*Self::Asm::<Assembler_3cdf>(this))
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
        let mut parts_2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_252b1(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, handle_error, SourceLocation::CurrentIfDebug());
        let is_bound_147 = __Cr_get_T_1102_891b9::<bool>(&raw mut parts_2);
        if *is_bound_147 {
            VariableReducer::<EmitProjectionReducer_06b8>::turboshaft_SetVariable_Variable_OpIndex_69c7e(
                &raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base,
                result,
                Self::turboshaft_DefaultReturnValue_CFunctionInfo_ptr_db989(this, c_signature).base,
            );
            // We pass Tagged<Smi>(0) as the value here, although this should never be
            // visible when calling code reacts to `kFailureValue` properly.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__2fec7(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_T_617_96fd7(FastApiCallOp::kFailureValue));
        }
        let mut parts_3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_17dbb(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let state = get_1_bool_V_Word32(&raw mut parts_3);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_MakeTuple_OpIndex_OpIndex_9a8f0(
            &raw mut (*Self::Asm::<Assembler_3cdf>(this))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            (*state).base,
            VariableReducer::<EmitProjectionReducer_06b8>::GetVariable(
                &raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base,
                result,
            ),
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_Checked_Word32_V_Word32Pair_Label_ref_160_c303b(
        this: *mut Self,
        result: V<Word32Pair>,
        otherwise: *mut turboshaft_Label_12b82,
    ) -> V<WordWithBits<32>> {
        let result_state = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Projection_T_4349_c9005::<
            32,
            WordWithBits<32>,
            1,
        >(
            &raw mut (*Self::Asm::<Assembler_3cdf>(this))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            result,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_048bf(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ac3e0(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(result_state), ConstOrV_Word32_u32::new(TryChangeOp::kSuccessValue)), branch_hint::kNone), otherwise, rt::zeroed!(__Cr_tuple_ae173));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Projection_T_4349_c9005::<
            32,
            WordWithBits<32>,
            0,
        >(
            &raw mut (*Self::Asm::<Assembler_3cdf>(this))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            result,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Checked_Word64_V_Tuple_Word64_Word32_Label_ref_160_668aa(
        this: *mut Self,
        result: V<Tuple_Word64_Word32>,
        otherwise: *mut turboshaft_Label_12b82,
    ) -> V<WordWithBits<64>> {
        let result_state = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Projection_T_4349_c9005::<
            64,
            WordWithBits<32>,
            1,
        >(
            &raw mut (*Self::Asm::<Assembler_3cdf>(this))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            result,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_048bf(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ac3e0(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(result_state), ConstOrV_Word32_u32::new(TryChangeOp::kSuccessValue)), branch_hint::kNone), otherwise, rt::zeroed!(__Cr_tuple_ae173));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Projection_0_Word64_Word32_V_Tuple_Word64_Word32_4349_53af0(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, result)
    }

    #[inline]
    pub unsafe fn turboshaft_AdaptFastCallArgument_OpIndex_CTypeInfo_Label_ref_9c99a(
        this: *mut Self,
        argument: OpIndex,
        arg_type: CTypeInfo,
        handle_error: *mut turboshaft_Label_12b82,
    ) -> OpIndex {
        let flags = arg_type.GetFlags();
        if (flags & c_type_info_flags::kEnforceRangeBit) != 0 {
            match arg_type.GetType() {
                c_type_info_type::kInt32 => {
                    let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_TryTruncateFloat64ToInt32_V_Float64_90c75(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<FloatWithBits<64>>::new_OpIndex(argument));
                    Self::turboshaft_Checked_Word32_V_Word32Pair_Label_ref_160_c303b(this, result, handle_error).base
                }
                c_type_info_type::kUint32 => {
                    let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_TryTruncateFloat64ToUint32_V_Float64_733f1(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<FloatWithBits<64>>::new_OpIndex(argument));
                    Self::turboshaft_Checked_Word32_V_Word32Pair_Label_ref_160_c303b(this, result, handle_error).base
                }
                c_type_info_type::kInt64 => {
                    let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_TryTruncateFloat64ToInt64_V_Float64_7083f(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<FloatWithBits<64>>::new_OpIndex(argument));
                    Self::turboshaft_Checked_Word64_V_Tuple_Word64_Word32_Label_ref_160_668aa(
                        this,
                        result,
                        handle_error,
                    )
                    .base
                }
                c_type_info_type::kUint64 => {
                    let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_TryTruncateFloat64ToUint64_V_Float64_a23a8(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<FloatWithBits<64>>::new_OpIndex(argument));
                    Self::turboshaft_Checked_Word64_V_Tuple_Word64_Word32_Label_ref_160_668aa(
                        this,
                        result,
                        handle_error,
                    )
                    .base
                }
                _ => {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_eb6c0(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, handle_error, rt::zeroed!(__Cr_tuple_ae173));
                    argument
                }
            }
        } else if (flags & c_type_info_flags::kClampBit) != 0 {
            Self::turboshaft_ClampFastCallArgument_V_Float64_Type_80909(
                this,
                V::<FloatWithBits<64>>::new_OpIndex(argument),
                arg_type.GetType(),
            )
        } else {
            match arg_type.GetType() {
                c_type_info_type::kV8Value => AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_AdaptLocalArgument_V_Object_430f2(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(argument)).base,
                c_type_info_type::kFloat32 => {
                    // When Wasm performs a Fast API Call, it'll provide a float32 value.
                    // Only JavaScript needs a truncation here.
                    if op_eq_MaybeRegisterRepresentation((*Operation::outputs_rep(Assembler_3cdf::Get(Self::Asm::<Assembler_3cdf>(this), argument)).op_index(0)).base, RegisterRepresentation::Float32().base) {
                        if (flags & c_type_info_flags::kIsRestrictedBit) != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_048bf(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Float32IsFinite_V_Float32_74de8(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<FloatWithBits<32>>::new_OpIndex(argument)), branch_hint::kNone), handle_error, rt::zeroed!(__Cr_tuple_ae173));
                        }
                        return argument;
                    }
                    let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_TruncateFloat64ToFloat32_ConstOrV_Float64_f64_408a9(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(argument));
                    if (flags & c_type_info_flags::kIsRestrictedBit) != 0 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_048bf(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Float32IsFinite_V_Float32_74de8(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, result), branch_hint::kNone), handle_error, rt::zeroed!(__Cr_tuple_ae173));
                    }
                    result.base
                }
                c_type_info_type::kFloat64 => {
                    if (flags & c_type_info_flags::kIsRestrictedBit) != 0 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_048bf(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Float64IsFinite_V_Float64_1a450(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<FloatWithBits<64>>::new_OpIndex(argument)), branch_hint::kNone), handle_error, rt::zeroed!(__Cr_tuple_ae173));
                    }
                    argument
                }
                c_type_info_type::kPointer => {
                    // Check that the value is a HeapObject.
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_4f269(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ObjectIsSmi_V_Object_bfb43(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(argument)), branch_hint::kNone), handle_error, rt::zeroed!(__Cr_tuple_ae173));
                    rt::local!(done, turboshaft_Label_6dde7<WordWithBits<64>>);
                    turboshaft_Label_6dde7::<WordWithBits<64>>::ctor_FastApiCallLoweringReducer_e5ed_ptr(done, this, kUnknown, SourceLocation::CurrentIfDebug());
                    let _done = rt::guard(done);
                    // Check if the value is null.
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word64_ConditionWithHint_Label_Word64_ref_tuple_ConstO_651e0(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_f91f2(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<MaybeObject>::new_OpIndex(argument), V::<MaybeObject>::new_T::<Null>(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadRoot_5128_aa99b::<Null, 2>(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base))), branch_hint::kFalse), done, &__Cr_tuple_39ed7::<ConstOrV_Word64_usize>::__Cr_new_i32_0_i32_ref_617_be645(0));
                    // Check that the value is a JSExternalObject.
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_048bf(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_f91f2(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadMapField_V_Object_SharedFlag_91f50(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(argument), StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadRoot_5128_aa99b::<Map, 1028>(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base))), branch_hint::kNone), handle_error, rt::zeroed!(__Cr_tuple_ae173));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Goto_Label_Word64_Label_Word64_ref_tuple_ConstOrV_Word64_usize_re_a7d57(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word64_usize>::new_V_Word64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_225cd::<WordWithBits<64>>(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<Object>::new_T::<HeapObject>(V::<HeapObject>::Cast(argument)), &AccessBuilder::ForJSExternalObjectValue())));
                    let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Bind_Label_Word64_Label_Word64_ref_SourceLocation_5684_62079(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                    let result = get_1_bool_V_Word64_1102(&raw mut parts);
                    (*result).base
                }
                c_type_info_type::kSeqOneByteString => {
                    // Check that the value is a HeapObject.
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_4f269(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ObjectIsSmi_V_Object_bfb43(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(argument)), branch_hint::kNone), handle_error, rt::zeroed!(__Cr_tuple_ae173));
                    let argument_obj = V::<HeapObject>::Cast(argument);
                    let map = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadMapField_V_Object_SharedFlag_91f50(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<Object>::new_T::<HeapObject>(argument_obj), StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                    let instance_type = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadInstanceTypeField_V_Map_53918(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, map);
                    let encoding = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_d49af(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(kIsNotStringMask | kStringRepresentationAndEncodingMask));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_048bf(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ac3e0(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(encoding), ConstOrV_Word32_u32::new(kSeqOneByteStringTag)), branch_hint::kNone), handle_error, rt::zeroed!(__Cr_tuple_ae173));
                    let length_in_bytes = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_225cd::<WordWithBits<64>>(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<Object>::new_T::<HeapObject>(argument_obj), &AccessBuilder::ForStringLength());
                    let data_ptr = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_GetElementStartPointer_HeapObject_V_HeapObject_ElementAccess_ref_3389_c106b(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, argument_obj, &AccessBuilder::ForSeqOneByteStringCharacter());
                    let kAlign = align_of::<FastOneByteString>() as i32;
                    let kSize = size_of::<FastOneByteString>() as i32;
                    let stack_slot = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_StackSlot_i32_i32_bool_e656b(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, kSize, kAlign, false).base;
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_4614a(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, stack_slot, data_ptr.base, MemoryRepresentation::UintPtr(), 0);
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_4614a(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, stack_slot, length_in_bytes.base, MemoryRepresentation::Uint32(), size_of::<usize>() as i32);
                    stack_slot
                }
                _ => argument,
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ClampFastCallArgument_V_Float64_Type_80909(
        this: *mut Self,
        argument: V<FloatWithBits<64>>,
        scalar_type: CTypeInfo_Type,
    ) -> OpIndex {
        let min: f64;
        let max: f64;
        match scalar_type {
            c_type_info_type::kInt32 => {
                min = i32::MIN as f64;
                max = i32::MAX as f64;
            }
            c_type_info_type::kUint32 => {
                min = 0.0;
                max = u32::MAX as f64;
            }
            c_type_info_type::kInt64 => {
                min = kMinSafeInteger;
                max = kMaxSafeInteger;
            }
            c_type_info_type::kUint64 => {
                min = 0.0;
                max = kMaxSafeInteger;
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        let clamped = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Conditional_Float64_Float64_ConstOrV_Word32_u32_V_Float64_V_Float64_BranchH_7ef1d(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_91b34(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(min), ConstOrV_Float64_f64::new_Float64(argument))), AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Conditional_Float64_Float64_ConstOrV_Word32_u32_V_Float64_V_Float64_BranchH_7ef1d(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_91b34(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(argument), ConstOrV_Float64_f64::new(max))), argument, AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Float64Constant_f64_0b715(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, max), branch_hint::kNone), AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Float64Constant_f64_0b715(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, min), branch_hint::kNone);
        rt::local!(done, turboshaft_Label_6dde7<FloatWithBits<64>>);
        turboshaft_Label_6dde7::<FloatWithBits<64>>::ctor_FastApiCallLoweringReducer_e5ed_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        let rounded = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Float64RoundTiesEven_ConstOrV_Float64_f64_95838(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(clamped));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIf_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_31d68(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Float64IsNaN_V_Float64_a634a(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, rounded), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::__Cr_new_T_617_96fd7(0.0));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_75fde(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(rounded));
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Bind_Label_Float64_Label_Float64_ref_SourceLocation_5684_d2238(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let rounded_result = get_1_bool_V_Float64(&raw mut parts);
        match scalar_type {
            c_type_info_type::kInt32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ReversibleFloat64ToInt32_ConstOrV_Float64_f64_43b05(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(*rounded_result)).base,
            c_type_info_type::kUint32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ReversibleFloat64ToUint32_ConstOrV_Float64_f64_79024(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(*rounded_result)).base,
            c_type_info_type::kInt64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ReversibleFloat64ToInt64_ConstOrV_Float64_f64_62ba5(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(*rounded_result)).base,
            c_type_info_type::kUint64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ReversibleFloat64ToUint64_ConstOrV_Float64_f64_11716(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(*rounded_result)).base,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn turboshaft_DefaultReturnValue_CFunctionInfo_ptr_db989(
        this: *mut Self,
        c_signature: *const CFunctionInfo,
    ) -> V<Any> {
        match (*CFunctionInfo::ReturnInfo(c_signature)).GetType() {
            c_type_info_type::kVoid => {
                return V::<Any>::new_T::<Undefined>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadRoot_5128_aa99b::<
                        Undefined,
                        0,
                    >(
                        &raw mut (*Self::Asm::<Assembler_3cdf>(this))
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
            c_type_info_type::kBool | c_type_info_type::kInt32 | c_type_info_type::kUint32 => {
                return V::<Any>::new_T::<WordWithBits<32>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Word32Constant_i32_13a2b(
                        &raw mut (*Self::Asm::<Assembler_3cdf>(this))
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
                );
            }
            c_type_info_type::kInt64 | c_type_info_type::kUint64 => {
                let repr = (*c_signature).GetInt64Representation();
                if repr == c_function_info_int64_representation::kBigInt {
                    return V::<Any>::new_T::<WordWithBits<64>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Word64Constant_isize_0d743(
                            &raw mut (*Self::Asm::<Assembler_3cdf>(this))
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
                    );
                }
                return V::<Any>::new_T::<FloatWithBits<64>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Float64Constant_f64_0b715(
                        &raw mut (*Self::Asm::<Assembler_3cdf>(this))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        0.0,
                    ),
                );
            }
            c_type_info_type::kFloat32 => {
                return V::<Any>::new_T::<FloatWithBits<32>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Float32Constant_f32_1ad3d(
                        &raw mut (*Self::Asm::<Assembler_3cdf>(this))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        0.0,
                    ),
                );
            }
            c_type_info_type::kFloat64 => {
                return V::<Any>::new_T::<FloatWithBits<64>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Float64Constant_f64_0b715(
                        &raw mut (*Self::Asm::<Assembler_3cdf>(this))
                            .base_SelectLoweringReducer_a2e4
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        0.0,
                    ),
                );
            }
            c_type_info_type::kPointer => {
                return V::<Any>::new_T::<Undefined>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadRoot_5128_aa99b::<
                        Undefined,
                        0,
                    >(
                        &raw mut (*Self::Asm::<Assembler_3cdf>(this))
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
            c_type_info_type::kAny
            | c_type_info_type::kSeqOneByteString
            | c_type_info_type::kV8Value
            | c_type_info_type::kApiObject
            | c_type_info_type::kUint8 => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_ConvertReturnValue_CFunctionInfo_ptr_OpIndex_17003(
        this: *mut Self,
        c_signature: *const CFunctionInfo,
        result: OpIndex,
    ) -> V<Any> {
        match (*CFunctionInfo::ReturnInfo(c_signature)).GetType() {
            c_type_info_type::kVoid => return V::<Any>::new_T::<Undefined>(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadRoot_5128_aa99b::<Undefined, 0>(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base)),
            c_type_info_type::kBool => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_d49af(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(result), ConstOrV_Word32_u32::new(0xFF))),
            c_type_info_type::kInt32 | c_type_info_type::kUint32 | c_type_info_type::kFloat32 | c_type_info_type::kFloat64 => return V::<Any>::new_OpIndex(result),
            c_type_info_type::kInt64 => {
                let repr = (*c_signature).GetInt64Representation();
                if repr == c_function_info_int64_representation::kBigInt {
                    return V::<Any>::new_OpIndex(result);
                }
                return V::<Any>::new_T::<FloatWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ChangeInt64ToFloat64_ConstOrV_Word64_usize_72a22(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(result)));
            }
            c_type_info_type::kUint64 => {
                let repr = (*c_signature).GetInt64Representation();
                if repr == c_function_info_int64_representation::kBigInt {
                    return V::<Any>::new_OpIndex(result);
                }
                return V::<Any>::new_T::<FloatWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ChangeUint64ToFloat64_ConstOrV_Word64_usize_44d63(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(result)));
            }
            c_type_info_type::kPointer => return V::<Any>::new_T::<HeapObject>(Self::turboshaft_BuildAllocateJSExternalObject_V_Word64_0d818(this, V::<WordWithBits<64>>::new_OpIndex(result))),
            c_type_info_type::kAny | c_type_info_type::kSeqOneByteString | c_type_info_type::kV8Value | c_type_info_type::kApiObject | c_type_info_type::kUint8 => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_BuildAllocateJSExternalObject_V_Word64_0d818(
        this: *mut Self,
        pointer: V<WordWithBits<64>>,
    ) -> V<HeapObject> {
        rt::local!(done, turboshaft_Label_6dde7<HeapObject>);
        turboshaft_Label_6dde7::<HeapObject>::ctor_FastApiCallLoweringReducer_e5ed_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        // Check if the pointer is a null pointer.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_66f61::<HeapObject>(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_WordPtrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_f807b(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(pointer), ConstOrV_Word64_usize::new(0)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<HeapObject>>::__Cr_new_T_617_128eb::<Null>(AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadRoot_5128_aa99b::<Null, 2>(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base)));
        let mut external = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Allocate_HeapObject_ConstOrV_Word64_usize_AllocationType_Allocation_256c9(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new(size_of::<JSExternalObject>()), allocation_type::kYoung, kTaggedAligned);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::InitializeField_HeapObject(
            &raw mut (*Self::Asm::<Assembler_3cdf>(this))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            &raw mut external,
            &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)),
            V::<Any>::new_T::<Map>(
                AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadRoot_5128_aa99b::<Map, 1028>(
                    &raw mut (*Self::Asm::<Assembler_3cdf>(this))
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
        let empty_fixed_array =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_LoadRoot_5128_aa99b::<FixedArray, 27>(
                &raw mut (*Self::Asm::<Assembler_3cdf>(this))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
            );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::InitializeField_HeapObject(
            &raw mut (*Self::Asm::<Assembler_3cdf>(this))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            &raw mut external,
            &AccessBuilder::ForJSObjectPropertiesOrHash(),
            V::<Any>::new_T::<FixedArray>(empty_fixed_array),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::InitializeField_HeapObject(
            &raw mut (*Self::Asm::<Assembler_3cdf>(this))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            &raw mut external,
            &AccessBuilder::ForJSObjectElements(),
            V::<Any>::new_T::<FixedArray>(empty_fixed_array),
        );
        let isolate_ptr =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ExternalConstant_ExternalReference_9fd1e(
                &raw mut (*Self::Asm::<Assembler_3cdf>(this))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ExternalReference::isolate_address(),
            );
        let mut builder = SignatureBuilder_MachineSignature_MachineType::new(
            Assembler_3cdf::graph_zone(Self::Asm::<Assembler_3cdf>(this)),
            1,
            2,
        );
        SignatureBuilder_MachineSignature_MachineType::AddReturn(&raw mut builder, MachineType::Uint32());
        SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, MachineType::Pointer());
        SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, MachineType::Pointer());
        let allocate_and_initialize_young_external_pointer_table_entry =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ExternalConstant_ExternalReference_9fd1e(
                &raw mut (*Self::Asm::<Assembler_3cdf>(this))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ExternalReference::allocate_and_initialize_young_external_pointer_table_entry(),
            );
        let call_descriptor = Linkage::GetSimplifiedCDescriptor(
            Assembler_3cdf::graph_zone(Self::Asm::<Assembler_3cdf>(this)),
            SignatureBuilder_MachineSignature_MachineType::Get(&raw const builder),
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
        );
        let handle = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Call_V_CallTarget_initializer_list_OpIndex_TSCallDes_b33b7::<UntaggedUnion<Any, None_>>(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<CallTarget>::new_OpIndex(allocate_and_initialize_young_external_pointer_table_entry), initializer_list::<OpIndex> { __begin_: &[isolate_ptr, pointer.base] as *const [OpIndex; 2] as *const OpIndex, __size_: 2 }, TSCallDescriptor::Create(call_descriptor, StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false), StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false), Assembler_3cdf::graph_zone(Self::Asm::<Assembler_3cdf>(this)), std::ptr::null::<JSWasmCallParameters>()), OpEffects::new().CanCallAnything()).base;
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::InitializeField_HeapObject(
            &raw mut (*Self::Asm::<Assembler_3cdf>(this))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            &raw mut external,
            &AccessBuilder::ForJSExternalObjectPointerHandle(),
            V::<Any>::new_OpIndex(handle),
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_328b1::<
            HeapObject,
        >(
            &raw mut (*Self::Asm::<Assembler_3cdf>(this))
                .base_SelectLoweringReducer_a2e4
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            done,
            &__Cr_tuple_39ed7::<V<HeapObject>>::__Cr_new_T_617_7c417(AssemblerOpInterface::<
                ReducerBase<GraphEmitter_79b1>,
            >::FinishInitialization::<HeapObject>(
                &raw mut (*Self::Asm::<Assembler_3cdf>(this))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                &raw mut external,
            )),
        );
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_ControlFlowHelper_Bind_Label_HeapObject_Label_HeapObject_ref_SourceLocation_5684_1f1b9(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_HeapObject(&raw mut parts);
        *result
    }

    #[inline]
    pub unsafe fn turboshaft_WrapFastCall_TSCallDescriptor_ptr_OpIndex_V_LazyFrameState_V_971ad(
        this: *mut Self,
        descriptor: *const TSCallDescriptor,
        callee: OpIndex,
        frame_state: V<LazyFrameState>,
        context: V<Context>,
        arguments: base_Vector_d161b<OpIndex>,
    ) -> OpIndex {
        // CPU profiler support.
        let target_address =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_IsolateField_IsolateFieldId_34d1b(
                &raw mut (*Self::Asm::<Assembler_3cdf>(this))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                isolate_field_id::kFastApiCallTarget,
            );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_4614a(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, target_address, callee, MemoryRepresentation::UintPtr(), 0);
        let context_address =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_IsolateField_IsolateFieldId_34d1b(
                &raw mut (*Self::Asm::<Assembler_3cdf>(this))
                    .base_SelectLoweringReducer_a2e4
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                isolate_field_id::kContext,
            );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_4614a(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, context_address, AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_BitcastHeapObjectToWordPtr_V_HeapObject_6aac5(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<HeapObject>::new_T::<Context>(context)).base, MemoryRepresentation::UintPtr(), 0);
        // Create the fast call.
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_Call_V_CallTarget_OptionalV_LazyFrameState_Vector_co_a8e79::<UntaggedUnion<Any, None_>>(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, V::<CallTarget>::new_OpIndex(callee), OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state), arguments, descriptor, OpEffects::new().CanCallAnything()).base;
        // Reset the CPU profiler target address.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_4614a(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, target_address, AssemblerOpInterface::<ReducerBase<GraphEmitter_79b1>>::turboshaft_IntPtrConstant_isize_8b101(&raw mut (*Self::Asm::<Assembler_3cdf>(this)).base_SelectLoweringReducer_a2e4.base.base.base.base.base.base.base, 0).base, MemoryRepresentation::UintPtr(), 0);
        result
    }
}

impl FastApiCallLoweringReducer<VariableReducer<SelectLoweringReducer_4c77>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_ff6c0(this: *mut Self) {
        VariableReducer::<SelectLoweringReducer_4c77>::turboshaft_ctor_e3afa(
            this as *mut VariableReducer<SelectLoweringReducer_4c77>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_dd495(this: *mut Self) {
        VariableReducer::<SelectLoweringReducer_4c77>::turboshaft_dtor_b5fe8(
            this as *mut VariableReducer<SelectLoweringReducer_4c77>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceFastApiCall_V_LazyFrameState_V_Object_V_Context_Vector_cons_17cdd(
        this: *mut Self,
        frame_state: V<LazyFrameState>,
        data_argument: V<Object>,
        context: V<Context>,
        arguments: base_Vector_d161b<OpIndex>,
        parameters: *const FastApiCallParameters,
        out_reps: base_Vector_d161b<RegisterRepresentation>,
    ) -> OpIndex {
        PipelineData::set_graph_has_lowered_fast_api_calls(Assembler_GraphVisitor_bef9::data(Self::Asm::<
            Assembler_GraphVisitor_bef9,
        >(this)));
        let c_function = (*parameters).c_function;
        let c_signature = (*parameters).c_signature();
        let c_arg_count = (*c_signature).ArgumentCount() as i32;
        rt::local!(handle_error, turboshaft_Label_12b82);
        turboshaft_Label_12b82::ctor_9d49(handle_error, this, kUnknown, SourceLocation::CurrentIfDebug());
        let _handle_error = rt::guard(handle_error);
        rt::local!(done, turboshaft_Label_6dde7<WordWithBits<32>>);
        turboshaft_Label_6dde7::<WordWithBits<32>>::ctor_FastApiCallLoweringReducer_1201_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        let result = VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>::NewVariable(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base,
            RegisterRepresentation::FromCTypeInfo(
                *CFunctionInfo::ReturnInfo(c_signature),
                (*c_signature).GetInt64Representation(),
            )
            .base,
        );
        let callee =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ExternalConstant_ExternalReference_38d68(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ExternalReference::Create_usize(c_function.address, ExternalReference::FAST_C_CALL),
            );
        rt::local!(args, SmallVector_OpIndex_16);
        SmallVector_OpIndex_16::ctor::<{ base_kInlineSize_d7631 }>(args);
        let _args = rt::guard(args);
        for i in 0..c_arg_count {
            let type_ = *CFunctionInfo::ArgumentInfo(c_signature, i as u32);
            SmallVector_OpIndex_16::push_back(
                args,
                Self::turboshaft_AdaptFastCallArgument_OpIndex_CTypeInfo_Label_ref_c170c(
                    this,
                    *arguments.op_index(i as usize),
                    type_,
                    handle_error,
                ),
            );
        }
        // While adapting the arguments, we might have noticed an inconsistency that
        // lead to unconditionally jumping to {handle_error}. If this happens, then
        // we don't emit the call.
        if !Assembler_GraphVisitor_bef9::generating_unreachable_operations(Self::Asm::<Assembler_GraphVisitor_bef9>(
            this,
        )) {
            let mut builder = SignatureBuilder_MachineSignature_MachineType::new(
                Assembler_GraphVisitor_bef9::graph_zone(Self::Asm::<Assembler_GraphVisitor_bef9>(this)),
                1,
                c_arg_count.wrapping_add(if (*c_signature).HasOptions() { 1 } else { 0 }) as usize,
            );
            SignatureBuilder_MachineSignature_MachineType::AddReturn(
                &raw mut builder,
                MachineType::TypeForCType(*CFunctionInfo::ReturnInfo(c_signature)),
            );
            for i in 0..c_arg_count {
                let type_ = *CFunctionInfo::ArgumentInfo(c_signature, i as u32);
                let machine_type = MachineType::TypeForCType(type_);
                SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, machine_type);
            }
            let mut stack_slot = OpIndex::new();
            if (*c_signature).HasOptions() {
                let kAlign = align_of::<FastApiCallbackOptions>() as i32;
                let kSize = size_of::<FastApiCallbackOptions>() as i32;
                // If this check fails, you've probably added new fields to
                // v8::FastApiCallbackOptions, which means you'll need to write code
                // that initializes and reads from them too.
                stack_slot =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_StackSlot_i32_i32_bool_0bacb(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        kSize,
                        kAlign,
                        false,
                    )
                    .base;
                // isolate
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_89a75(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, stack_slot, AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ExternalConstant_ExternalReference_38d68(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ExternalReference::isolate_address()), MemoryRepresentation::UintPtr(), offset_of!(FastApiCallbackOptions, isolate) as i32);
                // data = data_argument
                let data_argument_to_pass = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_AdaptLocalArgument_V_Object_20cf9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, data_argument).base;
                let data_offset: usize = offset_of!(FastApiCallbackOptions, data_);
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_89a75(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, stack_slot, data_argument_to_pass, MemoryRepresentation::UintPtr(), data_offset as i32);
                SmallVector_OpIndex_16::push_back(args, stack_slot);
                SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, MachineType::Pointer());
            }
            // Build the actual call.
            // For Wasm Fast API Call wrappers, we don't have a frame state, and
            // avoid the need for it by calling the WasmPropagateException builtin
            // below.
            let call_descriptor = TSCallDescriptor::Create(
                Linkage::GetSimplifiedCDescriptor(
                    Assembler_GraphVisitor_bef9::graph_zone(Self::Asm::<Assembler_GraphVisitor_bef9>(this)),
                    SignatureBuilder_MachineSignature_MachineType::Get(&raw const builder),
                    Flags::<u32, u32>::base_new_T_a7beb(if frame_state.base.valid() {
                        CallDescriptor::kNeedsFrameState
                    } else {
                        CallDescriptor::kNoFlags
                    }),
                    Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
                ),
                StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(true),
                StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false),
                Assembler_GraphVisitor_bef9::graph_zone(Self::Asm::<Assembler_GraphVisitor_bef9>(this)),
                std::ptr::null::<JSWasmCallParameters>(),
            );
            let c_call_result = Self::turboshaft_WrapFastCall_TSCallDescriptor_ptr_OpIndex_V_LazyFrameState_V_5b80e(
                this,
                call_descriptor,
                callee,
                frame_state,
                context,
                base_VectorOf_T_256_5c07f::<OpIndex, 16, 64>(args).to_Vector_const_OpIndex_OpIndex(),
            );
            rt::local!(trigger_exception, turboshaft_Label_12b82);
            turboshaft_Label_12b82::ctor_9d49(trigger_exception, this, kUnknown, SourceLocation::CurrentIfDebug());
            let _trigger_exception = rt::guard(trigger_exception);
            let exception = V::<Object>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_f6f79(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsolateField_IsolateFieldId_fe9aa(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, isolate_field_id::kException), LoadOp_Kind::RawAligned(), MemoryRepresentation::AnyUncompressedTagged(), 0));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_f3e3f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_9b00f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Object>(exception), V::<MaybeObject>::new_T::<TheHole>(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadRoot_5128_0331d::<TheHole, 1>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base))), branch_hint::kTrue), trigger_exception, rt::zeroed!(__Cr_tuple_ae173));
            let fast_call_result =
                Self::turboshaft_ConvertReturnValue_CFunctionInfo_ptr_OpIndex_d1690(this, c_signature, c_call_result);
            VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>::turboshaft_SetVariable_Variable_OpIndex_47c37(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base, result, fast_call_result.base);
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__b524d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_T_617_96fd7(FastApiCallOp::kSuccessValue));
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_602e1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, trigger_exception, SourceLocation::CurrentIfDebug());
            if frame_state.base.valid() {
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_CallRuntime_PropagateException_OptionalV_LazyFrameState_V_Context_NoArguments__c3c4e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state), context, &CallDescriptorBuilder_NoArguments { _empty: 0 }, StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false));
            } else {
                let propagate_exception_builtin =
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_SmiConstant_Tagged_Smi_22a3b(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        Smi::FromInt(BuiltinCallDescriptor_WasmPropagateException::kFunction),
                    )
                    .base;
                AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Call_V_CallTarget_OptionalV_LazyFrameState_Vector_co_5afbf::<UntaggedUnion<Any, None_>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<CallTarget>::new_OpIndex(propagate_exception_builtin), OptionalV::<LazyFrameState>::new_OpIndex(OpIndex::Invalid()), base_Vector_d161b::<OpIndex>::new(), BuiltinCallDescriptor_Descriptor::<BuiltinCallDescriptor_WasmPropagateException>::deprecated_Create_StubCallMode_Zone_ptr_LazyDeoptOnThrow_bool_36dc0(stub_call_mode::kCallBuiltinPointer, Assembler_GraphVisitor_bef9::graph_zone(Self::Asm::<Assembler_GraphVisitor_bef9>(this)), StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false), false), BuiltinCallDescriptor_WasmPropagateException::kEffects);
            }
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Unreachable_d7759(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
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
        let mut parts_2 = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Bind_Label_Label_ref_SourceLocation_5684_602e1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, handle_error, SourceLocation::CurrentIfDebug());
        let is_bound_147 = __Cr_get_T_1102_891b9::<bool>(&raw mut parts_2);
        if *is_bound_147 {
            VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>::turboshaft_SetVariable_Variable_OpIndex_47c37(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base, result, Self::turboshaft_DefaultReturnValue_CFunctionInfo_ptr_1c879(this, c_signature).base);
            // We pass Tagged<Smi>(0) as the value here, although this should never be
            // visible when calling code reacts to `kFailureValue` properly.
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_Label_Word32_Label_Word32_ref_tuple_ConstOrV_Word32_u32_ref__b524d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word32_u32>::__Cr_new_T_617_96fd7(FastApiCallOp::kFailureValue));
        }
        let mut parts_3 = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Bind_Label_Word32_Label_Word32_ref_SourceLocation_5684_28cfe(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let state = get_1_bool_V_Word32(&raw mut parts_3);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_MakeTuple_OpIndex_OpIndex_9a9ce(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            (*state).base,
            VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer_6c3f>>::GetVariable(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base,
                result,
            ),
        )
        .base
    }

    #[inline]
    pub unsafe fn turboshaft_Checked_Word32_V_Word32Pair_Label_ref_160_216ba(
        this: *mut Self,
        result: V<Word32Pair>,
        otherwise: *mut turboshaft_Label_12b82,
    ) -> V<WordWithBits<32>> {
        let result_state = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Projection_T_4349_1b1b7::<
            WordWithBits<32>,
            1,
        >(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            result,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_f3e3f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_920c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(result_state), ConstOrV_Word32_u32::new(TryChangeOp::kSuccessValue)), branch_hint::kNone), otherwise, rt::zeroed!(__Cr_tuple_ae173));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Projection_T_4349_1b1b7::<WordWithBits<32>, 0>(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            result,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_Checked_Word64_V_Tuple_Word64_Word32_Label_ref_160_b362d(
        this: *mut Self,
        result: V<Tuple_Word64_Word32>,
        otherwise: *mut turboshaft_Label_12b82,
    ) -> V<WordWithBits<64>> {
        let result_state = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Projection_T_4349_1b1b7::<
            WordWithBits<64>,
            1,
        >(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base,
            result,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_f3e3f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_920c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(result_state), ConstOrV_Word32_u32::new(TryChangeOp::kSuccessValue)), branch_hint::kNone), otherwise, rt::zeroed!(__Cr_tuple_ae173));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Projection_0_Word64_Word32_V_Tuple_Word64_Word32_4349_d9883(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, result)
    }

    #[inline]
    pub unsafe fn turboshaft_AdaptFastCallArgument_OpIndex_CTypeInfo_Label_ref_c170c(
        this: *mut Self,
        argument: OpIndex,
        arg_type: CTypeInfo,
        handle_error: *mut turboshaft_Label_12b82,
    ) -> OpIndex {
        let flags = arg_type.GetFlags();
        if (flags & c_type_info_flags::kEnforceRangeBit) != 0 {
            match arg_type.GetType() {
                c_type_info_type::kInt32 => {
                    let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TryTruncateFloat64ToInt32_V_Float64_48629(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<FloatWithBits<64>>::new_OpIndex(argument));
                    Self::turboshaft_Checked_Word32_V_Word32Pair_Label_ref_160_216ba(this, result, handle_error).base
                }
                c_type_info_type::kUint32 => {
                    let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TryTruncateFloat64ToUint32_V_Float64_7ac43(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<FloatWithBits<64>>::new_OpIndex(argument));
                    Self::turboshaft_Checked_Word32_V_Word32Pair_Label_ref_160_216ba(this, result, handle_error).base
                }
                c_type_info_type::kInt64 => {
                    let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TryTruncateFloat64ToInt64_V_Float64_a2019(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<FloatWithBits<64>>::new_OpIndex(argument));
                    Self::turboshaft_Checked_Word64_V_Tuple_Word64_Word32_Label_ref_160_b362d(
                        this,
                        result,
                        handle_error,
                    )
                    .base
                }
                c_type_info_type::kUint64 => {
                    let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TryTruncateFloat64ToUint64_V_Float64_8ca45(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<FloatWithBits<64>>::new_OpIndex(argument));
                    Self::turboshaft_Checked_Word64_V_Tuple_Word64_Word32_Label_ref_160_b362d(
                        this,
                        result,
                        handle_error,
                    )
                    .base
                }
                _ => {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_Label_Label_ref_tuple_ref_5784_9812b(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, handle_error, rt::zeroed!(__Cr_tuple_ae173));
                    argument
                }
            }
        } else if (flags & c_type_info_flags::kClampBit) != 0 {
            Self::turboshaft_ClampFastCallArgument_V_Float64_Type_01014(
                this,
                V::<FloatWithBits<64>>::new_OpIndex(argument),
                arg_type.GetType(),
            )
        } else {
            match arg_type.GetType() {
                c_type_info_type::kV8Value => AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_AdaptLocalArgument_V_Object_20cf9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(argument)).base,
                c_type_info_type::kFloat32 => {
                    // When Wasm performs a Fast API Call, it'll provide a float32 value.
                    // Only JavaScript needs a truncation here.
                    if op_eq_MaybeRegisterRepresentation((*Operation::outputs_rep(Assembler_GraphVisitor_bef9::Get(Self::Asm::<Assembler_GraphVisitor_bef9>(this), argument)).op_index(0)).base, RegisterRepresentation::Float32().base) {
                        if (flags & c_type_info_flags::kIsRestrictedBit) != 0 {
                            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_f3e3f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Float32IsFinite_V_Float32_94316(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<FloatWithBits<32>>::new_OpIndex(argument)), branch_hint::kNone), handle_error, rt::zeroed!(__Cr_tuple_ae173));
                        }
                        return argument;
                    }
                    let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TruncateFloat64ToFloat32_ConstOrV_Float64_f64_39d25(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(argument));
                    if (flags & c_type_info_flags::kIsRestrictedBit) != 0 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_f3e3f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Float32IsFinite_V_Float32_94316(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, result), branch_hint::kNone), handle_error, rt::zeroed!(__Cr_tuple_ae173));
                    }
                    result.base
                }
                c_type_info_type::kFloat64 => {
                    if (flags & c_type_info_flags::kIsRestrictedBit) != 0 {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_f3e3f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Float64IsFinite_V_Float64_f2554(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<FloatWithBits<64>>::new_OpIndex(argument)), branch_hint::kNone), handle_error, rt::zeroed!(__Cr_tuple_ae173));
                    }
                    argument
                }
                c_type_info_type::kPointer => {
                    // Check that the value is a HeapObject.
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_599fd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ObjectIsSmi_V_Object_41f44(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(argument)), branch_hint::kNone), handle_error, rt::zeroed!(__Cr_tuple_ae173));
                    rt::local!(done, turboshaft_Label_6dde7<WordWithBits<64>>);
                    turboshaft_Label_6dde7::<WordWithBits<64>>::ctor_FastApiCallLoweringReducer_1201_ptr(done, this, kUnknown, SourceLocation::CurrentIfDebug());
                    let _done = rt::guard(done);
                    // Check if the value is null.
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Word64_ConditionWithHint_Label_Word64_ref_tuple_ConstO_becf4(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_9b00f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_OpIndex(argument), V::<MaybeObject>::new_T::<Null>(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadRoot_5128_0331d::<Null, 2>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base))), branch_hint::kFalse), done, &__Cr_tuple_39ed7::<ConstOrV_Word64_usize>::__Cr_new_i32_0_i32_ref_617_be645(0));
                    // Check that the value is a JSExternalObject.
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_f3e3f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_TaggedEqual_V_MaybeObject_V_MaybeObject_9b00f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadMapField_V_Object_SharedFlag_d802d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(argument), StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false))), V::<MaybeObject>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadRoot_5128_0331d::<Map, 1028>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base))), branch_hint::kNone), handle_error, rt::zeroed!(__Cr_tuple_ae173));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_Label_Word64_Label_Word64_ref_tuple_ConstOrV_Word64_usize_re_bdc50(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Word64_usize>::new_V_Word64_ref(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_072f3::<WordWithBits<64>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<Object>::new_T::<HeapObject>(V::<HeapObject>::Cast(argument)), &AccessBuilder::ForJSExternalObjectValue())));
                    let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Bind_Label_Word64_Label_Word64_ref_SourceLocation_5684_f5a00(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
                    let result = get_1_bool_V_Word64_1102(&raw mut parts);
                    (*result).base
                }
                c_type_info_type::kSeqOneByteString => {
                    // Check that the value is a HeapObject.
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIf_Label_ConditionWithHint_Label_ref_tuple_ref_5791_599fd(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ObjectIsSmi_V_Object_41f44(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<Object>::new_OpIndex(argument)), branch_hint::kNone), handle_error, rt::zeroed!(__Cr_tuple_ae173));
                    let argument_obj = V::<HeapObject>::Cast(argument);
                    let map = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadMapField_V_Object_SharedFlag_d802d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<Object>::new_T::<HeapObject>(argument_obj), StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false));
                    let instance_type = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadInstanceTypeField_V_Map_3e710(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, map);
                    let encoding = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c080d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(instance_type), ConstOrV_Word32_u32::new(kIsNotStringMask | kStringRepresentationAndEncodingMask));
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIfNot_Label_ConditionWithHint_Label_ref_tuple_ref_5799_f3e3f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_920c9(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(encoding), ConstOrV_Word32_u32::new(kSeqOneByteStringTag)), branch_hint::kNone), handle_error, rt::zeroed!(__Cr_tuple_ae173));
                    let length_in_bytes = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadField_V_Object_FieldAccess_ref_3168_072f3::<WordWithBits<64>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<Object>::new_T::<HeapObject>(argument_obj), &AccessBuilder::ForStringLength());
                    let data_ptr = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_GetElementStartPointer_HeapObject_V_HeapObject_ElementAccess_ref_3389_7644d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, argument_obj, &AccessBuilder::ForSeqOneByteStringCharacter());
                    let kAlign = align_of::<FastOneByteString>() as i32;
                    let kSize = size_of::<FastOneByteString>() as i32;
                    let stack_slot = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_StackSlot_i32_i32_bool_0bacb(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, kSize, kAlign, false).base;
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_89a75(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, stack_slot, data_ptr.base, MemoryRepresentation::UintPtr(), 0);
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_89a75(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, stack_slot, length_in_bytes.base, MemoryRepresentation::Uint32(), size_of::<usize>() as i32);
                    stack_slot
                }
                _ => argument,
            }
        }
    }

    #[inline]
    pub unsafe fn turboshaft_ClampFastCallArgument_V_Float64_Type_01014(
        this: *mut Self,
        argument: V<FloatWithBits<64>>,
        scalar_type: CTypeInfo_Type,
    ) -> OpIndex {
        let min: f64;
        let max: f64;
        match scalar_type {
            c_type_info_type::kInt32 => {
                min = i32::MIN as f64;
                max = i32::MAX as f64;
            }
            c_type_info_type::kUint32 => {
                min = 0.0;
                max = u32::MAX as f64;
            }
            c_type_info_type::kInt64 => {
                min = kMinSafeInteger;
                max = kMaxSafeInteger;
            }
            c_type_info_type::kUint64 => {
                min = 0.0;
                max = kMaxSafeInteger;
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        let clamped = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Conditional_Float64_Float64_ConstOrV_Word32_u32_V_Float64_V_Float64_BranchH_75d2d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_7a57d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new(min), ConstOrV_Float64_f64::new_Float64(argument))), AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Conditional_Float64_Float64_ConstOrV_Word32_u32_V_Float64_V_Float64_BranchH_75d2d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_7a57d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(argument), ConstOrV_Float64_f64::new(max))), argument, AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Float64Constant_f64_bd575(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, max), branch_hint::kNone), AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Float64Constant_f64_bd575(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, min), branch_hint::kNone);
        rt::local!(done, turboshaft_Label_6dde7<FloatWithBits<64>>);
        turboshaft_Label_6dde7::<FloatWithBits<64>>::ctor_FastApiCallLoweringReducer_1201_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        let rounded = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Float64RoundTiesEven_ConstOrV_Float64_f64_22bb3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(clamped));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIf_Label_Float64_ConditionWithHint_Label_Float64_ref_tuple_Const_5d686(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Float64IsNaN_V_Float64_39f76(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, rounded), branch_hint::kNone), done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::__Cr_new_T_617_96fd7(0.0));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_Label_Float64_Label_Float64_ref_tuple_ConstOrV_Float64_f64_re_ccd95(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, done, &__Cr_tuple_39ed7::<ConstOrV_Float64_f64>::new_V_Float64_ref(rounded));
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Bind_Label_Float64_Label_Float64_ref_SourceLocation_5684_e10bf(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let rounded_result = get_1_bool_V_Float64(&raw mut parts);
        match scalar_type {
            c_type_info_type::kInt32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ReversibleFloat64ToInt32_ConstOrV_Float64_f64_a3db1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(*rounded_result)).base,
            c_type_info_type::kUint32 => AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ReversibleFloat64ToUint32_ConstOrV_Float64_f64_b38b7(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(*rounded_result)).base,
            c_type_info_type::kInt64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ReversibleFloat64ToInt64_ConstOrV_Float64_f64_c33cf(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(*rounded_result)).base,
            c_type_info_type::kUint64 => AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ReversibleFloat64ToUint64_ConstOrV_Float64_f64_5be0e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(*rounded_result)).base,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    #[inline]
    pub unsafe fn turboshaft_DefaultReturnValue_CFunctionInfo_ptr_1c879(
        this: *mut Self,
        c_signature: *const CFunctionInfo,
    ) -> V<Any> {
        match (*CFunctionInfo::ReturnInfo(c_signature)).GetType() {
            c_type_info_type::kVoid => {
                return V::<Any>::new_T::<Undefined>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadRoot_5128_0331d::<
                        Undefined,
                        0,
                    >(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
            c_type_info_type::kBool | c_type_info_type::kInt32 | c_type_info_type::kUint32 => {
                return V::<Any>::new_T::<WordWithBits<32>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32Constant_i32_5e9c8(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        0,
                    ),
                );
            }
            c_type_info_type::kInt64 | c_type_info_type::kUint64 => {
                let repr = (*c_signature).GetInt64Representation();
                if repr == c_function_info_int64_representation::kBigInt {
                    return V::<Any>::new_T::<WordWithBits<64>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word64Constant_isize_be49d(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                                .base_GraphVisitor_cc5f
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            0,
                        ),
                    );
                }
                return V::<Any>::new_T::<FloatWithBits<64>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Float64Constant_f64_bd575(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        0.0,
                    ),
                );
            }
            c_type_info_type::kFloat32 => {
                return V::<Any>::new_T::<FloatWithBits<32>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Float32Constant_f32_6ffd6(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        0.0,
                    ),
                );
            }
            c_type_info_type::kFloat64 => {
                return V::<Any>::new_T::<FloatWithBits<64>>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Float64Constant_f64_bd575(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base,
                        0.0,
                    ),
                );
            }
            c_type_info_type::kPointer => {
                return V::<Any>::new_T::<Undefined>(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadRoot_5128_0331d::<
                        Undefined,
                        0,
                    >(
                        &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                            .base_GraphVisitor_cc5f
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
                            .base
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
            c_type_info_type::kAny
            | c_type_info_type::kSeqOneByteString
            | c_type_info_type::kV8Value
            | c_type_info_type::kApiObject
            | c_type_info_type::kUint8 => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_ConvertReturnValue_CFunctionInfo_ptr_OpIndex_d1690(
        this: *mut Self,
        c_signature: *const CFunctionInfo,
        result: OpIndex,
    ) -> V<Any> {
        match (*CFunctionInfo::ReturnInfo(c_signature)).GetType() {
            c_type_info_type::kVoid => return V::<Any>::new_T::<Undefined>(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadRoot_5128_0331d::<Undefined, 0>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base)),
            c_type_info_type::kBool => return V::<Any>::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c080d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(result), ConstOrV_Word32_u32::new(0xFF))),
            c_type_info_type::kInt32 | c_type_info_type::kUint32 | c_type_info_type::kFloat32 | c_type_info_type::kFloat64 => return V::<Any>::new_OpIndex(result),
            c_type_info_type::kInt64 => {
                let repr = (*c_signature).GetInt64Representation();
                if repr == c_function_info_int64_representation::kBigInt {
                    return V::<Any>::new_OpIndex(result);
                }
                return V::<Any>::new_T::<FloatWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ChangeInt64ToFloat64_ConstOrV_Word64_usize_74945(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(result)));
            }
            c_type_info_type::kUint64 => {
                let repr = (*c_signature).GetInt64Representation();
                if repr == c_function_info_int64_representation::kBigInt {
                    return V::<Any>::new_OpIndex(result);
                }
                return V::<Any>::new_T::<FloatWithBits<64>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ChangeUint64ToFloat64_ConstOrV_Word64_usize_d17c1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(result)));
            }
            c_type_info_type::kPointer => return V::<Any>::new_T::<HeapObject>(Self::turboshaft_BuildAllocateJSExternalObject_V_Word64_d0866(this, V::<WordWithBits<64>>::new_OpIndex(result))),
            c_type_info_type::kAny | c_type_info_type::kSeqOneByteString | c_type_info_type::kV8Value | c_type_info_type::kApiObject | c_type_info_type::kUint8 => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn turboshaft_BuildAllocateJSExternalObject_V_Word64_d0866(
        this: *mut Self,
        pointer: V<WordWithBits<64>>,
    ) -> V<HeapObject> {
        rt::local!(done, turboshaft_Label_6dde7<HeapObject>);
        turboshaft_Label_6dde7::<HeapObject>::ctor_FastApiCallLoweringReducer_1201_ptr(
            done,
            this,
            kUnknown,
            SourceLocation::CurrentIfDebug(),
        );
        let _done = rt::guard(done);
        // Check if the pointer is a null pointer.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_GotoIf_ConditionWithHint_T_T_5791_e1747::<HeapObject>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_WordPtrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_c5580(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(pointer), ConstOrV_Word64_usize::new(0)), branch_hint::kNone), done, &__Cr_tuple_39ed7::<V<HeapObject>>::__Cr_new_T_617_128eb::<Null>(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadRoot_5128_0331d::<Null, 2>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base)));
        let mut external = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Allocate_ConstOrV_Word64_usize_AllocationType_Allocation_92551::<HeapObject>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new(size_of::<JSExternalObject>()), allocation_type::kYoung, kTaggedAligned);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_b681f::<HeapObject>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut external, &AccessBuilder::ForMap(kMapWriteBarrier, StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false)), V::<Any>::new_T::<Map>(AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadRoot_5128_0331d::<Map, 1028>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base)));
        let empty_fixed_array =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_LoadRoot_5128_0331d::<FixedArray, 27>(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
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
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_b681f::<HeapObject>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut external, &AccessBuilder::ForJSObjectPropertiesOrHash(), V::<Any>::new_T::<FixedArray>(empty_fixed_array));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_b681f::<HeapObject>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut external, &AccessBuilder::ForJSObjectElements(), V::<Any>::new_T::<FixedArray>(empty_fixed_array));
        let isolate_ptr =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ExternalConstant_ExternalReference_38d68(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ExternalReference::isolate_address(),
            );
        let mut builder = SignatureBuilder_MachineSignature_MachineType::new(
            Assembler_GraphVisitor_bef9::graph_zone(Self::Asm::<Assembler_GraphVisitor_bef9>(this)),
            1,
            2,
        );
        SignatureBuilder_MachineSignature_MachineType::AddReturn(&raw mut builder, MachineType::Uint32());
        SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, MachineType::Pointer());
        SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, MachineType::Pointer());
        let allocate_and_initialize_young_external_pointer_table_entry =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ExternalConstant_ExternalReference_38d68(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                ExternalReference::allocate_and_initialize_young_external_pointer_table_entry(),
            );
        let call_descriptor = Linkage::GetSimplifiedCDescriptor(
            Assembler_GraphVisitor_bef9::graph_zone(Self::Asm::<Assembler_GraphVisitor_bef9>(this)),
            SignatureBuilder_MachineSignature_MachineType::Get(&raw const builder),
            Flags::<u32, u32>::base_new_T_a7beb(CallDescriptor::kNoFlags),
            Flags::<u8, u8>::base_new_T_a7beb(Operator::kNoThrow),
        );
        let handle = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Call_AnyOrNone_V_CallTarget_initializer_list_OpIndex_TSCallDes_477e1(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<CallTarget>::new_OpIndex(allocate_and_initialize_young_external_pointer_table_entry), initializer_list::<OpIndex> { __begin_: &[isolate_ptr, pointer.base] as *const [OpIndex; 2] as *const OpIndex, __size_: 2 }, TSCallDescriptor::Create(call_descriptor, StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false), StrongAlias::<LazyDeoptOnThrowTag, bool>::base_new_T_68e01(false), Assembler_GraphVisitor_bef9::graph_zone(Self::Asm::<Assembler_GraphVisitor_bef9>(this)), std::ptr::null::<JSWasmCallParameters>()), OpEffects::new().CanCallAnything()).base;
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_InitializeField_T_FieldAccess_ref_V_Any_3298_b681f::<HeapObject>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, &raw mut external, &AccessBuilder::ForJSExternalObjectPointerHandle(), V::<Any>::new_OpIndex(handle));
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Goto_T_T_5784_aec23::<
            HeapObject,
        >(
            &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                .base_GraphVisitor_cc5f
                .base
                .base
                .base
                .base
                .base
                .base
                .base
                .base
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
            &__Cr_tuple_39ed7::<V<HeapObject>>::__Cr_new_T_617_7c417(AssemblerOpInterface::<
                ReducerBase<GraphEmitter_f57e>,
            >::FinishInitialization::<HeapObject>(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                &raw mut external,
            )),
        );
        let mut parts = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_ControlFlowHelper_Bind_Label_HeapObject_Label_HeapObject_ref_SourceLocation_5684_37f9e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, done, SourceLocation::CurrentIfDebug());
        let result = get_1_bool_V_HeapObject(&raw mut parts);
        *result
    }

    #[inline]
    pub unsafe fn turboshaft_WrapFastCall_TSCallDescriptor_ptr_OpIndex_V_LazyFrameState_V_5b80e(
        this: *mut Self,
        descriptor: *const TSCallDescriptor,
        callee: OpIndex,
        frame_state: V<LazyFrameState>,
        context: V<Context>,
        arguments: base_Vector_d161b<OpIndex>,
    ) -> OpIndex {
        // CPU profiler support.
        let target_address =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsolateField_IsolateFieldId_fe9aa(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                isolate_field_id::kFastApiCallTarget,
            );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_89a75(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, target_address, callee, MemoryRepresentation::UintPtr(), 0);
        let context_address =
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IsolateField_IsolateFieldId_fe9aa(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this))
                    .base_GraphVisitor_cc5f
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                isolate_field_id::kContext,
            );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_89a75(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, context_address, AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_BitcastHeapObjectToWordPtr_V_HeapObject_15034(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<HeapObject>::new_T::<Context>(context)).base, MemoryRepresentation::UintPtr(), 0);
        // Create the fast call.
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_Call_V_CallTarget_OptionalV_LazyFrameState_Vector_co_5afbf::<UntaggedUnion<Any, None_>>(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, V::<CallTarget>::new_OpIndex(callee), OptionalV::<LazyFrameState>::new_T::<LazyFrameState>(frame_state), arguments, descriptor, OpEffects::new().CanCallAnything()).base;
        // Reset the CPU profiler target address.
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_StoreOffHeap_OpIndex_OpIndex_MemoryRepresentation_i32_89a75(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, target_address, AssemblerOpInterface::<ReducerBase<GraphEmitter_f57e>>::turboshaft_IntPtrConstant_isize_0bb9e(&raw mut (*Self::Asm::<Assembler_GraphVisitor_bef9>(this)).base_GraphVisitor_cc5f.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base.base, 0).base, MemoryRepresentation::UintPtr(), 0);
        result
    }
}

impl<T: Copy> FastApiCallLoweringReducer<VariableReducer<T>> {
    #[inline]
    pub unsafe fn Asm<U: Copy>(this: *mut Self) -> *mut U { (this as *mut u8).sub(32) as *mut U }
}
