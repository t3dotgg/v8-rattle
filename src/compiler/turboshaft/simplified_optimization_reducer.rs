// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/simplified-optimization-reducer.h

use crate::lib::tuple::tuple;
use crate::src::base::bits::signed_add_overflow32;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::CheckForMinusZeroMode;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceSimplifiedOptimizationReducer, AssemblerOpInterfaceTurbolevEarlyLoweringReducer,
    AssemblerOpInterfaceWasmInJSInliningReducer, AssemblerSimplifiedOptimizationReducer,
    AssemblerTurbolevEarlyLoweringReducer, AssemblerWasmInJSInliningReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::index::{ConstOrV, EagerFrameState, Float64, OpIndex, Untagged, V, Word, Word32};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducerGraphEmitter;
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use crate::src::compiler::turboshaft::operations::{
    ChangeOrDeoptOpKind, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, ConvertOpKind,
    ConvertUntaggedToJSPrimitiveOp, ConvertUntaggedToJSPrimitiveOpInputInterpretation,
    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind, IsSmiDecision, OPERATION_T_OPCODE, OP_MASK_T_MASK_1095216660735,
    ObjectIsOpInputAssumptions, ObjectIsOpKind, OpMaskT, OperationT, TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    TruncateJSPrimitiveToUntaggedOpUntaggedKind, WordBinopDeoptOnOverflowOp, WordBinopDeoptOnOverflowOpKind,
};
use crate::src::compiler::turboshaft::representations::{
    MAX_VALUE, MultiSwitch, RegisterRepresentation, WordRepresentation, eq,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::{MultiSwitchIntegral, any_of, eq_4, multi, should_skip_optimization_step};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::handles::handles::Handle_2;
use crate::src::numbers::conversions::{double_to_int32, is_int32_double};
use crate::src::objects::casting::{CastTraitsImpl, try_cast};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{CastTraitsHeapNumber, HeapObject};
use crate::src::objects::hole::{OptimizedOut, TheHole};
use crate::src::objects::objects::{CastTraitsOptimizedOut, CastTraitsTheHole, Object};
use crate::src::objects::oddball::{CastTraitsOddball, Oddball};
use crate::src::objects::tagged::Tagged;
use crate::src::objects::union::JSPrimitive;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOptimizationReducer<Next> {
    pub base: Next,
    pub matcher: Ptr<OperationMatcher>,
}

rt::derives!([Next: Copy] SimplifiedOptimizationReducer<Next>, base: Next);

impl
    SimplifiedOptimizationReducer<
        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
    >
{
    #[inline]
    pub unsafe fn construct(&self) {
        EmitProjectionReducer::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>::construct(self);
        self.m().matcher = rt::base_after!(
            self.asm::<AssemblerWasmInJSInliningReducer>(),
            AssemblerData,
            AssemblerOpInterfaceWasmInJSInliningReducer
        )
        .matcher();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        EmitProjectionReducer::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>::destroy(self);
    }

    // TODO(dmercadier): support more optimization of Untagged->Tagged->Untagged
    // and Tagged->Untagged->Tagged.

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_untagged(
        &self,
        input: V<JSPrimitive>,
        kind: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        input_assumptions: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> V<Untagged> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let convert = self.matcher.try_cast::<ConvertUntaggedToJSPrimitiveOp, { OperationT::<ConvertUntaggedToJSPrimitiveOp>::OPCODE as u8 }>(V::from_v_js_primitive(input));
            if !convert.is_null() {
                match convert.kind {
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumber
                    | ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumberOrUndefined
                    | ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number => {
                        if matches!(input_assumptions, TruncateJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball)
                        {
                            // There is an unnecessary convertion to JSPrimitive. We'll bypass
                            // it and simply to an untagged conversion/truncation.
                            match multi::<
                                _,
                                _,
                                MultiSwitchIntegral<TruncateJSPrimitiveToUntaggedOpUntaggedKind, 4>,
                                { MAX_VALUE },
                                MultiSwitch<RegisterRepresentation>,
                            >(convert.input_rep, kind)
                            {
                                3 => {
                                    return V::from_v_word32_word_with_bits(
                                        rt::base_after!(
                                            self.asm::<AssemblerWasmInJSInliningReducer>(),
                                            AssemblerData,
                                            AssemblerOpInterfaceWasmInJSInliningReducer
                                        )
                                        .js_truncate_float64_to_word32(ConstOrV::from_v(convert.input::<Float64>())),
                                    );
                                }
                                _ => {
                                    // TODO(dmercadier): support more cases.
                                }
                            }
                        }
                        if matches!(
                            convert.input_interpretation,
                            ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed
                        ) && eq(convert.input_rep.base, RegisterRepresentation::word32().base)
                            && matches!(kind, TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32)
                        {
                            // Signed conversion from Word32 to Number and back to Word32 can be
                            // completely replaced with the original input.
                            return V::from_v_word32_word_with_bits(convert.input::<Word32>());
                        }
                        // When converting to a single bit, signedness doesn't matter.
                        if eq(convert.input_rep.base, RegisterRepresentation::word32().base)
                            && matches!(kind, TruncateJSPrimitiveToUntaggedOpUntaggedKind::Bit)
                        {
                            return V::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerWasmInJSInliningReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceWasmInJSInliningReducer
                                )
                                .word32_select(
                                    ConstOrV::from_v(
                                        rt::base_after!(
                                            self.asm::<AssemblerWasmInJSInliningReducer>(),
                                            AssemblerData,
                                            AssemblerOpInterfaceWasmInJSInliningReducer
                                        )
                                        .word32_equal(
                                            ConstOrV::from_v(convert.input::<Word32>()),
                                            <ConstOrV<Word32, u32>>::new(0),
                                        ),
                                    ),
                                    <ConstOrV<Word32, u32>>::new(0),
                                    <ConstOrV<Word32, u32>>::new(1),
                                ),
                            );
                        }
                    }
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi => {
                        if eq(convert.input_rep.base, RegisterRepresentation::word32().base)
                            && matches!(kind, TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32)
                        {
                            return V::from_v_word32_word_with_bits(convert.input::<Word32>());
                        }
                    }
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::BigInt
                    | ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Boolean
                    | ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::String => {}
                }
            }
            let mut cst = Handle_2::<HeapObject>::new();
            if matches!(kind, TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32)
                && self.matcher.match_heap_constant(V::from_v_js_primitive(input), cst.p())
            {
                let mut optimized_out = <Tagged<OptimizedOut>>::new();
                if try_cast::<
                    OptimizedOut,
                    HeapObject,
                    _,
                    _,
                    CastTraitsImpl<OptimizedOut>,
                    CastTraitsOptimizedOut,
                    (),
                    _,
                    CastTraitsOptimizedOut,
                    (),
                    _,
                    _,
                    _,
                    _,
                >(cst.deref_heap_object(), optimized_out.p())
                {
                    // OptimizedOut happens in dead code, so this truncation doesn't matter.
                    return V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerWasmInJSInliningReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmInJSInliningReducer
                        )
                        .word32_constant_i32(0),
                    );
                } else {
                    let mut hole = <Tagged<TheHole>>::new();
                    if try_cast::<
                        TheHole,
                        HeapObject,
                        _,
                        _,
                        CastTraitsImpl<TheHole>,
                        CastTraitsTheHole,
                        (),
                        _,
                        CastTraitsTheHole,
                        (),
                        _,
                        _,
                        _,
                        _,
                    >(cst.deref_heap_object(), hole.p())
                    {
                        // Holes are allowed for InputAssumptions::NumberOrOddballOrHole.
                        // Hole->Undefined->nan->0.
                        return V::from_v_word32_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerWasmInJSInliningReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceWasmInJSInliningReducer
                            )
                            .word32_constant_i32(0),
                        );
                    } else {
                        let mut heap_number = <Tagged<HeapNumber>>::new();
                        if try_cast::<
                            HeapNumber,
                            HeapObject,
                            _,
                            _,
                            CastTraitsImpl<HeapNumber>,
                            CastTraitsHeapNumber,
                            (),
                            _,
                            CastTraitsHeapNumber,
                            (),
                            _,
                            _,
                            _,
                            _,
                        >(cst.deref_heap_object(), heap_number.p())
                        {
                            return V::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerWasmInJSInliningReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceWasmInJSInliningReducer
                                )
                                .word32_constant_i32(double_to_int32(heap_number.value())),
                            );
                        } else {
                            let mut oddball = <Tagged<Oddball>>::new();
                            if try_cast::<
                                Oddball,
                                HeapObject,
                                _,
                                _,
                                CastTraitsImpl<Oddball>,
                                CastTraitsOddball,
                                (),
                                _,
                                CastTraitsOddball,
                                (),
                                _,
                                _,
                                _,
                                _,
                            >(cst.deref_heap_object(), oddball.p())
                            {
                                return V::from_v_word32_word_with_bits(
                                    rt::base_after!(
                                        self.asm::<AssemblerWasmInJSInliningReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceWasmInJSInliningReducer
                                    )
                                    .word32_constant_i32(double_to_int32(oddball.to_number_raw())),
                                );
                            }
                        }
                    }
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>::reduce_truncate_js_primitive_to_untagged::<V<JSPrimitive>>(self, input, kind, input_assumptions))
    }

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_word32_or_deopt(
        &self,
        input: V<JSPrimitive>,
        frame_state: V<EagerFrameState>,
        input_requirement: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        feedback: Ptr<FeedbackSource>,
    ) -> V<Word32> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            // Fold truncate_js_primitive_to_word32_or_deopt(convert_untagged_to_js_primitive(x))
            // -> x if the conversion kinds are compatible.
            let convert = self.matcher.try_cast::<ConvertUntaggedToJSPrimitiveOp, { OperationT::<ConvertUntaggedToJSPrimitiveOp>::OPCODE as u8 }>(V::from_v_js_primitive(input));
            if !convert.is_null() {
                let is_valid_conversion: bool =
                    if matches!(input_requirement, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Smi) {
                        matches!(convert.kind, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi)
                    } else {
                        eq_4(
                            convert.kind,
                            any_of::<
                                tuple<
                                    Ptr<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>,
                                    Ptr<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>,
                                    Ptr<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>,
                                >,
                            >::new(
                                Ptr::to(&mut ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi),
                                Ptr::to(&mut ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number),
                                Ptr::to(&mut ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumber),
                            ),
                        )
                    };
                if is_valid_conversion && eq(convert.input_rep.base, RegisterRepresentation::word32().base) {
                    return convert.input::<Word32>();
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>::reduce_truncate_js_primitive_to_word32_or_deopt::<V<JSPrimitive>, V<EagerFrameState>>(self, input, frame_state, input_requirement, *feedback))
    }

    #[inline]
    pub unsafe fn reduce_change_or_deopt(
        &self,
        input: V<Untagged>,
        frame_state: V<EagerFrameState>,
        kind: ChangeOrDeoptOpKind,
        minus_zero_mode: CheckForMinusZeroMode,
        feedback: Ptr<FeedbackSource>,
    ) -> V<Untagged> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            if matches!(kind, ChangeOrDeoptOpKind::Float64ToInt32) {
                let mut cst = 0.0f64;
                if self.matcher.match_float64_constant(V::from_v_untagged(input), cst.p()) && is_int32_double(cst) {
                    return V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerWasmInJSInliningReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmInJSInliningReducer
                        )
                        .word32_constant_i32(rt::f64_to_i32(cst)),
                    );
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>::reduce_change_or_deopt::<V<Untagged>, V<EagerFrameState>>(self, input, frame_state, kind, minus_zero_mode, *feedback))
    }

    #[inline]
    pub unsafe fn reduce_convert(&self, input: V<Object>, from: ConvertOpKind, to: ConvertOpKind) -> V<Object> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            if matches!(to, ConvertOpKind::HeapObject) {
                match self.asm::<AssemblerWasmInJSInliningReducer>().decide_object_is_smi(input) {
                    IsSmiDecision::False => return input,
                    IsSmiDecision::True => {
                        return V::from_v_heap_number(
                            rt::base_after!(
                                self.asm::<AssemblerWasmInJSInliningReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceWasmInJSInliningReducer
                            )
                            .convert_int32_to_heap_number(
                                rt::base_after!(
                                    self.asm::<AssemblerWasmInJSInliningReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceWasmInJSInliningReducer
                                )
                                .untag_smi(V::cast(input)),
                            ),
                        );
                    }
                    IsSmiDecision::Unknown => {}
                }
            }
            if matches!(to, ConvertOpKind::Smi)
                && matches!(
                    self.asm::<AssemblerWasmInJSInliningReducer>().decide_object_is_smi(input),
                    IsSmiDecision::True
                )
            {
                return input;
            }
        }
        V::from_op_index(
            UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>::reduce_convert::<
                V<Object>,
            >(self, input, from, to),
        )
    }

    #[inline]
    pub unsafe fn reduce_object_is(
        &self,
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
                    match self.asm::<AssemblerWasmInJSInliningReducer>().decide_object_is_smi(input) {
                        IsSmiDecision::True => {
                            return rt::base_after!(
                                self.asm::<AssemblerWasmInJSInliningReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceWasmInJSInliningReducer
                            )
                            .word32_constant_i32(1)
                            .base;
                        }
                        IsSmiDecision::False => {
                            return rt::base_after!(
                                self.asm::<AssemblerWasmInJSInliningReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceWasmInJSInliningReducer
                            )
                            .word32_constant_i32(0)
                            .base;
                        }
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
                    match self.asm::<AssemblerWasmInJSInliningReducer>().decide_object_is_smi(input) {
                        IsSmiDecision::True => {
                            return rt::base_after!(
                                self.asm::<AssemblerWasmInJSInliningReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceWasmInJSInliningReducer
                            )
                            .word32_constant_i32(0)
                            .base;
                        }
                        IsSmiDecision::False | IsSmiDecision::Unknown => {}
                    }
                }
                ObjectIsOpKind::Number
                | ObjectIsOpKind::NumberOrUndefined
                | ObjectIsOpKind::NumberFitsInt32
                | ObjectIsOpKind::NumberOrBigInt => {
                    match self.asm::<AssemblerWasmInJSInliningReducer>().decide_object_is_smi(input) {
                        IsSmiDecision::True => {
                            return rt::base_after!(
                                self.asm::<AssemblerWasmInJSInliningReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceWasmInJSInliningReducer
                            )
                            .word32_constant_i32(1)
                            .base;
                        }
                        IsSmiDecision::False | IsSmiDecision::Unknown => {}
                    }
                }
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>::reduce_object_is::<
            V<Object>,
        >(self, input, kind, input_assumptions)
    }

    #[inline]
    pub unsafe fn reduce_word_binop_deopt_on_overflow(
        &self,
        left: V<Word>,
        right: V<Word>,
        frame_state: V<EagerFrameState>,
        kind: WordBinopDeoptOnOverflowOpKind,
        rep: WordRepresentation,
        feedback: FeedbackSource,
        mode: CheckForMinusZeroMode,
    ) -> V<Word> {
        let mut right_cst: i32 = 0;
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            if WordBinopDeoptOnOverflowOp::is_commutative(kind)
                && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(left))
                && !self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(right))
            {
                return rt::base_after!(
                    self.asm::<AssemblerWasmInJSInliningReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmInJSInliningReducer
                )
                .word_binop_deopt_on_overflow(right, left, frame_state, kind, rep, feedback, mode);
            }
            // Trying to remove unnecessary checks for minus 0 in multiplications. Note
            // that the only way to get a -0 here is if we have a negative number
            // multiplied by 0.
            if matches!(mode, CheckForMinusZeroMode::CheckForMinusZero)
                && matches!(kind, WordBinopDeoptOnOverflowOpKind::SignedMul)
            {
                let mut cst: i32 = 0;
                if (self.matcher.match_integral_word32_constant_i32(V::from_v(left), cst.p()) && cst > 0)
                    || (self.matcher.match_integral_word32_constant_i32(V::from_v(right), cst.p()) && cst > 0)
                {
                    // At least one side is strictly positive ==> this multiplication cannot
                    // produce -0.
                    return rt::base_after!(
                        self.asm::<AssemblerWasmInJSInliningReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmInJSInliningReducer
                    )
                    .word_binop_deopt_on_overflow(
                        left,
                        right,
                        frame_state,
                        kind,
                        rep,
                        feedback,
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    );
                }
            }
            // TODO(dmercadier): consider also supporting Word64 rep for this
            // optimization.
            if eq(rep.base.base, WordRepresentation::word32().base.base)
                && matches!(kind, WordBinopDeoptOnOverflowOpKind::SignedAdd)
                && self.matcher.match_integral_word32_constant_i32(V::from_v(right), right_cst.p())
            {
                // (x + a) + b => x + (a + b) where a and b are constants and have the
                // same sign.
                let left_input = self.matcher.try_cast_op_mask_t::<WordBinopDeoptOnOverflowOp, { OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<WordBinopDeoptOnOverflowOp, 0xff000000ff, 124>::VALUE }>(V::from_v(left));
                if !left_input.is_null() {
                    let mut left_cst: i32 = 0;
                    if self.matcher.match_integral_word32_constant_i32(V::from_v(left_input.right()), left_cst.p())
                        && (right_cst >= 0) == (left_cst >= 0)
                    {
                        let mut left_plus_right: i32 = 0;
                        let overflow = signed_add_overflow32(left_cst, right_cst, left_plus_right.p());
                        if !overflow {
                            return V::from_op_index(
                                rt::base_after!(
                                    self.asm::<AssemblerWasmInJSInliningReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceWasmInJSInliningReducer
                                )
                                .word32_signed_add_deopt_on_overflow(
                                    ConstOrV::from_v(left_input.left()),
                                    <ConstOrV<Word32, u32>>::new(left_plus_right as u32),
                                    frame_state,
                                    feedback,
                                    CheckForMinusZeroMode::DontCheckForMinusZero,
                                ),
                            );
                        }
                    }
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>::reduce_word_binop_deopt_on_overflow::<V<Word>, V<EagerFrameState>>(self, left, right, frame_state, kind, rep, feedback, mode))
    }
}

impl SimplifiedOptimizationReducer<MachineOptimizationReducerGraphEmitter> {
    #[inline]
    pub unsafe fn construct(&self) {
        MachineOptimizationReducerGraphEmitter::construct(self);
        self.m().matcher = rt::base_after!(
            self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
            AssemblerData,
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
        )
        .matcher();
    }

    #[inline]
    pub unsafe fn destroy(&self) { MachineOptimizationReducerGraphEmitter::destroy(self); }

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_untagged(
        &self,
        input: V<JSPrimitive>,
        kind: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        input_assumptions: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> V<Untagged> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let convert = self.matcher.try_cast::<ConvertUntaggedToJSPrimitiveOp, { OperationT::<ConvertUntaggedToJSPrimitiveOp>::OPCODE as u8 }>(V::from_v_js_primitive(input));
            if !convert.is_null() {
                match convert.kind {
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumber
                    | ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumberOrUndefined
                    | ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number => {
                        if matches!(input_assumptions, TruncateJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball)
                        {
                            // There is an unnecessary convertion to JSPrimitive. We'll bypass
                            // it and simply to an untagged conversion/truncation.
                            match multi::<
                                _,
                                _,
                                MultiSwitchIntegral<TruncateJSPrimitiveToUntaggedOpUntaggedKind, 4>,
                                { MAX_VALUE },
                                MultiSwitch<RegisterRepresentation>,
                            >(convert.input_rep, kind)
                            {
                                3 => {
                                    return V::from_v_word32_word_with_bits(
                                        rt::base_after!(
                                            self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                            AssemblerData,
                                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                        )
                                        .js_truncate_float64_to_word32(ConstOrV::from_v(convert.input::<Float64>())),
                                    );
                                }
                                _ => {
                                    // TODO(dmercadier): support more cases.
                                }
                            }
                        }
                        if matches!(
                            convert.input_interpretation,
                            ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed
                        ) && eq(convert.input_rep.base, RegisterRepresentation::word32().base)
                            && matches!(kind, TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32)
                        {
                            // Signed conversion from Word32 to Number and back to Word32 can be
                            // completely replaced with the original input.
                            return V::from_v_word32_word_with_bits(convert.input::<Word32>());
                        }
                        // When converting to a single bit, signedness doesn't matter.
                        if eq(convert.input_rep.base, RegisterRepresentation::word32().base)
                            && matches!(kind, TruncateJSPrimitiveToUntaggedOpUntaggedKind::Bit)
                        {
                            return V::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .word32_select(
                                    ConstOrV::from_v(
                                        rt::base_after!(
                                            self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                            AssemblerData,
                                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                        )
                                        .word32_equal(
                                            ConstOrV::from_v(convert.input::<Word32>()),
                                            <ConstOrV<Word32, u32>>::new(0),
                                        ),
                                    ),
                                    <ConstOrV<Word32, u32>>::new(0),
                                    <ConstOrV<Word32, u32>>::new(1),
                                ),
                            );
                        }
                    }
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi => {
                        if eq(convert.input_rep.base, RegisterRepresentation::word32().base)
                            && matches!(kind, TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32)
                        {
                            return V::from_v_word32_word_with_bits(convert.input::<Word32>());
                        }
                    }
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::BigInt
                    | ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Boolean
                    | ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::String => {}
                }
            }
            let mut cst = Handle_2::<HeapObject>::new();
            if matches!(kind, TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32)
                && self.matcher.match_heap_constant(V::from_v_js_primitive(input), cst.p())
            {
                let mut optimized_out = <Tagged<OptimizedOut>>::new();
                if try_cast::<
                    OptimizedOut,
                    HeapObject,
                    _,
                    _,
                    CastTraitsImpl<OptimizedOut>,
                    CastTraitsOptimizedOut,
                    (),
                    _,
                    CastTraitsOptimizedOut,
                    (),
                    _,
                    _,
                    _,
                    _,
                >(cst.deref_heap_object(), optimized_out.p())
                {
                    // OptimizedOut happens in dead code, so this truncation doesn't matter.
                    return V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                        )
                        .word32_constant_i32(0),
                    );
                } else {
                    let mut hole = <Tagged<TheHole>>::new();
                    if try_cast::<
                        TheHole,
                        HeapObject,
                        _,
                        _,
                        CastTraitsImpl<TheHole>,
                        CastTraitsTheHole,
                        (),
                        _,
                        CastTraitsTheHole,
                        (),
                        _,
                        _,
                        _,
                        _,
                    >(cst.deref_heap_object(), hole.p())
                    {
                        // Holes are allowed for InputAssumptions::NumberOrOddballOrHole.
                        // Hole->Undefined->nan->0.
                        return V::from_v_word32_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .word32_constant_i32(0),
                        );
                    } else {
                        let mut heap_number = <Tagged<HeapNumber>>::new();
                        if try_cast::<
                            HeapNumber,
                            HeapObject,
                            _,
                            _,
                            CastTraitsImpl<HeapNumber>,
                            CastTraitsHeapNumber,
                            (),
                            _,
                            CastTraitsHeapNumber,
                            (),
                            _,
                            _,
                            _,
                            _,
                        >(cst.deref_heap_object(), heap_number.p())
                        {
                            return V::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .word32_constant_i32(double_to_int32(heap_number.value())),
                            );
                        } else {
                            let mut oddball = <Tagged<Oddball>>::new();
                            if try_cast::<
                                Oddball,
                                HeapObject,
                                _,
                                _,
                                CastTraitsImpl<Oddball>,
                                CastTraitsOddball,
                                (),
                                _,
                                CastTraitsOddball,
                                (),
                                _,
                                _,
                                _,
                                _,
                            >(cst.deref_heap_object(), oddball.p())
                            {
                                return V::from_v_word32_word_with_bits(
                                    rt::base_after!(
                                        self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                    )
                                    .word32_constant_i32(double_to_int32(oddball.to_number_raw())),
                                );
                            }
                        }
                    }
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>::reduce_truncate_js_primitive_to_untagged::<V<JSPrimitive>>(self, input, kind, input_assumptions))
    }

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_word32_or_deopt(
        &self,
        input: V<JSPrimitive>,
        frame_state: V<EagerFrameState>,
        input_requirement: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        feedback: Ptr<FeedbackSource>,
    ) -> V<Word32> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            // Fold truncate_js_primitive_to_word32_or_deopt(convert_untagged_to_js_primitive(x))
            // -> x if the conversion kinds are compatible.
            let convert = self.matcher.try_cast::<ConvertUntaggedToJSPrimitiveOp, { OperationT::<ConvertUntaggedToJSPrimitiveOp>::OPCODE as u8 }>(V::from_v_js_primitive(input));
            if !convert.is_null() {
                let is_valid_conversion: bool =
                    if matches!(input_requirement, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Smi) {
                        matches!(convert.kind, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi)
                    } else {
                        eq_4(
                            convert.kind,
                            any_of::<
                                tuple<
                                    Ptr<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>,
                                    Ptr<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>,
                                    Ptr<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>,
                                >,
                            >::new(
                                Ptr::to(&mut ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi),
                                Ptr::to(&mut ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number),
                                Ptr::to(&mut ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumber),
                            ),
                        )
                    };
                if is_valid_conversion && eq(convert.input_rep.base, RegisterRepresentation::word32().base) {
                    return convert.input::<Word32>();
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>::reduce_truncate_js_primitive_to_word32_or_deopt::<V<JSPrimitive>, V<EagerFrameState>>(self, input, frame_state, input_requirement, *feedback))
    }

    #[inline]
    pub unsafe fn reduce_change_or_deopt(
        &self,
        input: V<Untagged>,
        frame_state: V<EagerFrameState>,
        kind: ChangeOrDeoptOpKind,
        minus_zero_mode: CheckForMinusZeroMode,
        feedback: Ptr<FeedbackSource>,
    ) -> V<Untagged> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            if matches!(kind, ChangeOrDeoptOpKind::Float64ToInt32) {
                let mut cst = 0.0f64;
                if self.matcher.match_float64_constant(V::from_v_untagged(input), cst.p()) && is_int32_double(cst) {
                    return V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                        )
                        .word32_constant_i32(rt::f64_to_i32(cst)),
                    );
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>::reduce_change_or_deopt::<V<Untagged>, V<EagerFrameState>>(self, input, frame_state, kind, minus_zero_mode, *feedback))
    }

    #[inline]
    pub unsafe fn reduce_object_is(
        &self,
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
                    match self.asm::<AssemblerTurbolevEarlyLoweringReducer>().decide_object_is_smi(input) {
                        IsSmiDecision::True => {
                            return rt::base_after!(
                                self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .word32_constant_i32(1)
                            .base;
                        }
                        IsSmiDecision::False => {
                            return rt::base_after!(
                                self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .word32_constant_i32(0)
                            .base;
                        }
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
                    match self.asm::<AssemblerTurbolevEarlyLoweringReducer>().decide_object_is_smi(input) {
                        IsSmiDecision::True => {
                            return rt::base_after!(
                                self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .word32_constant_i32(0)
                            .base;
                        }
                        IsSmiDecision::False | IsSmiDecision::Unknown => {}
                    }
                }
                ObjectIsOpKind::Number
                | ObjectIsOpKind::NumberOrUndefined
                | ObjectIsOpKind::NumberFitsInt32
                | ObjectIsOpKind::NumberOrBigInt => {
                    match self.asm::<AssemblerTurbolevEarlyLoweringReducer>().decide_object_is_smi(input) {
                        IsSmiDecision::True => {
                            return rt::base_after!(
                                self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .word32_constant_i32(1)
                            .base;
                        }
                        IsSmiDecision::False | IsSmiDecision::Unknown => {}
                    }
                }
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>::reduce_object_is::<V<Object>>(self, input, kind, input_assumptions)
    }

    #[inline]
    pub unsafe fn reduce_word_binop_deopt_on_overflow(
        &self,
        left: V<Word>,
        right: V<Word>,
        frame_state: V<EagerFrameState>,
        kind: WordBinopDeoptOnOverflowOpKind,
        rep: WordRepresentation,
        feedback: FeedbackSource,
        mode: CheckForMinusZeroMode,
    ) -> V<Word> {
        let mut right_cst: i32 = 0;
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            if WordBinopDeoptOnOverflowOp::is_commutative(kind)
                && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(left))
                && !self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(right))
            {
                return rt::base_after!(
                    self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                )
                .word_binop_deopt_on_overflow(right, left, frame_state, kind, rep, feedback, mode);
            }
            // Trying to remove unnecessary checks for minus 0 in multiplications. Note
            // that the only way to get a -0 here is if we have a negative number
            // multiplied by 0.
            if matches!(mode, CheckForMinusZeroMode::CheckForMinusZero)
                && matches!(kind, WordBinopDeoptOnOverflowOpKind::SignedMul)
            {
                let mut cst: i32 = 0;
                if (self.matcher.match_integral_word32_constant_i32(V::from_v(left), cst.p()) && cst > 0)
                    || (self.matcher.match_integral_word32_constant_i32(V::from_v(right), cst.p()) && cst > 0)
                {
                    // At least one side is strictly positive ==> this multiplication cannot
                    // produce -0.
                    return rt::base_after!(
                        self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                    )
                    .word_binop_deopt_on_overflow(
                        left,
                        right,
                        frame_state,
                        kind,
                        rep,
                        feedback,
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    );
                }
            }
            // TODO(dmercadier): consider also supporting Word64 rep for this
            // optimization.
            if eq(rep.base.base, WordRepresentation::word32().base.base)
                && matches!(kind, WordBinopDeoptOnOverflowOpKind::SignedAdd)
                && self.matcher.match_integral_word32_constant_i32(V::from_v(right), right_cst.p())
            {
                // (x + a) + b => x + (a + b) where a and b are constants and have the
                // same sign.
                let left_input = self.matcher.try_cast_op_mask_t::<WordBinopDeoptOnOverflowOp, { OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<WordBinopDeoptOnOverflowOp, 0xff000000ff, 124>::VALUE }>(V::from_v(left));
                if !left_input.is_null() {
                    let mut left_cst: i32 = 0;
                    if self.matcher.match_integral_word32_constant_i32(V::from_v(left_input.right()), left_cst.p())
                        && (right_cst >= 0) == (left_cst >= 0)
                    {
                        let mut left_plus_right: i32 = 0;
                        let overflow = signed_add_overflow32(left_cst, right_cst, left_plus_right.p());
                        if !overflow {
                            return V::from_op_index(
                                rt::base_after!(
                                    self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .word32_signed_add_deopt_on_overflow(
                                    ConstOrV::from_v(left_input.left()),
                                    <ConstOrV<Word32, u32>>::new(left_plus_right as u32),
                                    frame_state,
                                    feedback,
                                    CheckForMinusZeroMode::DontCheckForMinusZero,
                                ),
                            );
                        }
                    }
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>::reduce_word_binop_deopt_on_overflow::<V<Word>, V<EagerFrameState>>(self, left, right, frame_state, kind, rep, feedback, mode))
    }
}

impl
    SimplifiedOptimizationReducer<
        VariableReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
        >,
    >
{
    #[inline]
    pub unsafe fn construct(&self) {
        VariableReducer::<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
        >::construct_assembler_emit_projection_reducer(self);
        self.m().matcher = rt::base_after!(
            self.asm::<AssemblerSimplifiedOptimizationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceSimplifiedOptimizationReducer
        )
        .matcher();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        VariableReducer::<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
        >::destroy(self);
    }

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_untagged(
        &self,
        input: V<JSPrimitive>,
        kind: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        input_assumptions: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> V<Untagged> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let convert = self.matcher.try_cast::<ConvertUntaggedToJSPrimitiveOp, { OperationT::<ConvertUntaggedToJSPrimitiveOp>::OPCODE as u8 }>(V::from_v_js_primitive(input));
            if !convert.is_null() {
                match convert.kind {
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumber
                    | ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumberOrUndefined
                    | ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number => {
                        if matches!(input_assumptions, TruncateJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball)
                        {
                            // There is an unnecessary convertion to JSPrimitive. We'll bypass
                            // it and simply to an untagged conversion/truncation.
                            match multi::<
                                _,
                                _,
                                MultiSwitchIntegral<TruncateJSPrimitiveToUntaggedOpUntaggedKind, 4>,
                                { MAX_VALUE },
                                MultiSwitch<RegisterRepresentation>,
                            >(convert.input_rep, kind)
                            {
                                3 => {
                                    return V::from_v_word32_word_with_bits(
                                        rt::base_after!(
                                            self.asm::<AssemblerSimplifiedOptimizationReducer>(),
                                            AssemblerData,
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                                        )
                                        .js_truncate_float64_to_word32(ConstOrV::from_v(convert.input::<Float64>())),
                                    );
                                }
                                _ => {
                                    // TODO(dmercadier): support more cases.
                                }
                            }
                        }
                        if matches!(
                            convert.input_interpretation,
                            ConvertUntaggedToJSPrimitiveOpInputInterpretation::Signed
                        ) && eq(convert.input_rep.base, RegisterRepresentation::word32().base)
                            && matches!(kind, TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32)
                        {
                            // Signed conversion from Word32 to Number and back to Word32 can be
                            // completely replaced with the original input.
                            return V::from_v_word32_word_with_bits(convert.input::<Word32>());
                        }
                        // When converting to a single bit, signedness doesn't matter.
                        if eq(convert.input_rep.base, RegisterRepresentation::word32().base)
                            && matches!(kind, TruncateJSPrimitiveToUntaggedOpUntaggedKind::Bit)
                        {
                            return V::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerSimplifiedOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .word32_select(
                                    ConstOrV::from_v(
                                        rt::base_after!(
                                            self.asm::<AssemblerSimplifiedOptimizationReducer>(),
                                            AssemblerData,
                                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                                        )
                                        .word32_equal(
                                            ConstOrV::from_v(convert.input::<Word32>()),
                                            <ConstOrV<Word32, u32>>::new(0),
                                        ),
                                    ),
                                    <ConstOrV<Word32, u32>>::new(0),
                                    <ConstOrV<Word32, u32>>::new(1),
                                ),
                            );
                        }
                    }
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi => {
                        if eq(convert.input_rep.base, RegisterRepresentation::word32().base)
                            && matches!(kind, TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32)
                        {
                            return V::from_v_word32_word_with_bits(convert.input::<Word32>());
                        }
                    }
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::BigInt
                    | ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Boolean
                    | ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::String => {}
                }
            }
            let mut cst = Handle_2::<HeapObject>::new();
            if matches!(kind, TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32)
                && self.matcher.match_heap_constant(V::from_v_js_primitive(input), cst.p())
            {
                let mut optimized_out = <Tagged<OptimizedOut>>::new();
                if try_cast::<
                    OptimizedOut,
                    HeapObject,
                    _,
                    _,
                    CastTraitsImpl<OptimizedOut>,
                    CastTraitsOptimizedOut,
                    (),
                    _,
                    CastTraitsOptimizedOut,
                    (),
                    _,
                    _,
                    _,
                    _,
                >(cst.deref_heap_object(), optimized_out.p())
                {
                    // OptimizedOut happens in dead code, so this truncation doesn't matter.
                    return V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerSimplifiedOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                        )
                        .word32_constant_i32(0),
                    );
                } else {
                    let mut hole = <Tagged<TheHole>>::new();
                    if try_cast::<
                        TheHole,
                        HeapObject,
                        _,
                        _,
                        CastTraitsImpl<TheHole>,
                        CastTraitsTheHole,
                        (),
                        _,
                        CastTraitsTheHole,
                        (),
                        _,
                        _,
                        _,
                        _,
                    >(cst.deref_heap_object(), hole.p())
                    {
                        // Holes are allowed for InputAssumptions::NumberOrOddballOrHole.
                        // Hole->Undefined->nan->0.
                        return V::from_v_word32_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerSimplifiedOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceSimplifiedOptimizationReducer
                            )
                            .word32_constant_i32(0),
                        );
                    } else {
                        let mut heap_number = <Tagged<HeapNumber>>::new();
                        if try_cast::<
                            HeapNumber,
                            HeapObject,
                            _,
                            _,
                            CastTraitsImpl<HeapNumber>,
                            CastTraitsHeapNumber,
                            (),
                            _,
                            CastTraitsHeapNumber,
                            (),
                            _,
                            _,
                            _,
                            _,
                        >(cst.deref_heap_object(), heap_number.p())
                        {
                            return V::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerSimplifiedOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .word32_constant_i32(double_to_int32(heap_number.value())),
                            );
                        } else {
                            let mut oddball = <Tagged<Oddball>>::new();
                            if try_cast::<
                                Oddball,
                                HeapObject,
                                _,
                                _,
                                CastTraitsImpl<Oddball>,
                                CastTraitsOddball,
                                (),
                                _,
                                CastTraitsOddball,
                                (),
                                _,
                                _,
                                _,
                                _,
                            >(cst.deref_heap_object(), oddball.p())
                            {
                                return V::from_v_word32_word_with_bits(
                                    rt::base_after!(
                                        self.asm::<AssemblerSimplifiedOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                                    )
                                    .word32_constant_i32(double_to_int32(oddball.to_number_raw())),
                                );
                            }
                        }
                    }
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
        >::reduce_truncate_js_primitive_to_untagged::<V<JSPrimitive>>(
            self, input, kind, input_assumptions
        ))
    }

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_word32_or_deopt(
        &self,
        input: V<JSPrimitive>,
        frame_state: V<EagerFrameState>,
        input_requirement: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        feedback: Ptr<FeedbackSource>,
    ) -> V<Word32> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            // Fold truncate_js_primitive_to_word32_or_deopt(convert_untagged_to_js_primitive(x))
            // -> x if the conversion kinds are compatible.
            let convert = self.matcher.try_cast::<ConvertUntaggedToJSPrimitiveOp, { OperationT::<ConvertUntaggedToJSPrimitiveOp>::OPCODE as u8 }>(V::from_v_js_primitive(input));
            if !convert.is_null() {
                let is_valid_conversion: bool =
                    if matches!(input_requirement, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind::Smi) {
                        matches!(convert.kind, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi)
                    } else {
                        eq_4(
                            convert.kind,
                            any_of::<
                                tuple<
                                    Ptr<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>,
                                    Ptr<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>,
                                    Ptr<ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind>,
                                >,
                            >::new(
                                Ptr::to(&mut ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi),
                                Ptr::to(&mut ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number),
                                Ptr::to(&mut ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumber),
                            ),
                        )
                    };
                if is_valid_conversion && eq(convert.input_rep.base, RegisterRepresentation::word32().base) {
                    return convert.input::<Word32>();
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
        >::reduce_truncate_js_primitive_to_word32_or_deopt::<V<JSPrimitive>, V<EagerFrameState>>(
            self,
            input,
            frame_state,
            input_requirement,
            *feedback,
        ))
    }

    #[inline]
    pub unsafe fn reduce_change_or_deopt(
        &self,
        input: V<Untagged>,
        frame_state: V<EagerFrameState>,
        kind: ChangeOrDeoptOpKind,
        minus_zero_mode: CheckForMinusZeroMode,
        feedback: Ptr<FeedbackSource>,
    ) -> V<Untagged> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            if matches!(kind, ChangeOrDeoptOpKind::Float64ToInt32) {
                let mut cst = 0.0f64;
                if self.matcher.match_float64_constant(V::from_v_untagged(input), cst.p()) && is_int32_double(cst) {
                    return V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerSimplifiedOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceSimplifiedOptimizationReducer
                        )
                        .word32_constant_i32(rt::f64_to_i32(cst)),
                    );
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
        >::reduce_change_or_deopt::<V<Untagged>, V<EagerFrameState>>(
            self,
            input,
            frame_state,
            kind,
            minus_zero_mode,
            *feedback,
        ))
    }

    #[inline]
    pub unsafe fn reduce_convert(&self, input: V<Object>, from: ConvertOpKind, to: ConvertOpKind) -> V<Object> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            if matches!(to, ConvertOpKind::HeapObject) {
                match self.asm::<AssemblerSimplifiedOptimizationReducer>().decide_object_is_smi(input) {
                    IsSmiDecision::False => return input,
                    IsSmiDecision::True => {
                        return V::from_v_heap_number(
                            rt::base_after!(
                                self.asm::<AssemblerSimplifiedOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceSimplifiedOptimizationReducer
                            )
                            .convert_int32_to_heap_number(
                                rt::base_after!(
                                    self.asm::<AssemblerSimplifiedOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .untag_smi(V::cast(input)),
                            ),
                        );
                    }
                    IsSmiDecision::Unknown => {}
                }
            }
            if matches!(to, ConvertOpKind::Smi)
                && matches!(
                    self.asm::<AssemblerSimplifiedOptimizationReducer>().decide_object_is_smi(input),
                    IsSmiDecision::True
                )
            {
                return input;
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
        >::reduce_convert::<V<Object>>(self, input, from, to))
    }

    #[inline]
    pub unsafe fn reduce_object_is(
        &self,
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
                    match self.asm::<AssemblerSimplifiedOptimizationReducer>().decide_object_is_smi(input) {
                        IsSmiDecision::True => {
                            return rt::base_after!(
                                self.asm::<AssemblerSimplifiedOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceSimplifiedOptimizationReducer
                            )
                            .word32_constant_i32(1)
                            .base;
                        }
                        IsSmiDecision::False => {
                            return rt::base_after!(
                                self.asm::<AssemblerSimplifiedOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceSimplifiedOptimizationReducer
                            )
                            .word32_constant_i32(0)
                            .base;
                        }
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
                    match self.asm::<AssemblerSimplifiedOptimizationReducer>().decide_object_is_smi(input) {
                        IsSmiDecision::True => {
                            return rt::base_after!(
                                self.asm::<AssemblerSimplifiedOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceSimplifiedOptimizationReducer
                            )
                            .word32_constant_i32(0)
                            .base;
                        }
                        IsSmiDecision::False | IsSmiDecision::Unknown => {}
                    }
                }
                ObjectIsOpKind::Number
                | ObjectIsOpKind::NumberOrUndefined
                | ObjectIsOpKind::NumberFitsInt32
                | ObjectIsOpKind::NumberOrBigInt => {
                    match self.asm::<AssemblerSimplifiedOptimizationReducer>().decide_object_is_smi(input) {
                        IsSmiDecision::True => {
                            return rt::base_after!(
                                self.asm::<AssemblerSimplifiedOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceSimplifiedOptimizationReducer
                            )
                            .word32_constant_i32(1)
                            .base;
                        }
                        IsSmiDecision::False | IsSmiDecision::Unknown => {}
                    }
                }
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>::reduce_object_is::<V<Object>>(self, input, kind, input_assumptions)
    }

    #[inline]
    pub unsafe fn reduce_word_binop_deopt_on_overflow(
        &self,
        left: V<Word>,
        right: V<Word>,
        frame_state: V<EagerFrameState>,
        kind: WordBinopDeoptOnOverflowOpKind,
        rep: WordRepresentation,
        feedback: FeedbackSource,
        mode: CheckForMinusZeroMode,
    ) -> V<Word> {
        let mut right_cst: i32 = 0;
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            if WordBinopDeoptOnOverflowOp::is_commutative(kind)
                && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(left))
                && !self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(right))
            {
                return rt::base_after!(
                    self.asm::<AssemblerSimplifiedOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                )
                .word_binop_deopt_on_overflow(right, left, frame_state, kind, rep, feedback, mode);
            }
            // Trying to remove unnecessary checks for minus 0 in multiplications. Note
            // that the only way to get a -0 here is if we have a negative number
            // multiplied by 0.
            if matches!(mode, CheckForMinusZeroMode::CheckForMinusZero)
                && matches!(kind, WordBinopDeoptOnOverflowOpKind::SignedMul)
            {
                let mut cst: i32 = 0;
                if (self.matcher.match_integral_word32_constant_i32(V::from_v(left), cst.p()) && cst > 0)
                    || (self.matcher.match_integral_word32_constant_i32(V::from_v(right), cst.p()) && cst > 0)
                {
                    // At least one side is strictly positive ==> this multiplication cannot
                    // produce -0.
                    return rt::base_after!(
                        self.asm::<AssemblerSimplifiedOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceSimplifiedOptimizationReducer
                    )
                    .word_binop_deopt_on_overflow(
                        left,
                        right,
                        frame_state,
                        kind,
                        rep,
                        feedback,
                        CheckForMinusZeroMode::DontCheckForMinusZero,
                    );
                }
            }
            // TODO(dmercadier): consider also supporting Word64 rep for this
            // optimization.
            if eq(rep.base.base, WordRepresentation::word32().base.base)
                && matches!(kind, WordBinopDeoptOnOverflowOpKind::SignedAdd)
                && self.matcher.match_integral_word32_constant_i32(V::from_v(right), right_cst.p())
            {
                // (x + a) + b => x + (a + b) where a and b are constants and have the
                // same sign.
                let left_input = self.matcher.try_cast_op_mask_t::<WordBinopDeoptOnOverflowOp, { OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<WordBinopDeoptOnOverflowOp, 0xff000000ff, 124>::VALUE }>(V::from_v(left));
                if !left_input.is_null() {
                    let mut left_cst: i32 = 0;
                    if self.matcher.match_integral_word32_constant_i32(V::from_v(left_input.right()), left_cst.p())
                        && (right_cst >= 0) == (left_cst >= 0)
                    {
                        let mut left_plus_right: i32 = 0;
                        let overflow = signed_add_overflow32(left_cst, right_cst, left_plus_right.p());
                        if !overflow {
                            return V::from_op_index(
                                rt::base_after!(
                                    self.asm::<AssemblerSimplifiedOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer
                                )
                                .word32_signed_add_deopt_on_overflow(
                                    ConstOrV::from_v(left_input.left()),
                                    <ConstOrV<Word32, u32>>::new(left_plus_right as u32),
                                    frame_state,
                                    feedback,
                                    CheckForMinusZeroMode::DontCheckForMinusZero,
                                ),
                            );
                        }
                    }
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
        >::reduce_word_binop_deopt_on_overflow::<V<Word>, V<EagerFrameState>>(
            self,
            left,
            right,
            frame_state,
            kind,
            rep,
            feedback,
            mode,
        ))
    }
}

impl<Next: Copy> SimplifiedOptimizationReducer<Next> {
    #[inline]
    pub unsafe fn asm<T: Copy>(&self) -> Ptr<T> { self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast() }
}
