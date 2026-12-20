// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/simplified-optimization-reducer.h
// What libv8.so has in another form than src/compiler/turboshaft/simplified_optimization_reducer.rs, or alone.

use super::*;

impl
    SimplifiedOptimizationReducer<
        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_word_binop_deopt_on_overflow(
        this: *mut Self,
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
                && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Word>(left))
                && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Word>(right))
            {
                return AssemblerOpInterfaceWasmInJSInliningReducer::word_binop_deopt_on_overflow::<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmInJSInliningReducer>(this)),
                    right,
                    left,
                    frame_state,
                    kind,
                    rep,
                    feedback,
                    mode,
                );
            }
            // Trying to remove unnecessary checks for minus 0 in multiplications. Note
            // that the only way to get a -0 here is if we have a negative number
            // multiplied by 0.
            if matches!(mode, CheckForMinusZeroMode::CheckForMinusZero)
                && matches!(kind, WordBinopDeoptOnOverflowOpKind::SignedMul)
            {
                let mut cst: i32 = 0;
                if ((*(*this).matcher).match_integral_word32_constant_i32(V::<Any>::from_v::<Word>(left), &raw mut cst)
                    && cst > 0)
                    || ((*(*this).matcher)
                        .match_integral_word32_constant_i32(V::<Any>::from_v::<Word>(right), &raw mut cst)
                        && cst > 0)
                {
                    // At least one side is strictly positive ==> this multiplication cannot
                    // produce -0.
                    return AssemblerOpInterfaceWasmInJSInliningReducer::word_binop_deopt_on_overflow::<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmInJSInliningReducer>(this)),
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
                && (*(*this).matcher)
                    .match_integral_word32_constant_i32(V::<Any>::from_v::<Word>(right), &raw mut right_cst)
            {
                // (x + a) + b => x + (a + b) where a and b are constants and have the
                // same sign.
                let left_input = (*(*this).matcher).try_cast_op_mask_t::<WordBinopDeoptOnOverflowOp, { OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<WordBinopDeoptOnOverflowOp, 0xff000000ff, 123>::VALUE }>(V::<AnyOrNone>::from_v::<Word>(left));
                if !left_input.is_null() {
                    let mut left_cst: i32 = 0;
                    if (*(*this).matcher).match_integral_word32_constant_i32(
                        V::<Any>::from_v::<Word>(WordBinopDeoptOnOverflowOp::right(left_input)),
                        &raw mut left_cst,
                    ) && (right_cst >= 0) == (left_cst >= 0)
                    {
                        let mut left_plus_right: i32 = 0;
                        let overflow = signed_add_overflow32(left_cst, right_cst, &raw mut left_plus_right);
                        if !overflow {
                            return V::from_op_index(
                                AssemblerOpInterfaceWasmInJSInliningReducer::word32_signed_add_deopt_on_overflow(
                                    rt::base_after::<AssemblerData, _, _>(
                                        Self::asm::<AssemblerWasmInJSInliningReducer>(this),
                                    ),
                                    ConstOrV::<Word32, u32>::from_v(WordBinopDeoptOnOverflowOp::left(left_input)),
                                    ConstOrV::<Word32, u32>::new(left_plus_right as u32),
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
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>::reduce_word_binop_deopt_on_overflow::<V<Word>, V<EagerFrameState>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>, AssemblerWasmInJSInliningReducer, GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>, WasmInJSInliningReducer, (), GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>, ()>(this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>, left, right, frame_state, kind, rep, feedback, mode))
    }
}

impl SimplifiedOptimizationReducer<MachineOptimizationReducerGraphEmitter> {
    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_untagged(
        this: *mut Self,
        input: V<JSPrimitive>,
        kind: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        input_assumptions: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> V<Untagged> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let convert = (*(*this).matcher).try_cast::<ConvertUntaggedToJSPrimitiveOp, { OperationT::<ConvertUntaggedToJSPrimitiveOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v::<JSPrimitive>(input));
            if !convert.is_null() {
                match (*convert).kind {
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumber
                    | ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumberOrUndefined
                    | ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number => {
                        if matches!(input_assumptions, TruncateJSPrimitiveToUntaggedOpInputAssumptions::NumberOrOddball)
                        {
                            // There is an unnecessary convertion to JSPrimitive. We'll bypass
                            // it and simply to an untagged conversion/truncation.
                            match multi::<
                                RegisterRepresentation,
                                TruncateJSPrimitiveToUntaggedOpUntaggedKind,
                                MultiSwitchIntegral<TruncateJSPrimitiveToUntaggedOpUntaggedKind, 4>,
                                { MAX_VALUE },
                                MultiSwitch<RegisterRepresentation>,
                            >((*convert).input_rep, kind)
                            {
                                3 => {
                                    return V::<Untagged>::from_v::<Word32>(
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::js_truncate_float64_to_word32(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                                AssemblerTurbolevEarlyLoweringReducer,
                                            >(
                                                this
                                            )),
                                            ConstOrV::<Float64, f64>::from_v(ConvertUntaggedToJSPrimitiveOp::input::<
                                                Float64,
                                            >(
                                                convert
                                            )),
                                        ),
                                    );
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
                            return V::from_v::<Word32>(ConvertUntaggedToJSPrimitiveOp::input::<Word32>(convert));
                        }
                        // When converting to a single bit, signedness doesn't matter.
                        if eq((*convert).input_rep.base, RegisterRepresentation::word32().base)
                            && matches!(kind, TruncateJSPrimitiveToUntaggedOpUntaggedKind::Bit)
                        {
                            return V::from_v::<Word32>(
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_select::<
                                    MachineOptimizationReducerGraphEmitter,
                                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                    AssemblerTurbolevEarlyLoweringReducer,
                                    GraphEmitter<
                                        StackBottom<
                                            AssemblerTurbolevEarlyLoweringReducer,
                                            List1RequiredOptimizationReducer,
                                        >,
                                    >,
                                    ReducerBase<
                                        GraphEmitter<
                                            StackBottom<
                                                AssemblerTurbolevEarlyLoweringReducer,
                                                List1RequiredOptimizationReducer,
                                            >,
                                        >,
                                    >,
                                    BlockOriginTrackingReducer,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerTurbolevEarlyLoweringReducer,
                                    >(this)),
                                    ConstOrV::<Word32, u32>::from_v(
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_equal(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                                AssemblerTurbolevEarlyLoweringReducer,
                                            >(
                                                this
                                            )),
                                            ConstOrV::<Word32, u32>::from_v(ConvertUntaggedToJSPrimitiveOp::input::<
                                                Word32,
                                            >(
                                                convert
                                            )),
                                            ConstOrV::<Word32, u32>::new(0),
                                        ),
                                    ),
                                    ConstOrV::<Word32, u32>::new(0),
                                    ConstOrV::<Word32, u32>::new(1),
                                ),
                            );
                        }
                    }
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi => {
                        if eq((*convert).input_rep.base, RegisterRepresentation::word32().base)
                            && matches!(kind, TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32)
                        {
                            return V::from_v::<Word32>(ConvertUntaggedToJSPrimitiveOp::input::<Word32>(convert));
                        }
                    }
                    ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::BigInt
                    | ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Boolean
                    | ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::String => {}
                }
            }
            let mut cst = Handle::<HeapObject>::new();
            if matches!(kind, TruncateJSPrimitiveToUntaggedOpUntaggedKind::Int32)
                && (*(*this).matcher).match_heap_constant(V::<Any>::from_v::<JSPrimitive>(input), &raw mut cst)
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
                    return V::from_v::<Word32>(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_constant_i32_block_origin_tracking_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)), 0));
                } else {
                    let mut hole = <Tagged<TheHole>>::new();
                    if try_cast::<TaggedHeapObject, Tagged<TheHole>, TheHole, HeapObject, (), (), (), (), (), (), false>(
                        cst.deref_heap_object(),
                        &raw mut hole,
                    ) {
                        // Holes are allowed for InputAssumptions::NumberOrOddballOrHole.
                        // Hole->Undefined->nan->0.
                        return V::from_v::<Word32>(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_constant_i32_block_origin_tracking_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)), 0));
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
                            return V::from_v::<Word32>(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_constant_i32_block_origin_tracking_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)), double_to_int32(HeapNumber::value(heap_number.arrow()))));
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
                                return V::from_v::<Word32>(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_constant_i32_block_origin_tracking_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)), double_to_int32(Oddball::to_number_raw(oddball.arrow()))));
                            }
                        }
                    }
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>::reduce_truncate_js_primitive_to_untagged::<V<JSPrimitive>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>, AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>, BlockOriginTrackingReducer, (), GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>, ()>(this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>, input, kind, input_assumptions))
    }

    #[inline]
    pub unsafe fn reduce_word_binop_deopt_on_overflow(
        this: *mut Self,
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
                && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Word>(left))
                && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Word>(right))
            {
                return AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word_binop_deopt_on_overflow::<
                    MachineOptimizationReducerGraphEmitter,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)),
                    right,
                    left,
                    frame_state,
                    kind,
                    rep,
                    feedback,
                    mode,
                );
            }
            // Trying to remove unnecessary checks for minus 0 in multiplications. Note
            // that the only way to get a -0 here is if we have a negative number
            // multiplied by 0.
            if matches!(mode, CheckForMinusZeroMode::CheckForMinusZero)
                && matches!(kind, WordBinopDeoptOnOverflowOpKind::SignedMul)
            {
                let mut cst: i32 = 0;
                if ((*(*this).matcher).match_integral_word32_constant_i32(V::<Any>::from_v::<Word>(left), &raw mut cst)
                    && cst > 0)
                    || ((*(*this).matcher)
                        .match_integral_word32_constant_i32(V::<Any>::from_v::<Word>(right), &raw mut cst)
                        && cst > 0)
                {
                    // At least one side is strictly positive ==> this multiplication cannot
                    // produce -0.
                    return AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word_binop_deopt_on_overflow::<
                        MachineOptimizationReducerGraphEmitter,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)),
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
                && (*(*this).matcher)
                    .match_integral_word32_constant_i32(V::<Any>::from_v::<Word>(right), &raw mut right_cst)
            {
                // (x + a) + b => x + (a + b) where a and b are constants and have the
                // same sign.
                let left_input = (*(*this).matcher).try_cast_op_mask_t::<WordBinopDeoptOnOverflowOp, { OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<WordBinopDeoptOnOverflowOp, 0xff000000ff, 123>::VALUE }>(V::<AnyOrNone>::from_v::<Word>(left));
                if !left_input.is_null() {
                    let mut left_cst: i32 = 0;
                    if (*(*this).matcher).match_integral_word32_constant_i32(
                        V::<Any>::from_v::<Word>(WordBinopDeoptOnOverflowOp::right(left_input)),
                        &raw mut left_cst,
                    ) && (right_cst >= 0) == (left_cst >= 0)
                    {
                        let mut left_plus_right: i32 = 0;
                        let overflow = signed_add_overflow32(left_cst, right_cst, &raw mut left_plus_right);
                        if !overflow {
                            return V::from_op_index(
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_signed_add_deopt_on_overflow(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerTurbolevEarlyLoweringReducer,
                                    >(this)),
                                    ConstOrV::<Word32, u32>::from_v(WordBinopDeoptOnOverflowOp::left(left_input)),
                                    ConstOrV::<Word32, u32>::new(left_plus_right as u32),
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
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>::reduce_word_binop_deopt_on_overflow::<V<Word>, V<EagerFrameState>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>, AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>, BlockOriginTrackingReducer, (), GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>, ()>(this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>, left, right, frame_state, kind, rep, feedback, mode))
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
    pub unsafe fn reduce_word_binop_deopt_on_overflow(
        this: *mut Self,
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
                && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Word>(left))
                && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Word>(right))
            {
                return AssemblerOpInterfaceSimplifiedOptimizationReducer::word_binop_deopt_on_overflow_assembler(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)),
                    right,
                    left,
                    frame_state,
                    kind,
                    rep,
                    feedback,
                    mode,
                );
            }
            // Trying to remove unnecessary checks for minus 0 in multiplications. Note
            // that the only way to get a -0 here is if we have a negative number
            // multiplied by 0.
            if matches!(mode, CheckForMinusZeroMode::CheckForMinusZero)
                && matches!(kind, WordBinopDeoptOnOverflowOpKind::SignedMul)
            {
                let mut cst: i32 = 0;
                if ((*(*this).matcher).match_integral_word32_constant_i32(V::<Any>::from_v::<Word>(left), &raw mut cst)
                    && cst > 0)
                    || ((*(*this).matcher)
                        .match_integral_word32_constant_i32(V::<Any>::from_v::<Word>(right), &raw mut cst)
                        && cst > 0)
                {
                    // At least one side is strictly positive ==> this multiplication cannot
                    // produce -0.
                    return AssemblerOpInterfaceSimplifiedOptimizationReducer::word_binop_deopt_on_overflow_assembler(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerSimplifiedOptimizationReducer>(
                            this,
                        )),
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
                && (*(*this).matcher)
                    .match_integral_word32_constant_i32(V::<Any>::from_v::<Word>(right), &raw mut right_cst)
            {
                // (x + a) + b => x + (a + b) where a and b are constants and have the
                // same sign.
                let left_input = (*(*this).matcher).try_cast_op_mask_t::<WordBinopDeoptOnOverflowOp, { OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<WordBinopDeoptOnOverflowOp, 0xff000000ff, 123>::VALUE }>(V::<AnyOrNone>::from_v::<Word>(left));
                if !left_input.is_null() {
                    let mut left_cst: i32 = 0;
                    if (*(*this).matcher).match_integral_word32_constant_i32(
                        V::<Any>::from_v::<Word>(WordBinopDeoptOnOverflowOp::right(left_input)),
                        &raw mut left_cst,
                    ) && (right_cst >= 0) == (left_cst >= 0)
                    {
                        let mut left_plus_right: i32 = 0;
                        let overflow = signed_add_overflow32(left_cst, right_cst, &raw mut left_plus_right);
                        if !overflow {
                            return V::from_op_index(
                                AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_signed_add_deopt_on_overflow(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerSimplifiedOptimizationReducer,
                                    >(this)),
                                    ConstOrV::<Word32, u32>::from_v(WordBinopDeoptOnOverflowOp::left(left_input)),
                                    ConstOrV::<Word32, u32>::new(left_plus_right as u32),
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
        >::reduce_word_binop_deopt_on_overflow::<
            V<Word>,
            V<EagerFrameState>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
            AssemblerSimplifiedOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
            GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
            (),
            GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
            (),
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
            >,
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
