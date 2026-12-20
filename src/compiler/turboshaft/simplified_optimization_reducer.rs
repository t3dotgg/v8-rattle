// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/simplified-optimization-reducer.h

use crate::src::base::bits::signed_add_overflow32;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::CheckForMinusZeroMode;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, AssemblerSimplifiedOptimizationReducer, AssemblerTurbolevEarlyLoweringReducer,
    AssemblerWasmInJSInliningReducer, Construct, Destroy, EmitProjectionReducer,
    GraphEmitterSimplifiedOptimizationReducer, GraphEmitterTurbolevEarlyLoweringReducer,
    GraphEmitterWasmInJSInliningReducer, ReducerBase,
};
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrVFloat64, ConstOrVWord32, EagerFrameState, FloatWithBits, OpIndex, UntaggedUnionWord32, V, VAnyOrNone,
    VUntagged, WordWithBits,
};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{
    ChangeOrDeoptOpKind, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, ConvertOpKind,
    ConvertUntaggedToJSPrimitiveOp, ConvertUntaggedToJSPrimitiveOpInputInterpretation,
    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, IsSmiDecision, OPERATION_T_OPCODE, OP_MASK_T_MASK_1095216660735,
    ObjectIsOpInputAssumptions, ObjectIsOpKind, OpMaskT123, OperationT,
    TruncateJSPrimitiveToUntaggedOpInputAssumptions, TruncateJSPrimitiveToUntaggedOpUntaggedKind,
    WordBinopDeoptOnOverflowOp, WordBinopDeoptOnOverflowOpKind,
};
use crate::src::compiler::turboshaft::representations::{
    MAX_VALUE, MultiSwitch, RegisterRepresentation, WordRepresentation, eq,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::{MultiSwitchIntegral, any_of_3, eq_4, multi_2, should_skip_optimization_step};
use crate::src::compiler::turboshaft::value_numbering_reducer::{
    ValueNumberingReducerSimplifiedOptimizationReducer, ValueNumberingReducerTurbolevEarlyLoweringReducer,
    ValueNumberingReducerWasmInJSInliningReducer,
};
use crate::src::compiler::turboshaft::variable_reducer::{
    VariableReducer,
    VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer,
};
use crate::src::handles::handles::Handle;
use crate::src::numbers::conversions::{double_to_int32, is_int32_double};
use crate::src::objects::casting::try_cast;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::{OptimizedOut, TheHole};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Oddball;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::src::objects::union::UnionHeapNumberBigInt_2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOptimizationReducer<Next> {
    pub base: Next,
    pub matcher: *const OperationMatcher,
}

impl SimplifiedOptimizationReducer<EmitProjectionReducer<ValueNumberingReducerWasmInJSInliningReducer>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EmitProjectionReducer::<ValueNumberingReducerWasmInJSInliningReducer>::construct::<
            AssemblerWasmInJSInliningReducer,
            (),
        >(this as *mut EmitProjectionReducer<ValueNumberingReducerWasmInJSInliningReducer>);
        (*this).matcher = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::matcher(
            &raw mut (*Self::asm::<AssemblerWasmInJSInliningReducer>(this)).base_reducer_stack
                as *const AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
        );
    }

    // TODO(dmercadier): support more optimization of Untagged->Tagged->Untagged
    // and Tagged->Untagged->Tagged.

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_untagged(
        this: *mut Self,
        input: V<UnionHeapNumberBigInt_2>,
        kind: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        input_assumptions: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> VUntagged {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let convert = (*(*this).matcher).try_cast::<ConvertUntaggedToJSPrimitiveOp, { OperationT::<ConvertUntaggedToJSPrimitiveOp>::OPCODE as u8 }>(VAnyOrNone::from_v_js_primitive(input));
            if !convert.is_null() {
                match (*convert).kind {
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumber
                    | ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumberOrUndefined
                    | ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number => {
                        if matches!(input_assumptions, TruncateJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball)
                        {
                            // There is an unnecessary convertion to JSPrimitive. We'll bypass
                            // it and simply to an untagged conversion/truncation.
                            match multi_2::<
                                RegisterRepresentation,
                                TruncateJSPrimitiveToUntaggedOpUntaggedKind,
                                MultiSwitchIntegral<TruncateJSPrimitiveToUntaggedOpUntaggedKind, 4>,
                                { MAX_VALUE },
                                MultiSwitch<RegisterRepresentation>,
                            >((*convert).input_rep, kind)
                            {
                                3 => {
                                    return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                                    >::js_truncate_float64_to_word32(
                                        &raw mut (*Self::asm::<AssemblerWasmInJSInliningReducer>(this))
                                            .base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                                            >,
                                        ConstOrVFloat64::from_v(ConvertUntaggedToJSPrimitiveOp::input::<
                                            FloatWithBits<64>,
                                        >(convert)),
                                    ));
                                }
                                _ => {
                                    // TODO(dmercadier): support more cases.
                                }
                            }
                        }
                        if matches!(
                            (*convert).input_interpretation,
                            ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed
                        ) && eq((*convert).input_rep.base, RegisterRepresentation::word32().base)
                            && matches!(kind, TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32)
                        {
                            // Signed conversion from Word32 to Number and back to Word32 can be
                            // completely replaced with the original input.
                            return VUntagged::from_v_word32_word_with_bits(ConvertUntaggedToJSPrimitiveOp::input::<
                                WordWithBits<32>,
                            >(convert));
                        }
                        // When converting to a single bit, signedness doesn't matter.
                        if eq((*convert).input_rep.base, RegisterRepresentation::word32().base)
                            && matches!(kind, TruncateJSPrimitiveToUntaggedOpUntaggedKind::Bit)
                        {
                            return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                            >::word32_select(
                                &raw mut (*Self::asm::<AssemblerWasmInJSInliningReducer>(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                                ConstOrVWord32::from_v(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                                >::word32_equal(
                                    &raw mut (*Self::asm::<AssemblerWasmInJSInliningReducer>(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                                    ConstOrVWord32::from_v(ConvertUntaggedToJSPrimitiveOp::input::<WordWithBits<32>>(
                                        convert,
                                    )),
                                    ConstOrVWord32::new(0),
                                )),
                                ConstOrVWord32::new(0),
                                ConstOrVWord32::new(1),
                            ));
                        }
                    }
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi => {
                        if eq((*convert).input_rep.base, RegisterRepresentation::word32().base)
                            && matches!(kind, TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32)
                        {
                            return VUntagged::from_v_word32_word_with_bits(ConvertUntaggedToJSPrimitiveOp::input::<
                                WordWithBits<32>,
                            >(convert));
                        }
                    }
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::BigInt
                    | ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Boolean
                    | ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::String => {}
                }
            }
            let mut cst = Handle::<HeapObject>::new();
            if matches!(kind, TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32)
                && (*(*this).matcher).match_heap_constant(V::<Any>::from_v_js_primitive(input), &raw mut cst)
            {
                let mut optimized_out = <Tagged<OptimizedOut>>::new();
                if try_cast::<
                    TaggedHeapObject,
                    Tagged<OptimizedOut>,
                    OptimizedOut,
                    HeapObject,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    false,
                >(cst.deref_heap_object(), &raw mut optimized_out)
                {
                    // OptimizedOut happens in dead code, so this truncation doesn't matter.
                    return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                    >::word32_constant_i32(
                        &raw mut (*Self::asm::<AssemblerWasmInJSInliningReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                        0,
                    ));
                } else {
                    let mut hole = <Tagged<TheHole>>::new();
                    if try_cast::<TaggedHeapObject, Tagged<TheHole>, TheHole, HeapObject, (), (), (), (), (), (), false>(
                        cst.deref_heap_object(),
                        &raw mut hole,
                    ) {
                        // Holes are allowed for InputAssumptions::NumberOrOddballOrHole.
                        // Hole->Undefined->nan->0.
                        return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                        >::word32_constant_i32(
                            &raw mut (*Self::asm::<AssemblerWasmInJSInliningReducer>(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                            0,
                        ));
                    } else {
                        let mut heap_number = <Tagged<HeapNumber>>::new();
                        if try_cast::<
                            TaggedHeapObject,
                            Tagged<HeapNumber>,
                            HeapNumber,
                            HeapObject,
                            (),
                            (),
                            (),
                            (),
                            (),
                            (),
                            false,
                        >(cst.deref_heap_object(), &raw mut heap_number)
                        {
                            return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                            >::word32_constant_i32(
                                &raw mut (*Self::asm::<AssemblerWasmInJSInliningReducer>(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                                double_to_int32(HeapNumber::value(heap_number.arrow())),
                            ));
                        } else {
                            let mut oddball = <Tagged<Oddball>>::new();
                            if try_cast::<
                                TaggedHeapObject,
                                Tagged<Oddball>,
                                Oddball,
                                HeapObject,
                                (),
                                (),
                                (),
                                (),
                                (),
                                (),
                                false,
                            >(cst.deref_heap_object(), &raw mut oddball)
                            {
                                return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                                >::word32_constant_i32(
                                    &raw mut (*Self::asm::<AssemblerWasmInJSInliningReducer>(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                                    double_to_int32(Oddball::to_number_raw(oddball.arrow())),
                                ));
                            }
                        }
                    }
                }
            }
        }
        VUntagged::from_op_index(UniformReducerAdapter::<ValueNumberingReducerWasmInJSInliningReducer>::reduce_truncate_js_primitive_to_untagged::<V<UnionHeapNumberBigInt_2>, EmitProjectionReducer<ValueNumberingReducerWasmInJSInliningReducer>, AssemblerWasmInJSInliningReducer, GraphEmitterWasmInJSInliningReducer, (), (), (), ReducerBase<GraphEmitterWasmInJSInliningReducer>>(this as *mut UniformReducerAdapter<ValueNumberingReducerWasmInJSInliningReducer>, input, kind, input_assumptions))
    }

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_word32_or_deopt(
        this: *mut Self,
        input: V<UnionHeapNumberBigInt_2>,
        frame_state: V<EagerFrameState>,
        input_requirement: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        feedback: *const FeedbackSource,
    ) -> V<WordWithBits<32>> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            // Fold truncate_js_primitive_to_word32_or_deopt(convert_untagged_to_js_primitive(x))
            // -> x if the conversion kinds are compatible.
            let convert = (*(*this).matcher).try_cast::<ConvertUntaggedToJSPrimitiveOp, { OperationT::<ConvertUntaggedToJSPrimitiveOp>::OPCODE as u8 }>(VAnyOrNone::from_v_js_primitive(input));
            if !convert.is_null() {
                let is_valid_conversion: bool =
                    if matches!(input_requirement, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Smi) {
                        matches!((*convert).kind, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi)
                    } else {
                        eq_4::<
                            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                        >(
                            (*convert).kind,
                            any_of_3::<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>::new(
                                &ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi,
                                &ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number,
                                &ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumber,
                            ),
                        )
                    };
                if is_valid_conversion && eq((*convert).input_rep.base, RegisterRepresentation::word32().base) {
                    return ConvertUntaggedToJSPrimitiveOp::input::<WordWithBits<32>>(convert);
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducerWasmInJSInliningReducer>::reduce_truncate_js_primitive_to_word32_or_deopt::<V<UnionHeapNumberBigInt_2>, V<EagerFrameState>, EmitProjectionReducer<ValueNumberingReducerWasmInJSInliningReducer>, AssemblerWasmInJSInliningReducer, GraphEmitterWasmInJSInliningReducer, (), (), (), ReducerBase<GraphEmitterWasmInJSInliningReducer>>(this as *mut UniformReducerAdapter<ValueNumberingReducerWasmInJSInliningReducer>, input, frame_state, input_requirement, *feedback))
    }

    #[inline]
    pub unsafe fn reduce_change_or_deopt(
        this: *mut Self,
        input: VUntagged,
        frame_state: V<EagerFrameState>,
        kind: ChangeOrDeoptOpKind,
        minus_zero_mode: CheckForMinusZeroMode,
        feedback: *const FeedbackSource,
    ) -> VUntagged {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            if matches!(kind, ChangeOrDeoptOpKind::Float64ToInt32) {
                let mut cst = 0.0f64;
                if (*(*this).matcher).match_float64_constant(V::<Any>::from_v_untagged(input), &raw mut cst)
                    && is_int32_double(cst)
                {
                    return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                    >::word32_constant_i32(
                        &raw mut (*Self::asm::<AssemblerWasmInJSInliningReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                        rt::f64_to_i32(cst),
                    ));
                }
            }
        }
        VUntagged::from_op_index(
            UniformReducerAdapter::<ValueNumberingReducerWasmInJSInliningReducer>::reduce_change_or_deopt::<
                VUntagged,
                V<EagerFrameState>,
                EmitProjectionReducer<ValueNumberingReducerWasmInJSInliningReducer>,
                AssemblerWasmInJSInliningReducer,
                GraphEmitterWasmInJSInliningReducer,
                (),
                (),
                (),
                ReducerBase<GraphEmitterWasmInJSInliningReducer>,
            >(
                this as *mut UniformReducerAdapter<ValueNumberingReducerWasmInJSInliningReducer>,
                input,
                frame_state,
                kind,
                minus_zero_mode,
                *feedback,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_convert(
        this: *mut Self,
        input: V<Object>,
        from: ConvertOpKind,
        to: ConvertOpKind,
    ) -> V<Object> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            if matches!(to, ConvertOpKind::HeapObject) {
                match AssemblerWasmInJSInliningReducer::decide_object_is_smi(
                    Self::asm::<AssemblerWasmInJSInliningReducer>(this),
                    input,
                ) {
                    IsSmiDecision::False => return input,
                    IsSmiDecision::True => {
                        return V::<Object>::from_v_heap_number(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                        >::convert_int32_to_heap_number(
                            &raw mut (*Self::asm::<AssemblerWasmInJSInliningReducer>(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                            AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::untag_smi(
                                &raw mut (*Self::asm::<AssemblerWasmInJSInliningReducer>(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                                V::<Smi>::cast::<Object>(input),
                            ),
                        ));
                    }
                    IsSmiDecision::Unknown => {}
                }
            }
            if matches!(to, ConvertOpKind::Smi)
                && matches!(
                    AssemblerWasmInJSInliningReducer::decide_object_is_smi(
                        Self::asm::<AssemblerWasmInJSInliningReducer>(this),
                        input
                    ),
                    IsSmiDecision::True
                )
            {
                return input;
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducerWasmInJSInliningReducer>::reduce_convert::<
            V<Object>,
            EmitProjectionReducer<ValueNumberingReducerWasmInJSInliningReducer>,
            AssemblerWasmInJSInliningReducer,
            GraphEmitterWasmInJSInliningReducer,
            (),
            (),
            (),
            ReducerBase<GraphEmitterWasmInJSInliningReducer>,
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducerWasmInJSInliningReducer>,
            input,
            from,
            to,
        ))
    }

    #[inline]
    pub unsafe fn reduce_object_is(
        this: *mut Self,
        input: V<Object>,
        kind: ObjectIsOpKind,
        input_assumptions: ObjectIsOpInputAssumptions,
    ) -> OpIndex {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            match kind {
                ObjectIsOpKind::Smi => {
                    match AssemblerWasmInJSInliningReducer::decide_object_is_smi(
                        Self::asm::<AssemblerWasmInJSInliningReducer>(this),
                        input,
                    ) {
                        IsSmiDecision::True => return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                        >::word32_constant_i32(
                            &raw mut (*Self::asm::<AssemblerWasmInJSInliningReducer>(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                            1,
                        )
                        .base,
                        IsSmiDecision::False => return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                        >::word32_constant_i32(
                            &raw mut (*Self::asm::<AssemblerWasmInJSInliningReducer>(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                            0,
                        )
                        .base,
                        IsSmiDecision::Unknown => {}
                    }
                }
                ObjectIsOpKind::ArrayBufferView
                | ObjectIsOpKind::BigInt
                | ObjectIsOpKind::BigInt64
                | ObjectIsOpKind::Callable
                | ObjectIsOpKind::Constructor
                | ObjectIsOpKind::DetectableCallable
                | ObjectIsOpKind::InternalizedString
                | ObjectIsOpKind::Receiver
                | ObjectIsOpKind::ReceiverOrNullOrUndefined
                | ObjectIsOpKind::String
                | ObjectIsOpKind::StringOrStringWrapper
                | ObjectIsOpKind::StringOrOddball
                | ObjectIsOpKind::Symbol
                | ObjectIsOpKind::Undetectable
                | ObjectIsOpKind::NonCallable => {
                    match AssemblerWasmInJSInliningReducer::decide_object_is_smi(
                        Self::asm::<AssemblerWasmInJSInliningReducer>(this),
                        input,
                    ) {
                        IsSmiDecision::True => return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                        >::word32_constant_i32(
                            &raw mut (*Self::asm::<AssemblerWasmInJSInliningReducer>(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                            0,
                        )
                        .base,
                        IsSmiDecision::False | IsSmiDecision::Unknown => {}
                    }
                }
                ObjectIsOpKind::Number
                | ObjectIsOpKind::NumberOrUndefined
                | ObjectIsOpKind::NumberFitsInt32
                | ObjectIsOpKind::NumberOrBigInt => {
                    match AssemblerWasmInJSInliningReducer::decide_object_is_smi(
                        Self::asm::<AssemblerWasmInJSInliningReducer>(this),
                        input,
                    ) {
                        IsSmiDecision::True => return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                        >::word32_constant_i32(
                            &raw mut (*Self::asm::<AssemblerWasmInJSInliningReducer>(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                            1,
                        )
                        .base,
                        IsSmiDecision::False | IsSmiDecision::Unknown => {}
                    }
                }
            }
        }
        UniformReducerAdapter::<ValueNumberingReducerWasmInJSInliningReducer>::reduce_object_is::<
            V<Object>,
            EmitProjectionReducer<ValueNumberingReducerWasmInJSInliningReducer>,
            AssemblerWasmInJSInliningReducer,
            GraphEmitterWasmInJSInliningReducer,
            (),
            (),
            (),
            ReducerBase<GraphEmitterWasmInJSInliningReducer>,
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducerWasmInJSInliningReducer>,
            input,
            kind,
            input_assumptions,
        )
    }

    #[inline]
    pub unsafe fn reduce_word_binop_deopt_on_overflow(
        this: *mut Self,
        left: V<UntaggedUnionWord32>,
        right: V<UntaggedUnionWord32>,
        frame_state: V<EagerFrameState>,
        kind: WordBinopDeoptOnOverflowOpKind,
        rep: WordRepresentation,
        feedback: FeedbackSource,
        mode: CheckForMinusZeroMode,
    ) -> V<UntaggedUnionWord32> {
        let mut right_cst: i32 = 0;
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            if WordBinopDeoptOnOverflowOp::is_commutative(kind)
                && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v(left))
                && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v(right))
            {
                return AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::word_binop_deopt_on_overflow(&raw mut (*Self::asm::<AssemblerWasmInJSInliningReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, right, left, frame_state, kind, rep, feedback, mode);
            }
            // Trying to remove unnecessary checks for minus 0 in multiplications. Note
            // that the only way to get a -0 here is if we have a negative number
            // multiplied by 0.
            if matches!(mode, CheckForMinusZeroMode::CheckForMinusZero)
                && matches!(kind, WordBinopDeoptOnOverflowOpKind::SignedMul)
            {
                let mut cst: i32 = 0;
                if ((*(*this).matcher).match_integral_word32_constant_i32(V::<Any>::from_v(left), &raw mut cst)
                    && cst > 0)
                    || ((*(*this).matcher).match_integral_word32_constant_i32(V::<Any>::from_v(right), &raw mut cst)
                        && cst > 0)
                {
                    // At least one side is strictly positive ==> this multiplication cannot
                    // produce -0.
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterWasmInJSInliningReducer>>::word_binop_deopt_on_overflow(&raw mut (*Self::asm::<AssemblerWasmInJSInliningReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>, left, right, frame_state, kind, rep, feedback, CheckForMinusZeroMode::DontCheckForMinusZero);
                }
            }
            // TODO(dmercadier): consider also supporting Word64 rep for this
            // optimization.
            if eq(rep.base.base, WordRepresentation::word32().base.base)
                && matches!(kind, WordBinopDeoptOnOverflowOpKind::SignedAdd)
                && (*(*this).matcher).match_integral_word32_constant_i32(V::<Any>::from_v(right), &raw mut right_cst)
            {
                // (x + a) + b => x + (a + b) where a and b are constants and have the
                // same sign.
                let left_input = (*(*this).matcher).try_cast_op_mask_t::<WordBinopDeoptOnOverflowOp, { OP_MASK_T_MASK_1095216660735 }, { OpMaskT123::VALUE }>(VAnyOrNone::from_v(left));
                if !left_input.is_null() {
                    let mut left_cst: i32 = 0;
                    if (*(*this).matcher).match_integral_word32_constant_i32(
                        V::<Any>::from_v(WordBinopDeoptOnOverflowOp::right(left_input)),
                        &raw mut left_cst,
                    ) && (right_cst >= 0) == (left_cst >= 0)
                    {
                        let mut left_plus_right: i32 = 0;
                        let overflow = signed_add_overflow32(left_cst, right_cst, &raw mut left_plus_right);
                        if !overflow {
                            return V::from_op_index(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterWasmInJSInliningReducer>,
                            >::word32_signed_add_deopt_on_overflow(
                                &raw mut (*Self::asm::<AssemblerWasmInJSInliningReducer>(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmInJSInliningReducer>>,
                                ConstOrVWord32::from_v(WordBinopDeoptOnOverflowOp::left(left_input)),
                                ConstOrVWord32::new(left_plus_right as u32),
                                frame_state,
                                feedback,
                                CheckForMinusZeroMode::DontCheckForMinusZero,
                            ));
                        }
                    }
                }
            }
        }
        V::from_op_index(
            UniformReducerAdapter::<ValueNumberingReducerWasmInJSInliningReducer>::reduce_word_binop_deopt_on_overflow::<
                V<UntaggedUnionWord32>,
                V<EagerFrameState>,
                EmitProjectionReducer<ValueNumberingReducerWasmInJSInliningReducer>,
                AssemblerWasmInJSInliningReducer,
                GraphEmitterWasmInJSInliningReducer,
                (),
                (),
                (),
                ReducerBase<GraphEmitterWasmInJSInliningReducer>,
            >(
                this as *mut UniformReducerAdapter<ValueNumberingReducerWasmInJSInliningReducer>,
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
    pub unsafe fn destroy(this: *mut Self)
    where
        Next: Destroy,
    {
        <Next as Destroy>::destroy(this as *mut Next);
    }

    #[inline]
    pub unsafe fn asm<T: Copy>(this: *mut Self) -> *mut T {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut T
    }
}

impl SimplifiedOptimizationReducer<MachineOptimizationReducer<VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer>> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MachineOptimizationReducer::<VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer>::construct(this as *mut MachineOptimizationReducer<VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer>);
        (*this).matcher = AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::matcher(&raw mut (*Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)).base_reducer_stack as *const AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>);
    }

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_untagged(this: *mut Self, input: V<UnionHeapNumberBigInt_2>, kind: TruncateJSPrimitiveToUntaggedOpUntaggedKind, input_assumptions: TruncateJSPrimitiveToUntaggedOpInputAssumptions) -> VUntagged {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let convert = (*(*this).matcher).try_cast::<ConvertUntaggedToJSPrimitiveOp, { OperationT::<ConvertUntaggedToJSPrimitiveOp>::OPCODE as u8 }>(VAnyOrNone::from_v_js_primitive(input));
            if !convert.is_null() {
                match (*convert).kind {
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumber | ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumberOrUndefined | ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number => {
                        if matches!(input_assumptions, TruncateJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball) {
                            // There is an unnecessary convertion to JSPrimitive. We'll bypass
                            // it and simply to an untagged conversion/truncation.
                            match multi_2::<RegisterRepresentation, TruncateJSPrimitiveToUntaggedOpUntaggedKind, MultiSwitchIntegral<TruncateJSPrimitiveToUntaggedOpUntaggedKind, 4>, { MAX_VALUE }, MultiSwitch<RegisterRepresentation>>((*convert).input_rep, kind) {
                                3 => return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::js_truncate_float64_to_word32(&raw mut (*Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConstOrVFloat64::from_v(ConvertUntaggedToJSPrimitiveOp::input::<FloatWithBits<64>>(convert)))),
                                _ => {
                                    // TODO(dmercadier): support more cases.
                                }
                            }
                        }
                        if matches!((*convert).input_interpretation, ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed) && eq((*convert).input_rep.base, RegisterRepresentation::word32().base) && matches!(kind, TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32) {
                            // Signed conversion from Word32 to Number and back to Word32 can be
                            // completely replaced with the original input.
                            return VUntagged::from_v_word32_word_with_bits(ConvertUntaggedToJSPrimitiveOp::input::<WordWithBits<32>>(convert));
                        }
                        // When converting to a single bit, signedness doesn't matter.
                        if eq((*convert).input_rep.base, RegisterRepresentation::word32().base) && matches!(kind, TruncateJSPrimitiveToUntaggedOpUntaggedKind::Bit) {
                            return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::word32_select(&raw mut (*Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::word32_equal(&raw mut (*Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConstOrVWord32::from_v(ConvertUntaggedToJSPrimitiveOp::input::<WordWithBits<32>>(convert)), ConstOrVWord32::new(0))), ConstOrVWord32::new(0), ConstOrVWord32::new(1)));
                        }
                    }
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi => {
                        if eq((*convert).input_rep.base, RegisterRepresentation::word32().base) && matches!(kind, TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32) {
                            return VUntagged::from_v_word32_word_with_bits(ConvertUntaggedToJSPrimitiveOp::input::<WordWithBits<32>>(convert));
                        }
                    }
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::BigInt | ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Boolean | ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::String => {}
                }
            }
            let mut cst = Handle::<HeapObject>::new();
            if matches!(kind, TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32) && (*(*this).matcher).match_heap_constant(V::<Any>::from_v_js_primitive(input), &raw mut cst) {
                let mut optimized_out = <Tagged<OptimizedOut>>::new();
                if try_cast::<TaggedHeapObject, Tagged<OptimizedOut>, OptimizedOut, HeapObject, (), (), (), (), (), (), false>(cst.deref_heap_object(), &raw mut optimized_out) {
                    // OptimizedOut happens in dead code, so this truncation doesn't matter.
                    return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::word32_constant_i32(&raw mut (*Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, 0));
                } else {
                    let mut hole = <Tagged<TheHole>>::new();
                    if try_cast::<TaggedHeapObject, Tagged<TheHole>, TheHole, HeapObject, (), (), (), (), (), (), false>(cst.deref_heap_object(), &raw mut hole) {
                        // Holes are allowed for InputAssumptions::NumberOrOddballOrHole.
                        // Hole->Undefined->nan->0.
                        return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::word32_constant_i32(&raw mut (*Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, 0));
                    } else {
                        let mut heap_number = <Tagged<HeapNumber>>::new();
                        if try_cast::<TaggedHeapObject, Tagged<HeapNumber>, HeapNumber, HeapObject, (), (), (), (), (), (), false>(cst.deref_heap_object(), &raw mut heap_number) {
                            return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::word32_constant_i32(&raw mut (*Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, double_to_int32(HeapNumber::value(heap_number.arrow()))));
                        } else {
                            let mut oddball = <Tagged<Oddball>>::new();
                            if try_cast::<TaggedHeapObject, Tagged<Oddball>, Oddball, HeapObject, (), (), (), (), (), (), false>(cst.deref_heap_object(), &raw mut oddball) {
                                return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::word32_constant_i32(&raw mut (*Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, double_to_int32(Oddball::to_number_raw(oddball.arrow()))));
                            }
                        }
                    }
                }
            }
        }
        VUntagged::from_op_index(UniformReducerAdapter::<ValueNumberingReducerTurbolevEarlyLoweringReducer>::reduce_truncate_js_primitive_to_untagged::<V<UnionHeapNumberBigInt_2>, EmitProjectionReducer<ValueNumberingReducerTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, GraphEmitterTurbolevEarlyLoweringReducer, (), (), (), ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>(this as *mut UniformReducerAdapter<ValueNumberingReducerTurbolevEarlyLoweringReducer>, input, kind, input_assumptions))
    }

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_word32_or_deopt(this: *mut Self, input: V<UnionHeapNumberBigInt_2>, frame_state: V<EagerFrameState>, input_requirement: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, feedback: *const FeedbackSource) -> V<WordWithBits<32>> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            // Fold truncate_js_primitive_to_word32_or_deopt(convert_untagged_to_js_primitive(x))
            // -> x if the conversion kinds are compatible.
            let convert = (*(*this).matcher).try_cast::<ConvertUntaggedToJSPrimitiveOp, { OperationT::<ConvertUntaggedToJSPrimitiveOp>::OPCODE as u8 }>(VAnyOrNone::from_v_js_primitive(input));
            if !convert.is_null() {
                let is_valid_conversion: bool = if matches!(input_requirement, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Smi) { matches!((*convert).kind, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi) } else { eq_4::<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>((*convert).kind, any_of_3::<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>::new(&ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi, &ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number, &ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumber)) };
                if is_valid_conversion && eq((*convert).input_rep.base, RegisterRepresentation::word32().base) {
                    return ConvertUntaggedToJSPrimitiveOp::input::<WordWithBits<32>>(convert);
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducerTurbolevEarlyLoweringReducer>::reduce_truncate_js_primitive_to_word32_or_deopt::<V<UnionHeapNumberBigInt_2>, V<EagerFrameState>, EmitProjectionReducer<ValueNumberingReducerTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, GraphEmitterTurbolevEarlyLoweringReducer, (), (), (), ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>(this as *mut UniformReducerAdapter<ValueNumberingReducerTurbolevEarlyLoweringReducer>, input, frame_state, input_requirement, *feedback))
    }

    #[inline]
    pub unsafe fn reduce_change_or_deopt(this: *mut Self, input: VUntagged, frame_state: V<EagerFrameState>, kind: ChangeOrDeoptOpKind, minus_zero_mode: CheckForMinusZeroMode, feedback: *const FeedbackSource) -> VUntagged {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            if matches!(kind, ChangeOrDeoptOpKind::Float64ToInt32) {
                let mut cst = 0.0f64;
                if (*(*this).matcher).match_float64_constant(V::<Any>::from_v_untagged(input), &raw mut cst) && is_int32_double(cst) {
                    return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::word32_constant_i32(&raw mut (*Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, rt::f64_to_i32(cst)));
                }
            }
        }
        VUntagged::from_op_index(UniformReducerAdapter::<ValueNumberingReducerTurbolevEarlyLoweringReducer>::reduce_change_or_deopt::<VUntagged, V<EagerFrameState>, EmitProjectionReducer<ValueNumberingReducerTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, GraphEmitterTurbolevEarlyLoweringReducer, (), (), (), ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>(this as *mut UniformReducerAdapter<ValueNumberingReducerTurbolevEarlyLoweringReducer>, input, frame_state, kind, minus_zero_mode, *feedback))
    }

    #[inline]
    pub unsafe fn reduce_object_is(this: *mut Self, input: V<Object>, kind: ObjectIsOpKind, input_assumptions: ObjectIsOpInputAssumptions) -> OpIndex {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            match kind {
                ObjectIsOpKind::Smi => {
                    match AssemblerTurbolevEarlyLoweringReducer::decide_object_is_smi(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this), input) {
                        IsSmiDecision::True => return AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::word32_constant_i32(&raw mut (*Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, 1).base,
                        IsSmiDecision::False => return AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::word32_constant_i32(&raw mut (*Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, 0).base,
                        IsSmiDecision::Unknown => {}
                    }
                }
                ObjectIsOpKind::ArrayBufferView | ObjectIsOpKind::BigInt | ObjectIsOpKind::BigInt64 | ObjectIsOpKind::Callable | ObjectIsOpKind::Constructor | ObjectIsOpKind::DetectableCallable | ObjectIsOpKind::InternalizedString | ObjectIsOpKind::Receiver | ObjectIsOpKind::ReceiverOrNullOrUndefined | ObjectIsOpKind::String | ObjectIsOpKind::StringOrStringWrapper | ObjectIsOpKind::StringOrOddball | ObjectIsOpKind::Symbol | ObjectIsOpKind::Undetectable | ObjectIsOpKind::NonCallable => {
                    match AssemblerTurbolevEarlyLoweringReducer::decide_object_is_smi(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this), input) {
                        IsSmiDecision::True => return AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::word32_constant_i32(&raw mut (*Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, 0).base,
                        IsSmiDecision::False | IsSmiDecision::Unknown => {}
                    }
                }
                ObjectIsOpKind::Number | ObjectIsOpKind::NumberOrUndefined | ObjectIsOpKind::NumberFitsInt32 | ObjectIsOpKind::NumberOrBigInt => {
                    match AssemblerTurbolevEarlyLoweringReducer::decide_object_is_smi(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this), input) {
                        IsSmiDecision::True => return AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::word32_constant_i32(&raw mut (*Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, 1).base,
                        IsSmiDecision::False | IsSmiDecision::Unknown => {}
                    }
                }
            }
        }
        UniformReducerAdapter::<ValueNumberingReducerTurbolevEarlyLoweringReducer>::reduce_object_is::<V<Object>, EmitProjectionReducer<ValueNumberingReducerTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, GraphEmitterTurbolevEarlyLoweringReducer, (), (), (), ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>(this as *mut UniformReducerAdapter<ValueNumberingReducerTurbolevEarlyLoweringReducer>, input, kind, input_assumptions)
    }

    #[inline]
    pub unsafe fn reduce_word_binop_deopt_on_overflow(this: *mut Self, left: V<UntaggedUnionWord32>, right: V<UntaggedUnionWord32>, frame_state: V<EagerFrameState>, kind: WordBinopDeoptOnOverflowOpKind, rep: WordRepresentation, feedback: FeedbackSource, mode: CheckForMinusZeroMode) -> V<UntaggedUnionWord32> {
        let mut right_cst: i32 = 0;
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            if WordBinopDeoptOnOverflowOp::is_commutative(kind) && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v(left)) && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v(right)) {
                return AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::word_binop_deopt_on_overflow(&raw mut (*Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, right, left, frame_state, kind, rep, feedback, mode);
            }
            // Trying to remove unnecessary checks for minus 0 in multiplications. Note
            // that the only way to get a -0 here is if we have a negative number
            // multiplied by 0.
            if matches!(mode, CheckForMinusZeroMode::CheckForMinusZero) && matches!(kind, WordBinopDeoptOnOverflowOpKind::SignedMul) {
                let mut cst: i32 = 0;
                if ((*(*this).matcher).match_integral_word32_constant_i32(V::<Any>::from_v(left), &raw mut cst) && cst > 0) || ((*(*this).matcher).match_integral_word32_constant_i32(V::<Any>::from_v(right), &raw mut cst) && cst > 0) {
                    // At least one side is strictly positive ==> this multiplication cannot
                    // produce -0.
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::word_binop_deopt_on_overflow(&raw mut (*Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, left, right, frame_state, kind, rep, feedback, CheckForMinusZeroMode::DontCheckForMinusZero);
                }
            }
            // TODO(dmercadier): consider also supporting Word64 rep for this
            // optimization.
            if eq(rep.base.base, WordRepresentation::word32().base.base) && matches!(kind, WordBinopDeoptOnOverflowOpKind::SignedAdd) && (*(*this).matcher).match_integral_word32_constant_i32(V::<Any>::from_v(right), &raw mut right_cst) {
                // (x + a) + b => x + (a + b) where a and b are constants and have the
                // same sign.
                let left_input = (*(*this).matcher).try_cast_op_mask_t::<WordBinopDeoptOnOverflowOp, { OP_MASK_T_MASK_1095216660735 }, { OpMaskT123::VALUE }>(VAnyOrNone::from_v(left));
                if !left_input.is_null() {
                    let mut left_cst: i32 = 0;
                    if (*(*this).matcher).match_integral_word32_constant_i32(V::<Any>::from_v(WordBinopDeoptOnOverflowOp::right(left_input)), &raw mut left_cst) && (right_cst >= 0) == (left_cst >= 0) {
                        let mut left_plus_right: i32 = 0;
                        let overflow = signed_add_overflow32(left_cst, right_cst, &raw mut left_plus_right);
                        if !overflow {
                            return V::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>::word32_signed_add_deopt_on_overflow(&raw mut (*Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>, ConstOrVWord32::from_v(WordBinopDeoptOnOverflowOp::left(left_input)), ConstOrVWord32::new(left_plus_right as u32), frame_state, feedback, CheckForMinusZeroMode::DontCheckForMinusZero));
                        }
                    }
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducerTurbolevEarlyLoweringReducer>::reduce_word_binop_deopt_on_overflow::<V<UntaggedUnionWord32>, V<EagerFrameState>, EmitProjectionReducer<ValueNumberingReducerTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, GraphEmitterTurbolevEarlyLoweringReducer, (), (), (), ReducerBase<GraphEmitterTurbolevEarlyLoweringReducer>>(this as *mut UniformReducerAdapter<ValueNumberingReducerTurbolevEarlyLoweringReducer>, left, right, frame_state, kind, rep, feedback, mode))
    }
}

pub type SimplifiedOptimizationReducerStackBottom = SimplifiedOptimizationReducer<
    VariableReducer<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>,
>;

impl SimplifiedOptimizationReducerStackBottom {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        VariableReducer::<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>::construct::<
            AssemblerSimplifiedOptimizationReducer,
            (),
            (),
            AssemblerSimplifiedOptimizationReducer,
            (),
            (),
        >(
            this as *mut VariableReducer<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>
        );
        (*this).matcher = AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::matcher(
            &raw mut (*Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)).base_reducer_stack
                as *const AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>,
        );
    }

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_untagged(
        this: *mut Self,
        input: V<UnionHeapNumberBigInt_2>,
        kind: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        input_assumptions: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> VUntagged {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let convert = (*(*this).matcher).try_cast::<ConvertUntaggedToJSPrimitiveOp, { OperationT::<ConvertUntaggedToJSPrimitiveOp>::OPCODE as u8 }>(VAnyOrNone::from_v_js_primitive(input));
            if !convert.is_null() {
                match (*convert).kind {
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumber
                    | ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumberOrUndefined
                    | ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number => {
                        if matches!(input_assumptions, TruncateJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball)
                        {
                            // There is an unnecessary convertion to JSPrimitive. We'll bypass
                            // it and simply to an untagged conversion/truncation.
                            match multi_2::<
                                RegisterRepresentation,
                                TruncateJSPrimitiveToUntaggedOpUntaggedKind,
                                MultiSwitchIntegral<TruncateJSPrimitiveToUntaggedOpUntaggedKind, 4>,
                                { MAX_VALUE },
                                MultiSwitch<RegisterRepresentation>,
                            >((*convert).input_rep, kind)
                            {
                                3 => {
                                    return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                    >::js_truncate_float64_to_word32(
                                        &raw mut (*Self::asm::<AssemblerSimplifiedOptimizationReducer>(this))
                                            .base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                            >,
                                        ConstOrVFloat64::from_v(ConvertUntaggedToJSPrimitiveOp::input::<
                                            FloatWithBits<64>,
                                        >(convert)),
                                    ));
                                }
                                _ => {
                                    // TODO(dmercadier): support more cases.
                                }
                            }
                        }
                        if matches!(
                            (*convert).input_interpretation,
                            ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed
                        ) && eq((*convert).input_rep.base, RegisterRepresentation::word32().base)
                            && matches!(kind, TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32)
                        {
                            // Signed conversion from Word32 to Number and back to Word32 can be
                            // completely replaced with the original input.
                            return VUntagged::from_v_word32_word_with_bits(ConvertUntaggedToJSPrimitiveOp::input::<
                                WordWithBits<32>,
                            >(convert));
                        }
                        // When converting to a single bit, signedness doesn't matter.
                        if eq((*convert).input_rep.base, RegisterRepresentation::word32().base)
                            && matches!(kind, TruncateJSPrimitiveToUntaggedOpUntaggedKind::Bit)
                        {
                            return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                            >::word32_select(
                                &raw mut (*Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                    >,
                                ConstOrVWord32::from_v(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                >::word32_equal(
                                    &raw mut (*Self::asm::<AssemblerSimplifiedOptimizationReducer>(this))
                                        .base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                        >,
                                    ConstOrVWord32::from_v(ConvertUntaggedToJSPrimitiveOp::input::<WordWithBits<32>>(
                                        convert,
                                    )),
                                    ConstOrVWord32::new(0),
                                )),
                                ConstOrVWord32::new(0),
                                ConstOrVWord32::new(1),
                            ));
                        }
                    }
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi => {
                        if eq((*convert).input_rep.base, RegisterRepresentation::word32().base)
                            && matches!(kind, TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32)
                        {
                            return VUntagged::from_v_word32_word_with_bits(ConvertUntaggedToJSPrimitiveOp::input::<
                                WordWithBits<32>,
                            >(convert));
                        }
                    }
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::BigInt
                    | ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Boolean
                    | ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::String => {}
                }
            }
            let mut cst = Handle::<HeapObject>::new();
            if matches!(kind, TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32)
                && (*(*this).matcher).match_heap_constant(V::<Any>::from_v_js_primitive(input), &raw mut cst)
            {
                let mut optimized_out = <Tagged<OptimizedOut>>::new();
                if try_cast::<
                    TaggedHeapObject,
                    Tagged<OptimizedOut>,
                    OptimizedOut,
                    HeapObject,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    false,
                >(cst.deref_heap_object(), &raw mut optimized_out)
                {
                    // OptimizedOut happens in dead code, so this truncation doesn't matter.
                    return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                    >::word32_constant_i32(
                        &raw mut (*Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>,
                        0,
                    ));
                } else {
                    let mut hole = <Tagged<TheHole>>::new();
                    if try_cast::<TaggedHeapObject, Tagged<TheHole>, TheHole, HeapObject, (), (), (), (), (), (), false>(
                        cst.deref_heap_object(),
                        &raw mut hole,
                    ) {
                        // Holes are allowed for InputAssumptions::NumberOrOddballOrHole.
                        // Hole->Undefined->nan->0.
                        return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >::word32_constant_i32(
                            &raw mut (*Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>,
                            0,
                        ));
                    } else {
                        let mut heap_number = <Tagged<HeapNumber>>::new();
                        if try_cast::<
                            TaggedHeapObject,
                            Tagged<HeapNumber>,
                            HeapNumber,
                            HeapObject,
                            (),
                            (),
                            (),
                            (),
                            (),
                            (),
                            false,
                        >(cst.deref_heap_object(), &raw mut heap_number)
                        {
                            return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                            >::word32_constant_i32(
                                &raw mut (*Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                    >,
                                double_to_int32(HeapNumber::value(heap_number.arrow())),
                            ));
                        } else {
                            let mut oddball = <Tagged<Oddball>>::new();
                            if try_cast::<
                                TaggedHeapObject,
                                Tagged<Oddball>,
                                Oddball,
                                HeapObject,
                                (),
                                (),
                                (),
                                (),
                                (),
                                (),
                                false,
                            >(cst.deref_heap_object(), &raw mut oddball)
                            {
                                return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                >::word32_constant_i32(
                                    &raw mut (*Self::asm::<AssemblerSimplifiedOptimizationReducer>(this))
                                        .base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                        >,
                                    double_to_int32(Oddball::to_number_raw(oddball.arrow())),
                                ));
                            }
                        }
                    }
                }
            }
        }
        VUntagged::from_op_index(UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_truncate_js_primitive_to_untagged::<V<UnionHeapNumberBigInt_2>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, input, kind, input_assumptions))
    }

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_word32_or_deopt(
        this: *mut Self,
        input: V<UnionHeapNumberBigInt_2>,
        frame_state: V<EagerFrameState>,
        input_requirement: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        feedback: *const FeedbackSource,
    ) -> V<WordWithBits<32>> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            // Fold truncate_js_primitive_to_word32_or_deopt(convert_untagged_to_js_primitive(x))
            // -> x if the conversion kinds are compatible.
            let convert = (*(*this).matcher).try_cast::<ConvertUntaggedToJSPrimitiveOp, { OperationT::<ConvertUntaggedToJSPrimitiveOp>::OPCODE as u8 }>(VAnyOrNone::from_v_js_primitive(input));
            if !convert.is_null() {
                let is_valid_conversion: bool =
                    if matches!(input_requirement, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Smi) {
                        matches!((*convert).kind, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi)
                    } else {
                        eq_4::<
                            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                            ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                        >(
                            (*convert).kind,
                            any_of_3::<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>::new(
                                &ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi,
                                &ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number,
                                &ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumber,
                            ),
                        )
                    };
                if is_valid_conversion && eq((*convert).input_rep.base, RegisterRepresentation::word32().base) {
                    return ConvertUntaggedToJSPrimitiveOp::input::<WordWithBits<32>>(convert);
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_truncate_js_primitive_to_word32_or_deopt::<V<UnionHeapNumberBigInt_2>, V<EagerFrameState>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, input, frame_state, input_requirement, *feedback))
    }

    #[inline]
    pub unsafe fn reduce_change_or_deopt(
        this: *mut Self,
        input: VUntagged,
        frame_state: V<EagerFrameState>,
        kind: ChangeOrDeoptOpKind,
        minus_zero_mode: CheckForMinusZeroMode,
        feedback: *const FeedbackSource,
    ) -> VUntagged {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            if matches!(kind, ChangeOrDeoptOpKind::Float64ToInt32) {
                let mut cst = 0.0f64;
                if (*(*this).matcher).match_float64_constant(V::<Any>::from_v_untagged(input), &raw mut cst)
                    && is_int32_double(cst)
                {
                    return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                    >::word32_constant_i32(
                        &raw mut (*Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>,
                        rt::f64_to_i32(cst),
                    ));
                }
            }
        }
        VUntagged::from_op_index(
            UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_change_or_deopt::<
                VUntagged,
                V<EagerFrameState>,
                EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
                AssemblerSimplifiedOptimizationReducer,
                GraphEmitterSimplifiedOptimizationReducer,
                (),
                (),
                (),
                ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
            >(
                this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
                input,
                frame_state,
                kind,
                minus_zero_mode,
                *feedback,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_convert(
        this: *mut Self,
        input: V<Object>,
        from: ConvertOpKind,
        to: ConvertOpKind,
    ) -> V<Object> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            if matches!(to, ConvertOpKind::HeapObject) {
                match AssemblerSimplifiedOptimizationReducer::decide_object_is_smi(
                    Self::asm::<AssemblerSimplifiedOptimizationReducer>(this),
                    input,
                ) {
                    IsSmiDecision::False => return input,
                    IsSmiDecision::True => {
                        return V::<Object>::from_v_heap_number(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >::convert_int32_to_heap_number(
                            &raw mut (*Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>,
                            AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::untag_smi(
                                &raw mut (*Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                    >,
                                V::<Smi>::cast::<Object>(input),
                            ),
                        ));
                    }
                    IsSmiDecision::Unknown => {}
                }
            }
            if matches!(to, ConvertOpKind::Smi)
                && matches!(
                    AssemblerSimplifiedOptimizationReducer::decide_object_is_smi(
                        Self::asm::<AssemblerSimplifiedOptimizationReducer>(this),
                        input
                    ),
                    IsSmiDecision::True
                )
            {
                return input;
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_convert::<
            V<Object>,
            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
            AssemblerSimplifiedOptimizationReducer,
            GraphEmitterSimplifiedOptimizationReducer,
            (),
            (),
            (),
            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
            input,
            from,
            to,
        ))
    }

    #[inline]
    pub unsafe fn reduce_object_is(
        this: *mut Self,
        input: V<Object>,
        kind: ObjectIsOpKind,
        input_assumptions: ObjectIsOpInputAssumptions,
    ) -> OpIndex {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            match kind {
                ObjectIsOpKind::Smi => {
                    match AssemblerSimplifiedOptimizationReducer::decide_object_is_smi(
                        Self::asm::<AssemblerSimplifiedOptimizationReducer>(this),
                        input,
                    ) {
                        IsSmiDecision::True => return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >::word32_constant_i32(
                            &raw mut (*Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>,
                            1,
                        )
                        .base,
                        IsSmiDecision::False => return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >::word32_constant_i32(
                            &raw mut (*Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>,
                            0,
                        )
                        .base,
                        IsSmiDecision::Unknown => {}
                    }
                }
                ObjectIsOpKind::ArrayBufferView
                | ObjectIsOpKind::BigInt
                | ObjectIsOpKind::BigInt64
                | ObjectIsOpKind::Callable
                | ObjectIsOpKind::Constructor
                | ObjectIsOpKind::DetectableCallable
                | ObjectIsOpKind::InternalizedString
                | ObjectIsOpKind::Receiver
                | ObjectIsOpKind::ReceiverOrNullOrUndefined
                | ObjectIsOpKind::String
                | ObjectIsOpKind::StringOrStringWrapper
                | ObjectIsOpKind::StringOrOddball
                | ObjectIsOpKind::Symbol
                | ObjectIsOpKind::Undetectable
                | ObjectIsOpKind::NonCallable => {
                    match AssemblerSimplifiedOptimizationReducer::decide_object_is_smi(
                        Self::asm::<AssemblerSimplifiedOptimizationReducer>(this),
                        input,
                    ) {
                        IsSmiDecision::True => return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >::word32_constant_i32(
                            &raw mut (*Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>,
                            0,
                        )
                        .base,
                        IsSmiDecision::False | IsSmiDecision::Unknown => {}
                    }
                }
                ObjectIsOpKind::Number
                | ObjectIsOpKind::NumberOrUndefined
                | ObjectIsOpKind::NumberFitsInt32
                | ObjectIsOpKind::NumberOrBigInt => {
                    match AssemblerSimplifiedOptimizationReducer::decide_object_is_smi(
                        Self::asm::<AssemblerSimplifiedOptimizationReducer>(this),
                        input,
                    ) {
                        IsSmiDecision::True => return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                        >::word32_constant_i32(
                            &raw mut (*Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>,
                            1,
                        )
                        .base,
                        IsSmiDecision::False | IsSmiDecision::Unknown => {}
                    }
                }
            }
        }
        UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_object_is::<
            V<Object>,
            EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>,
            AssemblerSimplifiedOptimizationReducer,
            GraphEmitterSimplifiedOptimizationReducer,
            (),
            (),
            (),
            ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>,
            input,
            kind,
            input_assumptions,
        )
    }

    #[inline]
    pub unsafe fn reduce_word_binop_deopt_on_overflow(
        this: *mut Self,
        left: V<UntaggedUnionWord32>,
        right: V<UntaggedUnionWord32>,
        frame_state: V<EagerFrameState>,
        kind: WordBinopDeoptOnOverflowOpKind,
        rep: WordRepresentation,
        feedback: FeedbackSource,
        mode: CheckForMinusZeroMode,
    ) -> V<UntaggedUnionWord32> {
        let mut right_cst: i32 = 0;
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            if WordBinopDeoptOnOverflowOp::is_commutative(kind)
                && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v(left))
                && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v(right))
            {
                return AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word_binop_deopt_on_overflow(&raw mut (*Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, right, left, frame_state, kind, rep, feedback, mode);
            }
            // Trying to remove unnecessary checks for minus 0 in multiplications. Note
            // that the only way to get a -0 here is if we have a negative number
            // multiplied by 0.
            if matches!(mode, CheckForMinusZeroMode::CheckForMinusZero)
                && matches!(kind, WordBinopDeoptOnOverflowOpKind::SignedMul)
            {
                let mut cst: i32 = 0;
                if ((*(*this).matcher).match_integral_word32_constant_i32(V::<Any>::from_v(left), &raw mut cst)
                    && cst > 0)
                    || ((*(*this).matcher).match_integral_word32_constant_i32(V::<Any>::from_v(right), &raw mut cst)
                        && cst > 0)
                {
                    // At least one side is strictly positive ==> this multiplication cannot
                    // produce -0.
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>::word_binop_deopt_on_overflow(&raw mut (*Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>, left, right, frame_state, kind, rep, feedback, CheckForMinusZeroMode::DontCheckForMinusZero);
                }
            }
            // TODO(dmercadier): consider also supporting Word64 rep for this
            // optimization.
            if eq(rep.base.base, WordRepresentation::word32().base.base)
                && matches!(kind, WordBinopDeoptOnOverflowOpKind::SignedAdd)
                && (*(*this).matcher).match_integral_word32_constant_i32(V::<Any>::from_v(right), &raw mut right_cst)
            {
                // (x + a) + b => x + (a + b) where a and b are constants and have the
                // same sign.
                let left_input = (*(*this).matcher).try_cast_op_mask_t::<WordBinopDeoptOnOverflowOp, { OP_MASK_T_MASK_1095216660735 }, { OpMaskT123::VALUE }>(VAnyOrNone::from_v(left));
                if !left_input.is_null() {
                    let mut left_cst: i32 = 0;
                    if (*(*this).matcher).match_integral_word32_constant_i32(
                        V::<Any>::from_v(WordBinopDeoptOnOverflowOp::right(left_input)),
                        &raw mut left_cst,
                    ) && (right_cst >= 0) == (left_cst >= 0)
                    {
                        let mut left_plus_right: i32 = 0;
                        let overflow = signed_add_overflow32(left_cst, right_cst, &raw mut left_plus_right);
                        if !overflow {
                            return V::from_op_index(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                            >::word32_signed_add_deopt_on_overflow(
                                &raw mut (*Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterSimplifiedOptimizationReducer>,
                                    >,
                                ConstOrVWord32::from_v(WordBinopDeoptOnOverflowOp::left(left_input)),
                                ConstOrVWord32::new(left_plus_right as u32),
                                frame_state,
                                feedback,
                                CheckForMinusZeroMode::DontCheckForMinusZero,
                            ));
                        }
                    }
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducerSimplifiedOptimizationReducer>::reduce_word_binop_deopt_on_overflow::<V<UntaggedUnionWord32>, V<EagerFrameState>, EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>, AssemblerSimplifiedOptimizationReducer, GraphEmitterSimplifiedOptimizationReducer, (), (), (), ReducerBase<GraphEmitterSimplifiedOptimizationReducer>>(this as *mut UniformReducerAdapter<ValueNumberingReducerSimplifiedOptimizationReducer>, left, right, frame_state, kind, rep, feedback, mode))
    }
}

impl<Next: Copy> Destroy for SimplifiedOptimizationReducer<Next>
where
    Next: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SimplifiedOptimizationReducer::<Next>::destroy(this) }
}

impl Construct<(), (), (), (), (), ()> for SimplifiedOptimizationReducerStackBottom {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { SimplifiedOptimizationReducerStackBottom::construct(this) }
}
