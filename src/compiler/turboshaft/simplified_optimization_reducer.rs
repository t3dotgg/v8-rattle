// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/simplified-optimization-reducer.h

use crate::src::base::bits::SignedAddOverflow32;
use crate::src::base::logging::V8_Fatal;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{CheckForMinusZeroMode, check_for_minus_zero_mode};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, Assembler_728f, Assembler_GraphVisitor_242c, Assembler_ee4f, EmitProjectionReducer,
    GraphEmitter_12ff, GraphEmitter_2384, GraphEmitter_dc6c, ReducerBase,
};
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrV_Float64_f64, ConstOrV_Word32_u32, EagerFrameState, Float, FloatWithBits, OpIndex, UntaggedUnion, V,
    V_AnyOrNone, V_Untagged, Word, WordWithBits,
};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{
    ChangeOrDeoptOp_Kind, ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind, ConvertOp_Kind,
    ConvertUntaggedToJSPrimitiveOp, ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind, ObjectIsOp_InputAssumptions,
    ObjectIsOp_Kind, OpMaskT_e7a9, OperationT, TruncateJSPrimitiveToUntaggedOp_InputAssumptions,
    TruncateJSPrimitiveToUntaggedOp_UntaggedKind, WordBinopDeoptOnOverflowOp, WordBinopDeoptOnOverflowOp_Kind,
    change_or_deopt_op_kind, convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind, convert_op_kind,
    convert_untagged_to_js_primitive_op_input_interpretation, convert_untagged_to_js_primitive_op_js_primitive_kind,
    is_smi_decision, object_is_op_kind, opcode_, truncate_js_primitive_to_untagged_op_input_assumptions,
    truncate_js_primitive_to_untagged_op_untagged_kind, turboshaft_mask_dc9b0, word_binop_deopt_on_overflow_op_kind,
};
use crate::src::compiler::turboshaft::representations::{
    RegisterRepresentation, WordRepresentation, op_eq_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::{
    ShouldSkipOptimizationStep, multi_c3bb, op_eq_JSPrimitiveKind_52d9, turboshaft_any_of_da08d,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::{
    ValueNumberingReducer_0d5c, ValueNumberingReducer_ed69, ValueNumberingReducer_ee82,
};
use crate::src::compiler::turboshaft::variable_reducer::{VariableReducer, VariableReducer_44b5};
use crate::src::copies::lib::tuple::__tuple_impl_0ce5;
use crate::src::handles::handles::Handle;
use crate::src::numbers::conversions::{DoubleToInt32, IsInt32Double};
use crate::src::objects::casting::{
    TryCast_HeapNumber_HeapObject_Tagged, TryCast_Oddball_HeapObject_Tagged, TryCast_OptimizedOut_HeapObject_Tagged,
    TryCast_TheHole_HeapObject_Tagged,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::{OptimizedOut, TheHole};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Oddball;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::union::JSPrimitive;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOptimizationReducer<Next> {
    pub base: Next,
    pub matcher_: *const OperationMatcher,
}

impl SimplifiedOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer_0d5c>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_41710(this: *mut Self) {
        EmitProjectionReducer::<ValueNumberingReducer_0d5c>::turboshaft_ctor_a38d2(
            this as *mut EmitProjectionReducer<ValueNumberingReducer_0d5c>,
        );
        (*this).matcher_ = AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::matcher(
            &raw const (*Self::Asm::<Assembler_GraphVisitor_242c>(this))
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

    #[inline]
    pub unsafe fn turboshaft_dtor_778f5(this: *mut Self) {
        EmitProjectionReducer::<ValueNumberingReducer_0d5c>::turboshaft_dtor_73c71(
            this as *mut EmitProjectionReducer<ValueNumberingReducer_0d5c>,
        );
    }

    // TODO(dmercadier): support more optimization of Untagged->Tagged->Untagged
    // and Tagged->Untagged->Tagged.

    #[inline]
    pub unsafe fn turboshaft_ReduceTruncateJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_2a8fa(
        this: *mut Self,
        input: V<JSPrimitive>,
        kind: TruncateJSPrimitiveToUntaggedOp_UntaggedKind,
        input_assumptions: TruncateJSPrimitiveToUntaggedOp_InputAssumptions,
    ) -> V_Untagged {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let convert = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConvertUntaggedToJSPrimitiveOp, { OperationT::<ConvertUntaggedToJSPrimitiveOp>::turboshaft_opcode_dda99 }>(V_AnyOrNone::new_T::<JSPrimitive>(input));
            if !convert.is_null() {
                match (*convert).kind {
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumber
                    | convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumberOrUndefined
                    | convert_untagged_to_js_primitive_op_js_primitive_kind::kNumber => {
                        if input_assumptions == truncate_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball
                        {
                            // There is an unnecessary convertion to JSPrimitive. We'll bypass
                            // it and simply to an untagged conversion/truncation.
                            match multi_c3bb((*convert).input_rep, kind) {
                                3 => return V_Untagged::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_JSTruncateFloat64ToWord32_ConstOrV_Float64_f64_bbc2f(&raw mut (*Self::Asm::<Assembler_GraphVisitor_242c>(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(ConvertUntaggedToJSPrimitiveOp::input::<FloatWithBits<64>>(convert)))),
                                _ => {
                                    // TODO(dmercadier): support more cases.
                                }
                            }
                        }
                        if (*convert).input_interpretation
                            == convert_untagged_to_js_primitive_op_input_interpretation::kSigned
                            && op_eq_MaybeRegisterRepresentation(
                                (*convert).input_rep.base,
                                RegisterRepresentation::Word32().base,
                            )
                            && kind == truncate_js_primitive_to_untagged_op_untagged_kind::kInt32
                        {
                            // Signed conversion from Word32 to Number and back to Word32 can be
                            // completely replaced with the original input.
                            return V_Untagged::new_T::<WordWithBits<32>>(ConvertUntaggedToJSPrimitiveOp::input::<
                                WordWithBits<32>,
                            >(convert));
                        }
                        // When converting to a single bit, signedness doesn't matter.
                        if op_eq_MaybeRegisterRepresentation(
                            (*convert).input_rep.base,
                            RegisterRepresentation::Word32().base,
                        ) && kind == truncate_js_primitive_to_untagged_op_untagged_kind::kBit
                        {
                            return V_Untagged::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32Select_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ConstOr_9acd3(&raw mut (*Self::Asm::<Assembler_GraphVisitor_242c>(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_0acd2(&raw mut (*Self::Asm::<Assembler_GraphVisitor_242c>(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(ConvertUntaggedToJSPrimitiveOp::input::<WordWithBits<32>>(convert)), ConstOrV_Word32_u32::new(0))), ConstOrV_Word32_u32::new(0), ConstOrV_Word32_u32::new(1)));
                        }
                    }
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kSmi => {
                        if op_eq_MaybeRegisterRepresentation(
                            (*convert).input_rep.base,
                            RegisterRepresentation::Word32().base,
                        ) && kind == truncate_js_primitive_to_untagged_op_untagged_kind::kInt32
                        {
                            return V_Untagged::new_T::<WordWithBits<32>>(ConvertUntaggedToJSPrimitiveOp::input::<
                                WordWithBits<32>,
                            >(convert));
                        }
                    }
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kBigInt
                    | convert_untagged_to_js_primitive_op_js_primitive_kind::kBoolean
                    | convert_untagged_to_js_primitive_op_js_primitive_kind::kString => {}
                    _ => {}
                }
            }
            let mut cst = Handle::<HeapObject>::new();
            if kind == truncate_js_primitive_to_untagged_op_untagged_kind::kInt32
                && (*(*this).matcher_).MatchHeapConstant(V::<Any>::new_T::<JSPrimitive>(input), &raw mut cst)
            {
                let mut optimized_out = internal_Tagged_c3d49::<OptimizedOut, Tagged_HeapObject>::new();
                if TryCast_OptimizedOut_HeapObject_Tagged(cst.internal_op_deref_const_34859(), &raw mut optimized_out) {
                    // OptimizedOut happens in dead code, so this truncation doesn't matter.
                    return V_Untagged::new_T::<WordWithBits<32>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32Constant_i32_de6fa(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_242c>(this))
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
                            0,
                        ),
                    );
                } else {
                    let mut hole = internal_Tagged_c3d49::<TheHole, Tagged_HeapObject>::new();
                    if TryCast_TheHole_HeapObject_Tagged(cst.internal_op_deref_const_34859(), &raw mut hole) {
                        // Holes are allowed for InputAssumptions::kNumberOrOddballOrHole.
                        // Hole->Undefined->NaN->0.
                        return V_Untagged::new_T::<WordWithBits<32>>(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter_2384>,
                        >::turboshaft_Word32Constant_i32_de6fa(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_242c>(this))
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
                            0,
                        ));
                    } else {
                        let mut heap_number = internal_Tagged_c3d49::<HeapNumber, Tagged_HeapObject>::new();
                        if TryCast_HeapNumber_HeapObject_Tagged(
                            cst.internal_op_deref_const_34859(),
                            &raw mut heap_number,
                        ) {
                            return V_Untagged::new_T::<WordWithBits<32>>(AssemblerOpInterface::<
                                ReducerBase<GraphEmitter_2384>,
                            >::turboshaft_Word32Constant_i32_de6fa(
                                &raw mut (*Self::Asm::<Assembler_GraphVisitor_242c>(this))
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
                                DoubleToInt32(HeapNumber::value(heap_number.op_arrow())),
                            ));
                        } else {
                            let mut oddball = internal_Tagged_c3d49::<Oddball, Tagged_HeapObject>::new();
                            if TryCast_Oddball_HeapObject_Tagged(cst.internal_op_deref_const_34859(), &raw mut oddball)
                            {
                                return V_Untagged::new_T::<WordWithBits<32>>(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitter_2384>,
                                >::turboshaft_Word32Constant_i32_de6fa(
                                    &raw mut (*Self::Asm::<Assembler_GraphVisitor_242c>(this))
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
                                    DoubleToInt32(Oddball::to_number_raw(oddball.op_arrow())),
                                ));
                            }
                        }
                    }
                }
            }
        }
        V_Untagged::new_OpIndex(
            UniformReducerAdapter::<ValueNumberingReducer_0d5c>::ReduceTruncateJSPrimitiveToUntagged_V_JSPrimitive_5177(
                this as *mut UniformReducerAdapter<ValueNumberingReducer_0d5c>,
                input,
                kind,
                input_assumptions,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceTruncateJSPrimitiveToWord32OrDeopt_V_JSPrimitive_V_EagerFrameState_JSPrimitiveKind_f0c9b(
        this: *mut Self,
        input: V<JSPrimitive>,
        frame_state: V<EagerFrameState>,
        input_requirement: ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
        feedback: *const FeedbackSource,
    ) -> V<WordWithBits<32>> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            // Fold TruncateJSPrimitiveToWord32OrDeopt(ConvertUntaggedToJSPrimitive(x))
            // -> x if the conversion kinds are compatible.
            let convert = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConvertUntaggedToJSPrimitiveOp, { OperationT::<ConvertUntaggedToJSPrimitiveOp>::turboshaft_opcode_dda99 }>(V_AnyOrNone::new_T::<JSPrimitive>(input));
            if !convert.is_null() {
                let is_valid_conversion: bool = if input_requirement
                    == convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kSmi
                {
                    (*convert).kind == convert_untagged_to_js_primitive_op_js_primitive_kind::kSmi
                } else {
                    op_eq_JSPrimitiveKind_52d9((*convert).kind, turboshaft_any_of_da08d::<ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind, __tuple_impl_0ce5>::new_JSPrimitiveKind_ref(&convert_untagged_to_js_primitive_op_js_primitive_kind::kSmi, &convert_untagged_to_js_primitive_op_js_primitive_kind::kNumber, &convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumber))
                };
                if is_valid_conversion
                    && op_eq_MaybeRegisterRepresentation(
                        (*convert).input_rep.base,
                        RegisterRepresentation::Word32().base,
                    )
                {
                    return ConvertUntaggedToJSPrimitiveOp::input::<WordWithBits<32>>(convert);
                }
            }
        }
        V::<WordWithBits<32>>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_0d5c>::ReduceTruncateJSPrimitiveToWord32OrDeopt_V_JSPrimitive_bcd9(this as *mut UniformReducerAdapter<ValueNumberingReducer_0d5c>, input, frame_state, input_requirement, *feedback))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceChangeOrDeopt_V_Untagged_V_EagerFrameState_Kind_CheckForMinus_17c92(
        this: *mut Self,
        input: V_Untagged,
        frame_state: V<EagerFrameState>,
        kind: ChangeOrDeoptOp_Kind,
        minus_zero_mode: CheckForMinusZeroMode,
        feedback: *const FeedbackSource,
    ) -> V_Untagged {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            if kind == change_or_deopt_op_kind::kFloat64ToInt32 {
                let mut cst = 0.0f64;
                if (*(*this).matcher_)
                    .MatchFloat64Constant(V::<Any>::new_T::<UntaggedUnion<Word, Float>>(input), &raw mut cst)
                    && IsInt32Double(cst)
                {
                    return V_Untagged::new_T::<WordWithBits<32>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32Constant_i32_de6fa(
                            &raw mut (*Self::Asm::<Assembler_GraphVisitor_242c>(this))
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
                            rt::f64_to_i32(cst),
                        ),
                    );
                }
            }
        }
        V_Untagged::new_OpIndex(
            UniformReducerAdapter::<ValueNumberingReducer_0d5c>::ReduceChangeOrDeopt_V_Untagged_71db(
                this as *mut UniformReducerAdapter<ValueNumberingReducer_0d5c>,
                input,
                frame_state,
                kind,
                minus_zero_mode,
                *feedback,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceConvert_V_Object_Kind_Kind_0d108(
        this: *mut Self,
        input: V<Object>,
        from: ConvertOp_Kind,
        to: ConvertOp_Kind,
    ) -> V<Object> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            if to == convert_op_kind::kHeapObject {
                match Assembler_GraphVisitor_242c::DecideObjectIsSmi(Self::Asm::<Assembler_GraphVisitor_242c>(this), input) {
                    is_smi_decision::kFalse => return input,
                    is_smi_decision::kTrue => return V::<Object>::new_T::<HeapNumber>(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_ConvertInt32ToHeapNumber_V_Word32_3274a(&raw mut (*Self::Asm::<Assembler_GraphVisitor_242c>(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_UntagSmi_V_Smi_1dea0(&raw mut (*Self::Asm::<Assembler_GraphVisitor_242c>(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<Object>(input)))),
                    is_smi_decision::kUnknown => {}
                    _ => {}
                }
            }
            if to == convert_op_kind::kSmi
                && Assembler_GraphVisitor_242c::DecideObjectIsSmi(Self::Asm::<Assembler_GraphVisitor_242c>(this), input)
                    == is_smi_decision::kTrue
            {
                return input;
            }
        }
        V::<Object>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_0d5c>::turboshaft_ReduceConvert_V_Object_Kind_Kind_V_Object_Kind_Kind_147_31ab4(this as *mut UniformReducerAdapter<ValueNumberingReducer_0d5c>, input, from, to))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceObjectIs_V_Object_Kind_InputAssumptions_4d4b0(
        this: *mut Self,
        input: V<Object>,
        kind: ObjectIsOp_Kind,
        input_assumptions: ObjectIsOp_InputAssumptions,
    ) -> OpIndex {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            match kind {
                object_is_op_kind::kSmi
                | object_is_op_kind::kArrayBufferView
                | object_is_op_kind::kBigInt
                | object_is_op_kind::kBigInt64
                | object_is_op_kind::kCallable
                | object_is_op_kind::kConstructor
                | object_is_op_kind::kDetectableCallable
                | object_is_op_kind::kInternalizedString
                | object_is_op_kind::kReceiver
                | object_is_op_kind::kReceiverOrNullOrUndefined
                | object_is_op_kind::kString
                | object_is_op_kind::kStringOrStringWrapper
                | object_is_op_kind::kStringOrOddball
                | object_is_op_kind::kSymbol
                | object_is_op_kind::kUndetectable
                | object_is_op_kind::kNonCallable
                | object_is_op_kind::kNumber
                | object_is_op_kind::kNumberOrUndefined
                | object_is_op_kind::kNumberFitsInt32
                | object_is_op_kind::kNumberOrBigInt => {
                    if kind == object_is_op_kind::kSmi {
                        match Assembler_GraphVisitor_242c::DecideObjectIsSmi(Self::Asm::<Assembler_GraphVisitor_242c>(this), input) {
                            is_smi_decision::kTrue => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32Constant_i32_de6fa(&raw mut (*Self::Asm::<Assembler_GraphVisitor_242c>(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, 1).base,
                            is_smi_decision::kFalse => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32Constant_i32_de6fa(&raw mut (*Self::Asm::<Assembler_GraphVisitor_242c>(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, 0).base,
                            is_smi_decision::kUnknown => break 'no_change,
                            _ => {}
                        }
                    }
                    if matches!(
                        kind,
                        object_is_op_kind::kSmi
                            | object_is_op_kind::kArrayBufferView
                            | object_is_op_kind::kBigInt
                            | object_is_op_kind::kBigInt64
                            | object_is_op_kind::kCallable
                            | object_is_op_kind::kConstructor
                            | object_is_op_kind::kDetectableCallable
                            | object_is_op_kind::kInternalizedString
                            | object_is_op_kind::kReceiver
                            | object_is_op_kind::kReceiverOrNullOrUndefined
                            | object_is_op_kind::kString
                            | object_is_op_kind::kStringOrStringWrapper
                            | object_is_op_kind::kStringOrOddball
                            | object_is_op_kind::kSymbol
                            | object_is_op_kind::kUndetectable
                            | object_is_op_kind::kNonCallable
                    ) {
                        match Assembler_GraphVisitor_242c::DecideObjectIsSmi(Self::Asm::<Assembler_GraphVisitor_242c>(this), input) {
                            is_smi_decision::kTrue => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32Constant_i32_de6fa(&raw mut (*Self::Asm::<Assembler_GraphVisitor_242c>(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, 0).base,
                            is_smi_decision::kFalse | is_smi_decision::kUnknown => break 'no_change,
                            _ => {}
                        }
                    }
                    match Assembler_GraphVisitor_242c::DecideObjectIsSmi(Self::Asm::<Assembler_GraphVisitor_242c>(this), input) {
                        is_smi_decision::kTrue => return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32Constant_i32_de6fa(&raw mut (*Self::Asm::<Assembler_GraphVisitor_242c>(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, 1).base,
                        is_smi_decision::kFalse | is_smi_decision::kUnknown => break 'no_change,
                        _ => {}
                    }
                }
                _ => {}
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        UniformReducerAdapter::<ValueNumberingReducer_0d5c>::turboshaft_ReduceObjectIs_V_Object_Kind_InputAssumptions_V_Object_Kind_InputAssumptions_147_4468f(this as *mut UniformReducerAdapter<ValueNumberingReducer_0d5c>, input, kind, input_assumptions)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWordBinopDeoptOnOverflow_V_Word_V_Word_V_EagerFrameState_Kind_WordRepres_fb023(
        this: *mut Self,
        left: V<Word>,
        right: V<Word>,
        frame_state: V<EagerFrameState>,
        kind: WordBinopDeoptOnOverflowOp_Kind,
        rep: WordRepresentation,
        feedback: FeedbackSource,
        mode: CheckForMinusZeroMode,
    ) -> V<Word> {
        let mut right_cst: i32 = 0;
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            if WordBinopDeoptOnOverflowOp::IsCommutative(kind)
                && (*(*this).matcher_)
                    .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Word>(left))
                && !(*(*this).matcher_)
                    .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Word>(right))
            {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_WordBinopDeoptOnOverflow_V_Word_V_Word_V_EagerFrameState_Kind_WordRepres_f0b4d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_242c>(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, right, left, frame_state, kind, rep, feedback, mode);
            }
            // Trying to remove unnecessary checks for minus 0 in multiplications. Note
            // that the only way to get a -0 here is if we have a negative number
            // multiplied by 0.
            if mode == check_for_minus_zero_mode::kCheckForMinusZero
                && kind == word_binop_deopt_on_overflow_op_kind::kSignedMul
            {
                let mut cst: i32 = 0;
                if ((*(*this).matcher_)
                    .MatchIntegralWord32Constant_i32_ptr(V::<Any>::new_T::<Word>(left), &raw mut cst)
                    && cst > 0)
                    || ((*(*this).matcher_)
                        .MatchIntegralWord32Constant_i32_ptr(V::<Any>::new_T::<Word>(right), &raw mut cst)
                        && cst > 0)
                {
                    // At least one side is strictly positive ==> this multiplication cannot
                    // produce -0.
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_WordBinopDeoptOnOverflow_V_Word_V_Word_V_EagerFrameState_Kind_WordRepres_f0b4d(&raw mut (*Self::Asm::<Assembler_GraphVisitor_242c>(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, left, right, frame_state, kind, rep, feedback, check_for_minus_zero_mode::kDontCheckForMinusZero);
                }
            }
            // TODO(dmercadier): consider also supporting Word64 rep for this
            // optimization.
            if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base)
                && kind == word_binop_deopt_on_overflow_op_kind::kSignedAdd
                && (*(*this).matcher_)
                    .MatchIntegralWord32Constant_i32_ptr(V::<Any>::new_T::<Word>(right), &raw mut right_cst)
            {
                // (x + a) + b => x + (a + b) where a and b are constants and have the
                // same sign.
                let left_input = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_d4c35::<WordBinopDeoptOnOverflowOp, { turboshaft_mask_dc9b0 }, { OpMaskT_e7a9::turboshaft_value_65084 }>(V_AnyOrNone::new_T::<Word>(left));
                if !left_input.is_null() {
                    let mut left_cst: i32 = 0;
                    if (*(*this).matcher_).MatchIntegralWord32Constant_i32_ptr(
                        V::<Any>::new_T::<Word>(WordBinopDeoptOnOverflowOp::right_Word(left_input)),
                        &raw mut left_cst,
                    ) && (right_cst >= 0) == (left_cst >= 0)
                    {
                        let mut left_plus_right: i32 = 0;
                        let overflow = SignedAddOverflow32(left_cst, right_cst, &raw mut left_plus_right);
                        if !overflow {
                            return V::<Word>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_2384>>::turboshaft_Word32SignedAddDeoptOnOverflow_ConstOrV_Word32_u32_ConstOrV_Word32_u32_V_Eager_dd98c(&raw mut (*Self::Asm::<Assembler_GraphVisitor_242c>(this)).base_GraphVisitor_6ba4.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(WordBinopDeoptOnOverflowOp::left_Word32(left_input)), ConstOrV_Word32_u32::new(left_plus_right as u32), frame_state, feedback, check_for_minus_zero_mode::kDontCheckForMinusZero));
                        }
                    }
                }
            }
        }
        V::<Word>::new_OpIndex(
            UniformReducerAdapter::<ValueNumberingReducer_0d5c>::ReduceWordBinopDeoptOnOverflow_V_Word_V_Word_8f0c(
                this as *mut UniformReducerAdapter<ValueNumberingReducer_0d5c>,
                left,
                right,
                frame_state,
                kind,
                rep,
                feedback,
                mode,
            ),
        )
    }
}

impl SimplifiedOptimizationReducer<MachineOptimizationReducer<VariableReducer_44b5>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_41348(this: *mut Self) {
        MachineOptimizationReducer::<VariableReducer_44b5>::turboshaft_ctor_d368a(
            this as *mut MachineOptimizationReducer<VariableReducer_44b5>,
        );
        (*this).matcher_ = AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::matcher(
            &raw const (*Self::Asm::<Assembler_728f>(this))
                .base_BlockOriginTrackingReducer_7550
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

    #[inline]
    pub unsafe fn turboshaft_dtor_98fd7(this: *mut Self) {
        MachineOptimizationReducer::<VariableReducer_44b5>::turboshaft_dtor_2216c(
            this as *mut MachineOptimizationReducer<VariableReducer_44b5>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceTruncateJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_1645b(
        this: *mut Self,
        input: V<JSPrimitive>,
        kind: TruncateJSPrimitiveToUntaggedOp_UntaggedKind,
        input_assumptions: TruncateJSPrimitiveToUntaggedOp_InputAssumptions,
    ) -> V_Untagged {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let convert = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConvertUntaggedToJSPrimitiveOp, { OperationT::<ConvertUntaggedToJSPrimitiveOp>::turboshaft_opcode_dda99 }>(V_AnyOrNone::new_T::<JSPrimitive>(input));
            if !convert.is_null() {
                match (*convert).kind {
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumber
                    | convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumberOrUndefined
                    | convert_untagged_to_js_primitive_op_js_primitive_kind::kNumber => {
                        if input_assumptions == truncate_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball
                        {
                            // There is an unnecessary convertion to JSPrimitive. We'll bypass
                            // it and simply to an untagged conversion/truncation.
                            match multi_c3bb((*convert).input_rep, kind) {
                                3 => return V_Untagged::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_JSTruncateFloat64ToWord32_ConstOrV_Float64_f64_5d05f(&raw mut (*Self::Asm::<Assembler_728f>(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(ConvertUntaggedToJSPrimitiveOp::input::<FloatWithBits<64>>(convert)))),
                                _ => {
                                    // TODO(dmercadier): support more cases.
                                }
                            }
                        }
                        if (*convert).input_interpretation
                            == convert_untagged_to_js_primitive_op_input_interpretation::kSigned
                            && op_eq_MaybeRegisterRepresentation(
                                (*convert).input_rep.base,
                                RegisterRepresentation::Word32().base,
                            )
                            && kind == truncate_js_primitive_to_untagged_op_untagged_kind::kInt32
                        {
                            // Signed conversion from Word32 to Number and back to Word32 can be
                            // completely replaced with the original input.
                            return V_Untagged::new_T::<WordWithBits<32>>(ConvertUntaggedToJSPrimitiveOp::input::<
                                WordWithBits<32>,
                            >(convert));
                        }
                        // When converting to a single bit, signedness doesn't matter.
                        if op_eq_MaybeRegisterRepresentation(
                            (*convert).input_rep.base,
                            RegisterRepresentation::Word32().base,
                        ) && kind == truncate_js_primitive_to_untagged_op_untagged_kind::kBit
                        {
                            return V_Untagged::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Word32Select_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ConstOr_b5550(&raw mut (*Self::Asm::<Assembler_728f>(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_96e50(&raw mut (*Self::Asm::<Assembler_728f>(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(ConvertUntaggedToJSPrimitiveOp::input::<WordWithBits<32>>(convert)), ConstOrV_Word32_u32::new(0))), ConstOrV_Word32_u32::new(0), ConstOrV_Word32_u32::new(1)));
                        }
                    }
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kSmi => {
                        if op_eq_MaybeRegisterRepresentation(
                            (*convert).input_rep.base,
                            RegisterRepresentation::Word32().base,
                        ) && kind == truncate_js_primitive_to_untagged_op_untagged_kind::kInt32
                        {
                            return V_Untagged::new_T::<WordWithBits<32>>(ConvertUntaggedToJSPrimitiveOp::input::<
                                WordWithBits<32>,
                            >(convert));
                        }
                    }
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kBigInt
                    | convert_untagged_to_js_primitive_op_js_primitive_kind::kBoolean
                    | convert_untagged_to_js_primitive_op_js_primitive_kind::kString => {}
                    _ => {}
                }
            }
            let mut cst = Handle::<HeapObject>::new();
            if kind == truncate_js_primitive_to_untagged_op_untagged_kind::kInt32
                && (*(*this).matcher_).MatchHeapConstant(V::<Any>::new_T::<JSPrimitive>(input), &raw mut cst)
            {
                let mut optimized_out = internal_Tagged_c3d49::<OptimizedOut, Tagged_HeapObject>::new();
                if TryCast_OptimizedOut_HeapObject_Tagged(cst.internal_op_deref_const_34859(), &raw mut optimized_out) {
                    // OptimizedOut happens in dead code, so this truncation doesn't matter.
                    return V_Untagged::new_T::<WordWithBits<32>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Word32Constant_i32_b213f(
                            &raw mut (*Self::Asm::<Assembler_728f>(this))
                                .base_BlockOriginTrackingReducer_7550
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
                } else {
                    let mut hole = internal_Tagged_c3d49::<TheHole, Tagged_HeapObject>::new();
                    if TryCast_TheHole_HeapObject_Tagged(cst.internal_op_deref_const_34859(), &raw mut hole) {
                        // Holes are allowed for InputAssumptions::kNumberOrOddballOrHole.
                        // Hole->Undefined->NaN->0.
                        return V_Untagged::new_T::<WordWithBits<32>>(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter_dc6c>,
                        >::turboshaft_Word32Constant_i32_b213f(
                            &raw mut (*Self::Asm::<Assembler_728f>(this))
                                .base_BlockOriginTrackingReducer_7550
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
                        ));
                    } else {
                        let mut heap_number = internal_Tagged_c3d49::<HeapNumber, Tagged_HeapObject>::new();
                        if TryCast_HeapNumber_HeapObject_Tagged(
                            cst.internal_op_deref_const_34859(),
                            &raw mut heap_number,
                        ) {
                            return V_Untagged::new_T::<WordWithBits<32>>(AssemblerOpInterface::<
                                ReducerBase<GraphEmitter_dc6c>,
                            >::turboshaft_Word32Constant_i32_b213f(
                                &raw mut (*Self::Asm::<Assembler_728f>(this))
                                    .base_BlockOriginTrackingReducer_7550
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
                                DoubleToInt32(HeapNumber::value(heap_number.op_arrow())),
                            ));
                        } else {
                            let mut oddball = internal_Tagged_c3d49::<Oddball, Tagged_HeapObject>::new();
                            if TryCast_Oddball_HeapObject_Tagged(cst.internal_op_deref_const_34859(), &raw mut oddball)
                            {
                                return V_Untagged::new_T::<WordWithBits<32>>(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitter_dc6c>,
                                >::turboshaft_Word32Constant_i32_b213f(
                                    &raw mut (*Self::Asm::<Assembler_728f>(this))
                                        .base_BlockOriginTrackingReducer_7550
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
                                    DoubleToInt32(Oddball::to_number_raw(oddball.op_arrow())),
                                ));
                            }
                        }
                    }
                }
            }
        }
        V_Untagged::new_OpIndex(
            UniformReducerAdapter::<ValueNumberingReducer_ee82>::ReduceTruncateJSPrimitiveToUntagged_V_JSPrimitive_d167(
                this as *mut UniformReducerAdapter<ValueNumberingReducer_ee82>,
                input,
                kind,
                input_assumptions,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceTruncateJSPrimitiveToWord32OrDeopt_V_JSPrimitive_V_EagerFrameState_JSPrimitiveKind_d4e1c(
        this: *mut Self,
        input: V<JSPrimitive>,
        frame_state: V<EagerFrameState>,
        input_requirement: ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
        feedback: *const FeedbackSource,
    ) -> V<WordWithBits<32>> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            // Fold TruncateJSPrimitiveToWord32OrDeopt(ConvertUntaggedToJSPrimitive(x))
            // -> x if the conversion kinds are compatible.
            let convert = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConvertUntaggedToJSPrimitiveOp, { OperationT::<ConvertUntaggedToJSPrimitiveOp>::turboshaft_opcode_dda99 }>(V_AnyOrNone::new_T::<JSPrimitive>(input));
            if !convert.is_null() {
                let is_valid_conversion: bool = if input_requirement
                    == convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kSmi
                {
                    (*convert).kind == convert_untagged_to_js_primitive_op_js_primitive_kind::kSmi
                } else {
                    op_eq_JSPrimitiveKind_52d9((*convert).kind, turboshaft_any_of_da08d::<ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind, __tuple_impl_0ce5>::new_JSPrimitiveKind_ref(&convert_untagged_to_js_primitive_op_js_primitive_kind::kSmi, &convert_untagged_to_js_primitive_op_js_primitive_kind::kNumber, &convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumber))
                };
                if is_valid_conversion
                    && op_eq_MaybeRegisterRepresentation(
                        (*convert).input_rep.base,
                        RegisterRepresentation::Word32().base,
                    )
                {
                    return ConvertUntaggedToJSPrimitiveOp::input::<WordWithBits<32>>(convert);
                }
            }
        }
        V::<WordWithBits<32>>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_ee82>::ReduceTruncateJSPrimitiveToWord32OrDeopt_V_JSPrimitive_9ead(this as *mut UniformReducerAdapter<ValueNumberingReducer_ee82>, input, frame_state, input_requirement, *feedback))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceChangeOrDeopt_V_Untagged_V_EagerFrameState_Kind_CheckForMinus_7990a(
        this: *mut Self,
        input: V_Untagged,
        frame_state: V<EagerFrameState>,
        kind: ChangeOrDeoptOp_Kind,
        minus_zero_mode: CheckForMinusZeroMode,
        feedback: *const FeedbackSource,
    ) -> V_Untagged {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            if kind == change_or_deopt_op_kind::kFloat64ToInt32 {
                let mut cst = 0.0f64;
                if (*(*this).matcher_)
                    .MatchFloat64Constant(V::<Any>::new_T::<UntaggedUnion<Word, Float>>(input), &raw mut cst)
                    && IsInt32Double(cst)
                {
                    return V_Untagged::new_T::<WordWithBits<32>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Word32Constant_i32_b213f(
                            &raw mut (*Self::Asm::<Assembler_728f>(this))
                                .base_BlockOriginTrackingReducer_7550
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
                            rt::f64_to_i32(cst),
                        ),
                    );
                }
            }
        }
        V_Untagged::new_OpIndex(
            UniformReducerAdapter::<ValueNumberingReducer_ee82>::ReduceChangeOrDeopt_V_Untagged_451f(
                this as *mut UniformReducerAdapter<ValueNumberingReducer_ee82>,
                input,
                frame_state,
                kind,
                minus_zero_mode,
                *feedback,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceObjectIs_V_Object_Kind_InputAssumptions_622ca(
        this: *mut Self,
        input: V<Object>,
        kind: ObjectIsOp_Kind,
        input_assumptions: ObjectIsOp_InputAssumptions,
    ) -> OpIndex {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            match kind {
                object_is_op_kind::kSmi
                | object_is_op_kind::kArrayBufferView
                | object_is_op_kind::kBigInt
                | object_is_op_kind::kBigInt64
                | object_is_op_kind::kCallable
                | object_is_op_kind::kConstructor
                | object_is_op_kind::kDetectableCallable
                | object_is_op_kind::kInternalizedString
                | object_is_op_kind::kReceiver
                | object_is_op_kind::kReceiverOrNullOrUndefined
                | object_is_op_kind::kString
                | object_is_op_kind::kStringOrStringWrapper
                | object_is_op_kind::kStringOrOddball
                | object_is_op_kind::kSymbol
                | object_is_op_kind::kUndetectable
                | object_is_op_kind::kNonCallable
                | object_is_op_kind::kNumber
                | object_is_op_kind::kNumberOrUndefined
                | object_is_op_kind::kNumberFitsInt32
                | object_is_op_kind::kNumberOrBigInt => {
                    if kind == object_is_op_kind::kSmi {
                        match Assembler_728f::DecideObjectIsSmi(Self::Asm::<Assembler_728f>(this), input) {
                            is_smi_decision::kTrue => return AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Word32Constant_i32_b213f(&raw mut (*Self::Asm::<Assembler_728f>(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, 1).base,
                            is_smi_decision::kFalse => return AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Word32Constant_i32_b213f(&raw mut (*Self::Asm::<Assembler_728f>(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, 0).base,
                            is_smi_decision::kUnknown => break 'no_change,
                            _ => {}
                        }
                    }
                    if matches!(
                        kind,
                        object_is_op_kind::kSmi
                            | object_is_op_kind::kArrayBufferView
                            | object_is_op_kind::kBigInt
                            | object_is_op_kind::kBigInt64
                            | object_is_op_kind::kCallable
                            | object_is_op_kind::kConstructor
                            | object_is_op_kind::kDetectableCallable
                            | object_is_op_kind::kInternalizedString
                            | object_is_op_kind::kReceiver
                            | object_is_op_kind::kReceiverOrNullOrUndefined
                            | object_is_op_kind::kString
                            | object_is_op_kind::kStringOrStringWrapper
                            | object_is_op_kind::kStringOrOddball
                            | object_is_op_kind::kSymbol
                            | object_is_op_kind::kUndetectable
                            | object_is_op_kind::kNonCallable
                    ) {
                        match Assembler_728f::DecideObjectIsSmi(Self::Asm::<Assembler_728f>(this), input) {
                            is_smi_decision::kTrue => return AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Word32Constant_i32_b213f(&raw mut (*Self::Asm::<Assembler_728f>(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, 0).base,
                            is_smi_decision::kFalse | is_smi_decision::kUnknown => break 'no_change,
                            _ => {}
                        }
                    }
                    match Assembler_728f::DecideObjectIsSmi(Self::Asm::<Assembler_728f>(this), input) {
                        is_smi_decision::kTrue => return AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Word32Constant_i32_b213f(&raw mut (*Self::Asm::<Assembler_728f>(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, 1).base,
                        is_smi_decision::kFalse | is_smi_decision::kUnknown => break 'no_change,
                        _ => {}
                    }
                }
                _ => {}
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        UniformReducerAdapter::<ValueNumberingReducer_ee82>::turboshaft_ReduceObjectIs_V_Object_Kind_InputAssumptions_V_Object_Kind_InputAssumptions_147_b96c7(this as *mut UniformReducerAdapter<ValueNumberingReducer_ee82>, input, kind, input_assumptions)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWordBinopDeoptOnOverflow_V_Word_V_Word_V_EagerFrameState_Kind_WordRepres_d05ca(
        this: *mut Self,
        left: V<Word>,
        right: V<Word>,
        frame_state: V<EagerFrameState>,
        kind: WordBinopDeoptOnOverflowOp_Kind,
        rep: WordRepresentation,
        feedback: FeedbackSource,
        mode: CheckForMinusZeroMode,
    ) -> V<Word> {
        let mut right_cst: i32 = 0;
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            if WordBinopDeoptOnOverflowOp::IsCommutative(kind)
                && (*(*this).matcher_)
                    .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Word>(left))
                && !(*(*this).matcher_)
                    .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Word>(right))
            {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_WordBinopDeoptOnOverflow_V_Word_V_Word_V_EagerFrameState_Kind_WordRepres_81260(&raw mut (*Self::Asm::<Assembler_728f>(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, right, left, frame_state, kind, rep, feedback, mode);
            }
            // Trying to remove unnecessary checks for minus 0 in multiplications. Note
            // that the only way to get a -0 here is if we have a negative number
            // multiplied by 0.
            if mode == check_for_minus_zero_mode::kCheckForMinusZero
                && kind == word_binop_deopt_on_overflow_op_kind::kSignedMul
            {
                let mut cst: i32 = 0;
                if ((*(*this).matcher_)
                    .MatchIntegralWord32Constant_i32_ptr(V::<Any>::new_T::<Word>(left), &raw mut cst)
                    && cst > 0)
                    || ((*(*this).matcher_)
                        .MatchIntegralWord32Constant_i32_ptr(V::<Any>::new_T::<Word>(right), &raw mut cst)
                        && cst > 0)
                {
                    // At least one side is strictly positive ==> this multiplication cannot
                    // produce -0.
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_WordBinopDeoptOnOverflow_V_Word_V_Word_V_EagerFrameState_Kind_WordRepres_81260(&raw mut (*Self::Asm::<Assembler_728f>(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, left, right, frame_state, kind, rep, feedback, check_for_minus_zero_mode::kDontCheckForMinusZero);
                }
            }
            // TODO(dmercadier): consider also supporting Word64 rep for this
            // optimization.
            if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base)
                && kind == word_binop_deopt_on_overflow_op_kind::kSignedAdd
                && (*(*this).matcher_)
                    .MatchIntegralWord32Constant_i32_ptr(V::<Any>::new_T::<Word>(right), &raw mut right_cst)
            {
                // (x + a) + b => x + (a + b) where a and b are constants and have the
                // same sign.
                let left_input = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_d4c35::<WordBinopDeoptOnOverflowOp, { turboshaft_mask_dc9b0 }, { OpMaskT_e7a9::turboshaft_value_65084 }>(V_AnyOrNone::new_T::<Word>(left));
                if !left_input.is_null() {
                    let mut left_cst: i32 = 0;
                    if (*(*this).matcher_).MatchIntegralWord32Constant_i32_ptr(
                        V::<Any>::new_T::<Word>(WordBinopDeoptOnOverflowOp::right_Word(left_input)),
                        &raw mut left_cst,
                    ) && (right_cst >= 0) == (left_cst >= 0)
                    {
                        let mut left_plus_right: i32 = 0;
                        let overflow = SignedAddOverflow32(left_cst, right_cst, &raw mut left_plus_right);
                        if !overflow {
                            return V::<Word>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_dc6c>>::turboshaft_Word32SignedAddDeoptOnOverflow_ConstOrV_Word32_u32_ConstOrV_Word32_u32_V_Eager_ab290(&raw mut (*Self::Asm::<Assembler_728f>(this)).base_BlockOriginTrackingReducer_7550.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(WordBinopDeoptOnOverflowOp::left_Word32(left_input)), ConstOrV_Word32_u32::new(left_plus_right as u32), frame_state, feedback, check_for_minus_zero_mode::kDontCheckForMinusZero));
                        }
                    }
                }
            }
        }
        V::<Word>::new_OpIndex(
            UniformReducerAdapter::<ValueNumberingReducer_ee82>::ReduceWordBinopDeoptOnOverflow_V_Word_V_Word_68b6(
                this as *mut UniformReducerAdapter<ValueNumberingReducer_ee82>,
                left,
                right,
                frame_state,
                kind,
                rep,
                feedback,
                mode,
            ),
        )
    }
}

pub type SimplifiedOptimizationReducer_52fc =
    SimplifiedOptimizationReducer<VariableReducer<EmitProjectionReducer<ValueNumberingReducer_ed69>>>;

impl SimplifiedOptimizationReducer_52fc {
    #[inline]
    pub unsafe fn turboshaft_ctor_74e29(this: *mut Self) {
        VariableReducer::<EmitProjectionReducer<ValueNumberingReducer_ed69>>::turboshaft_ctor_90e74(
            this as *mut VariableReducer<EmitProjectionReducer<ValueNumberingReducer_ed69>>,
        );
        (*this).matcher_ = AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::matcher(
            &raw const (*Self::Asm::<Assembler_ee4f>(this))
                .base_ExplicitTruncationReducer_14fc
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

    #[inline]
    pub unsafe fn turboshaft_dtor_12ab3(this: *mut Self) {
        VariableReducer::<EmitProjectionReducer<ValueNumberingReducer_ed69>>::turboshaft_dtor_44a91(
            this as *mut VariableReducer<EmitProjectionReducer<ValueNumberingReducer_ed69>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceTruncateJSPrimitiveToUntagged_V_JSPrimitive_UntaggedKind_InputAssumptions_8b8c7(
        this: *mut Self,
        input: V<JSPrimitive>,
        kind: TruncateJSPrimitiveToUntaggedOp_UntaggedKind,
        input_assumptions: TruncateJSPrimitiveToUntaggedOp_InputAssumptions,
    ) -> V_Untagged {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            let convert = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConvertUntaggedToJSPrimitiveOp, { OperationT::<ConvertUntaggedToJSPrimitiveOp>::turboshaft_opcode_dda99 }>(V_AnyOrNone::new_T::<JSPrimitive>(input));
            if !convert.is_null() {
                match (*convert).kind {
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumber
                    | convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumberOrUndefined
                    | convert_untagged_to_js_primitive_op_js_primitive_kind::kNumber => {
                        if input_assumptions == truncate_js_primitive_to_untagged_op_input_assumptions::kNumberOrOddball
                        {
                            // There is an unnecessary convertion to JSPrimitive. We'll bypass
                            // it and simply to an untagged conversion/truncation.
                            match multi_c3bb((*convert).input_rep, kind) {
                                3 => return V_Untagged::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_JSTruncateFloat64ToWord32_ConstOrV_Float64_f64_4c6d6(&raw mut (*Self::Asm::<Assembler_ee4f>(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Float64_f64::new_Float64(ConvertUntaggedToJSPrimitiveOp::input::<FloatWithBits<64>>(convert)))),
                                _ => {
                                    // TODO(dmercadier): support more cases.
                                }
                            }
                        }
                        if (*convert).input_interpretation
                            == convert_untagged_to_js_primitive_op_input_interpretation::kSigned
                            && op_eq_MaybeRegisterRepresentation(
                                (*convert).input_rep.base,
                                RegisterRepresentation::Word32().base,
                            )
                            && kind == truncate_js_primitive_to_untagged_op_untagged_kind::kInt32
                        {
                            // Signed conversion from Word32 to Number and back to Word32 can be
                            // completely replaced with the original input.
                            return V_Untagged::new_T::<WordWithBits<32>>(ConvertUntaggedToJSPrimitiveOp::input::<
                                WordWithBits<32>,
                            >(convert));
                        }
                        // When converting to a single bit, signedness doesn't matter.
                        if op_eq_MaybeRegisterRepresentation(
                            (*convert).input_rep.base,
                            RegisterRepresentation::Word32().base,
                        ) && kind == truncate_js_primitive_to_untagged_op_untagged_kind::kBit
                        {
                            return V_Untagged::new_T::<WordWithBits<32>>(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32Select_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ConstOr_0e9bd(&raw mut (*Self::Asm::<Assembler_ee4f>(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_a2c3e(&raw mut (*Self::Asm::<Assembler_ee4f>(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(ConvertUntaggedToJSPrimitiveOp::input::<WordWithBits<32>>(convert)), ConstOrV_Word32_u32::new(0))), ConstOrV_Word32_u32::new(0), ConstOrV_Word32_u32::new(1)));
                        }
                    }
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kSmi => {
                        if op_eq_MaybeRegisterRepresentation(
                            (*convert).input_rep.base,
                            RegisterRepresentation::Word32().base,
                        ) && kind == truncate_js_primitive_to_untagged_op_untagged_kind::kInt32
                        {
                            return V_Untagged::new_T::<WordWithBits<32>>(ConvertUntaggedToJSPrimitiveOp::input::<
                                WordWithBits<32>,
                            >(convert));
                        }
                    }
                    convert_untagged_to_js_primitive_op_js_primitive_kind::kBigInt
                    | convert_untagged_to_js_primitive_op_js_primitive_kind::kBoolean
                    | convert_untagged_to_js_primitive_op_js_primitive_kind::kString => {}
                    _ => {}
                }
            }
            let mut cst = Handle::<HeapObject>::new();
            if kind == truncate_js_primitive_to_untagged_op_untagged_kind::kInt32
                && (*(*this).matcher_).MatchHeapConstant(V::<Any>::new_T::<JSPrimitive>(input), &raw mut cst)
            {
                let mut optimized_out = internal_Tagged_c3d49::<OptimizedOut, Tagged_HeapObject>::new();
                if TryCast_OptimizedOut_HeapObject_Tagged(cst.internal_op_deref_const_34859(), &raw mut optimized_out) {
                    // OptimizedOut happens in dead code, so this truncation doesn't matter.
                    return V_Untagged::new_T::<WordWithBits<32>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32Constant_i32_492ca(
                            &raw mut (*Self::Asm::<Assembler_ee4f>(this))
                                .base_ExplicitTruncationReducer_14fc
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
                } else {
                    let mut hole = internal_Tagged_c3d49::<TheHole, Tagged_HeapObject>::new();
                    if TryCast_TheHole_HeapObject_Tagged(cst.internal_op_deref_const_34859(), &raw mut hole) {
                        // Holes are allowed for InputAssumptions::kNumberOrOddballOrHole.
                        // Hole->Undefined->NaN->0.
                        return V_Untagged::new_T::<WordWithBits<32>>(AssemblerOpInterface::<
                            ReducerBase<GraphEmitter_12ff>,
                        >::turboshaft_Word32Constant_i32_492ca(
                            &raw mut (*Self::Asm::<Assembler_ee4f>(this))
                                .base_ExplicitTruncationReducer_14fc
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            0,
                        ));
                    } else {
                        let mut heap_number = internal_Tagged_c3d49::<HeapNumber, Tagged_HeapObject>::new();
                        if TryCast_HeapNumber_HeapObject_Tagged(
                            cst.internal_op_deref_const_34859(),
                            &raw mut heap_number,
                        ) {
                            return V_Untagged::new_T::<WordWithBits<32>>(AssemblerOpInterface::<
                                ReducerBase<GraphEmitter_12ff>,
                            >::turboshaft_Word32Constant_i32_492ca(
                                &raw mut (*Self::Asm::<Assembler_ee4f>(this))
                                    .base_ExplicitTruncationReducer_14fc
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base
                                    .base,
                                DoubleToInt32(HeapNumber::value(heap_number.op_arrow())),
                            ));
                        } else {
                            let mut oddball = internal_Tagged_c3d49::<Oddball, Tagged_HeapObject>::new();
                            if TryCast_Oddball_HeapObject_Tagged(cst.internal_op_deref_const_34859(), &raw mut oddball)
                            {
                                return V_Untagged::new_T::<WordWithBits<32>>(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitter_12ff>,
                                >::turboshaft_Word32Constant_i32_492ca(
                                    &raw mut (*Self::Asm::<Assembler_ee4f>(this))
                                        .base_ExplicitTruncationReducer_14fc
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base
                                        .base,
                                    DoubleToInt32(Oddball::to_number_raw(oddball.op_arrow())),
                                ));
                            }
                        }
                    }
                }
            }
        }
        V_Untagged::new_OpIndex(
            UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceTruncateJSPrimitiveToUntagged_V_JSPrimitive_41da(
                this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
                input,
                kind,
                input_assumptions,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceTruncateJSPrimitiveToWord32OrDeopt_V_JSPrimitive_V_EagerFrameState_JSPrimitiveKind_ca329(
        this: *mut Self,
        input: V<JSPrimitive>,
        frame_state: V<EagerFrameState>,
        input_requirement: ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
        feedback: *const FeedbackSource,
    ) -> V<WordWithBits<32>> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            // Fold TruncateJSPrimitiveToWord32OrDeopt(ConvertUntaggedToJSPrimitive(x))
            // -> x if the conversion kinds are compatible.
            let convert = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConvertUntaggedToJSPrimitiveOp, { OperationT::<ConvertUntaggedToJSPrimitiveOp>::turboshaft_opcode_dda99 }>(V_AnyOrNone::new_T::<JSPrimitive>(input));
            if !convert.is_null() {
                let is_valid_conversion: bool = if input_requirement
                    == convert_js_primitive_to_untagged_or_deopt_op_js_primitive_kind::kSmi
                {
                    (*convert).kind == convert_untagged_to_js_primitive_op_js_primitive_kind::kSmi
                } else {
                    op_eq_JSPrimitiveKind_52d9((*convert).kind, turboshaft_any_of_da08d::<ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind, __tuple_impl_0ce5>::new_JSPrimitiveKind_ref(&convert_untagged_to_js_primitive_op_js_primitive_kind::kSmi, &convert_untagged_to_js_primitive_op_js_primitive_kind::kNumber, &convert_untagged_to_js_primitive_op_js_primitive_kind::kHeapNumber))
                };
                if is_valid_conversion
                    && op_eq_MaybeRegisterRepresentation(
                        (*convert).input_rep.base,
                        RegisterRepresentation::Word32().base,
                    )
                {
                    return ConvertUntaggedToJSPrimitiveOp::input::<WordWithBits<32>>(convert);
                }
            }
        }
        V::<WordWithBits<32>>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceTruncateJSPrimitiveToWord32OrDeopt_V_JSPrimitive_2e0b(this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>, input, frame_state, input_requirement, *feedback))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceChangeOrDeopt_V_Untagged_V_EagerFrameState_Kind_CheckForMinus_44025(
        this: *mut Self,
        input: V_Untagged,
        frame_state: V<EagerFrameState>,
        kind: ChangeOrDeoptOp_Kind,
        minus_zero_mode: CheckForMinusZeroMode,
        feedback: *const FeedbackSource,
    ) -> V_Untagged {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            if kind == change_or_deopt_op_kind::kFloat64ToInt32 {
                let mut cst = 0.0f64;
                if (*(*this).matcher_)
                    .MatchFloat64Constant(V::<Any>::new_T::<UntaggedUnion<Word, Float>>(input), &raw mut cst)
                    && IsInt32Double(cst)
                {
                    return V_Untagged::new_T::<WordWithBits<32>>(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32Constant_i32_492ca(
                            &raw mut (*Self::Asm::<Assembler_ee4f>(this))
                                .base_ExplicitTruncationReducer_14fc
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base
                                .base,
                            rt::f64_to_i32(cst),
                        ),
                    );
                }
            }
        }
        V_Untagged::new_OpIndex(
            UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChangeOrDeopt_V_Untagged_ebf3(
                this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
                input,
                frame_state,
                kind,
                minus_zero_mode,
                *feedback,
            ),
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceConvert_V_Object_Kind_Kind_8826b(
        this: *mut Self,
        input: V<Object>,
        from: ConvertOp_Kind,
        to: ConvertOp_Kind,
    ) -> V<Object> {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            if to == convert_op_kind::kHeapObject {
                match Assembler_ee4f::DecideObjectIsSmi(Self::Asm::<Assembler_ee4f>(this), input) {
                    is_smi_decision::kFalse => return input,
                    is_smi_decision::kTrue => return V::<Object>::new_T::<HeapNumber>(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_ConvertInt32ToHeapNumber_V_Word32_437fd(&raw mut (*Self::Asm::<Assembler_ee4f>(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_UntagSmi_V_Smi_75e86(&raw mut (*Self::Asm::<Assembler_ee4f>(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, V::<Smi>::Cast_T::<Object>(input)))),
                    is_smi_decision::kUnknown => {}
                    _ => {}
                }
            }
            if to == convert_op_kind::kSmi
                && Assembler_ee4f::DecideObjectIsSmi(Self::Asm::<Assembler_ee4f>(this), input) == is_smi_decision::kTrue
            {
                return input;
            }
        }
        V::<Object>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_ed69>::turboshaft_ReduceConvert_V_Object_Kind_Kind_V_Object_Kind_Kind_147_f1dc2(this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>, input, from, to))
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceObjectIs_V_Object_Kind_InputAssumptions_5f2e6(
        this: *mut Self,
        input: V<Object>,
        kind: ObjectIsOp_Kind,
        input_assumptions: ObjectIsOp_InputAssumptions,
    ) -> OpIndex {
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            match kind {
                object_is_op_kind::kSmi
                | object_is_op_kind::kArrayBufferView
                | object_is_op_kind::kBigInt
                | object_is_op_kind::kBigInt64
                | object_is_op_kind::kCallable
                | object_is_op_kind::kConstructor
                | object_is_op_kind::kDetectableCallable
                | object_is_op_kind::kInternalizedString
                | object_is_op_kind::kReceiver
                | object_is_op_kind::kReceiverOrNullOrUndefined
                | object_is_op_kind::kString
                | object_is_op_kind::kStringOrStringWrapper
                | object_is_op_kind::kStringOrOddball
                | object_is_op_kind::kSymbol
                | object_is_op_kind::kUndetectable
                | object_is_op_kind::kNonCallable
                | object_is_op_kind::kNumber
                | object_is_op_kind::kNumberOrUndefined
                | object_is_op_kind::kNumberFitsInt32
                | object_is_op_kind::kNumberOrBigInt => {
                    if kind == object_is_op_kind::kSmi {
                        match Assembler_ee4f::DecideObjectIsSmi(Self::Asm::<Assembler_ee4f>(this), input) {
                            is_smi_decision::kTrue => return AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32Constant_i32_492ca(&raw mut (*Self::Asm::<Assembler_ee4f>(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, 1).base,
                            is_smi_decision::kFalse => return AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32Constant_i32_492ca(&raw mut (*Self::Asm::<Assembler_ee4f>(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, 0).base,
                            is_smi_decision::kUnknown => break 'no_change,
                            _ => {}
                        }
                    }
                    if matches!(
                        kind,
                        object_is_op_kind::kSmi
                            | object_is_op_kind::kArrayBufferView
                            | object_is_op_kind::kBigInt
                            | object_is_op_kind::kBigInt64
                            | object_is_op_kind::kCallable
                            | object_is_op_kind::kConstructor
                            | object_is_op_kind::kDetectableCallable
                            | object_is_op_kind::kInternalizedString
                            | object_is_op_kind::kReceiver
                            | object_is_op_kind::kReceiverOrNullOrUndefined
                            | object_is_op_kind::kString
                            | object_is_op_kind::kStringOrStringWrapper
                            | object_is_op_kind::kStringOrOddball
                            | object_is_op_kind::kSymbol
                            | object_is_op_kind::kUndetectable
                            | object_is_op_kind::kNonCallable
                    ) {
                        match Assembler_ee4f::DecideObjectIsSmi(Self::Asm::<Assembler_ee4f>(this), input) {
                            is_smi_decision::kTrue => return AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32Constant_i32_492ca(&raw mut (*Self::Asm::<Assembler_ee4f>(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, 0).base,
                            is_smi_decision::kFalse | is_smi_decision::kUnknown => break 'no_change,
                            _ => {}
                        }
                    }
                    match Assembler_ee4f::DecideObjectIsSmi(Self::Asm::<Assembler_ee4f>(this), input) {
                        is_smi_decision::kTrue => return AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32Constant_i32_492ca(&raw mut (*Self::Asm::<Assembler_ee4f>(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, 1).base,
                        is_smi_decision::kFalse | is_smi_decision::kUnknown => break 'no_change,
                        _ => {}
                    }
                }
                _ => {}
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        UniformReducerAdapter::<ValueNumberingReducer_ed69>::turboshaft_ReduceObjectIs_V_Object_Kind_InputAssumptions_V_Object_Kind_InputAssumptions_147_9f30f(this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>, input, kind, input_assumptions)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceWordBinopDeoptOnOverflow_V_Word_V_Word_V_EagerFrameState_Kind_WordRepres_c8431(
        this: *mut Self,
        left: V<Word>,
        right: V<Word>,
        frame_state: V<EagerFrameState>,
        kind: WordBinopDeoptOnOverflowOp_Kind,
        rep: WordRepresentation,
        feedback: FeedbackSource,
        mode: CheckForMinusZeroMode,
    ) -> V<Word> {
        let mut right_cst: i32 = 0;
        'no_change: {
            if ShouldSkipOptimizationStep() {
                break 'no_change;
            }
            if WordBinopDeoptOnOverflowOp::IsCommutative(kind)
                && (*(*this).matcher_)
                    .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Word>(left))
                && !(*(*this).matcher_)
                    .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_T::<Word>(right))
            {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_WordBinopDeoptOnOverflow_V_Word_V_Word_V_EagerFrameState_Kind_WordRepres_e2792(&raw mut (*Self::Asm::<Assembler_ee4f>(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, right, left, frame_state, kind, rep, feedback, mode);
            }
            // Trying to remove unnecessary checks for minus 0 in multiplications. Note
            // that the only way to get a -0 here is if we have a negative number
            // multiplied by 0.
            if mode == check_for_minus_zero_mode::kCheckForMinusZero
                && kind == word_binop_deopt_on_overflow_op_kind::kSignedMul
            {
                let mut cst: i32 = 0;
                if ((*(*this).matcher_)
                    .MatchIntegralWord32Constant_i32_ptr(V::<Any>::new_T::<Word>(left), &raw mut cst)
                    && cst > 0)
                    || ((*(*this).matcher_)
                        .MatchIntegralWord32Constant_i32_ptr(V::<Any>::new_T::<Word>(right), &raw mut cst)
                        && cst > 0)
                {
                    // At least one side is strictly positive ==> this multiplication cannot
                    // produce -0.
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_WordBinopDeoptOnOverflow_V_Word_V_Word_V_EagerFrameState_Kind_WordRepres_e2792(&raw mut (*Self::Asm::<Assembler_ee4f>(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, left, right, frame_state, kind, rep, feedback, check_for_minus_zero_mode::kDontCheckForMinusZero);
                }
            }
            // TODO(dmercadier): consider also supporting Word64 rep for this
            // optimization.
            if op_eq_MaybeRegisterRepresentation(rep.base.base, WordRepresentation::Word32().base.base)
                && kind == word_binop_deopt_on_overflow_op_kind::kSignedAdd
                && (*(*this).matcher_)
                    .MatchIntegralWord32Constant_i32_ptr(V::<Any>::new_T::<Word>(right), &raw mut right_cst)
            {
                // (x + a) + b => x + (a + b) where a and b are constants and have the
                // same sign.
                let left_input = (*(*this).matcher_).turboshaft_TryCast_V_AnyOrNone_const_100_d4c35::<WordBinopDeoptOnOverflowOp, { turboshaft_mask_dc9b0 }, { OpMaskT_e7a9::turboshaft_value_65084 }>(V_AnyOrNone::new_T::<Word>(left));
                if !left_input.is_null() {
                    let mut left_cst: i32 = 0;
                    if (*(*this).matcher_).MatchIntegralWord32Constant_i32_ptr(
                        V::<Any>::new_T::<Word>(WordBinopDeoptOnOverflowOp::right_Word(left_input)),
                        &raw mut left_cst,
                    ) && (right_cst >= 0) == (left_cst >= 0)
                    {
                        let mut left_plus_right: i32 = 0;
                        let overflow = SignedAddOverflow32(left_cst, right_cst, &raw mut left_plus_right);
                        if !overflow {
                            return V::<Word>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_12ff>>::turboshaft_Word32SignedAddDeoptOnOverflow_ConstOrV_Word32_u32_ConstOrV_Word32_u32_V_Eager_3dad7(&raw mut (*Self::Asm::<Assembler_ee4f>(this)).base_ExplicitTruncationReducer_14fc.base.base.base.base.base.base.base.base, ConstOrV_Word32_u32::new_Word32(WordBinopDeoptOnOverflowOp::left_Word32(left_input)), ConstOrV_Word32_u32::new(left_plus_right as u32), frame_state, feedback, check_for_minus_zero_mode::kDontCheckForMinusZero));
                        }
                    }
                }
            }
        }
        V::<Word>::new_OpIndex(
            UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceWordBinopDeoptOnOverflow_V_Word_V_Word_2731(
                this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
                left,
                right,
                frame_state,
                kind,
                rep,
                feedback,
                mode,
            ),
        )
    }
}

impl<Next: Copy> SimplifiedOptimizationReducer<Next> {
    #[inline]
    pub unsafe fn Asm<T: Copy>(this: *mut Self) -> *mut T { (this as *mut u8).sub(32) as *mut T }
}
