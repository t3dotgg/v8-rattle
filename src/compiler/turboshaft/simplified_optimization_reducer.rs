// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/simplified-optimization-reducer.h

use crate::lib::tuple::tuple;
use crate::src::base::bits::signed_add_overflow32;
use crate::src::base::template_meta_programming::list::{List1, List1RequiredOptimizationReducer};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::CheckForMinusZeroMode;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, AssemblerOpInterfaceSimplifiedOptimizationReducer,
    AssemblerOpInterfaceTurbolevEarlyLoweringReducer, AssemblerOpInterfaceWasmInJSInliningReducer,
    AssemblerSimplifiedOptimizationReducer, AssemblerTurbolevEarlyLoweringReducer, AssemblerWasmInJSInliningReducer,
    EmitProjectionReducer, GraphEmitter, ReduceChangeOrDeopt, ReduceObjectIs, ReduceTruncateJsPrimitiveToWord32OrDeopt,
    ReduceWordBinopDeoptOnOverflow, ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{Construct, Destroy};
use crate::src::compiler::turboshaft::copying_phase::{ReduceConvert, ReduceTruncateJsPrimitiveToUntagged};
use crate::src::compiler::turboshaft::explicit_truncation_reducer::ExplicitTruncationReducer;
use crate::src::compiler::turboshaft::index::{
    Any, AnyOrNone, ConstOrV, EagerFrameState, Float, Float64, OpIndex, Untagged, V, Word, Word32,
};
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
use crate::src::compiler::turboshaft::turbolev_graph_builder::BlockOriginTrackingReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::{MultiSwitchIntegral, any_of, eq_4, multi, should_skip_optimization_step};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::turboshaft::wasm_in_js_inlining_reducer::WasmInJSInliningReducer;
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
use crate::src::objects::union::JSPrimitive;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimplifiedOptimizationReducer<Next> {
    pub base: Next,
    pub matcher: *const OperationMatcher,
}

impl<Next: Copy> SimplifiedOptimizationReducer<Next> {
    #[inline]
    pub unsafe fn construct<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self)
    where
        Next: Construct<T, W, X, V, (), (), X, (), (), ()>,
    {
        <Next as Construct<T, W, X, V, (), (), X, (), (), ()>>::construct(this as *mut Next);
        (*this).matcher = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::matcher(
            (Self::asm::<T>(this) as *const u8).add(size_of::<AssemblerData>())
                as *const AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
        );
    }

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

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> Construct<T, U, V, W, X, (), (), (), (), ()>
    for SimplifiedOptimizationReducer<Next>
where
    Next: Construct<T, W, X, V, (), (), X, (), (), ()>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { SimplifiedOptimizationReducer::<Next>::construct::<T, U, V, W, X>(this) }
}

impl<Next: Copy> Destroy for SimplifiedOptimizationReducer<Next>
where
    Next: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SimplifiedOptimizationReducer::<Next>::destroy(this) }
}

impl
    SimplifiedOptimizationReducer<
        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
    >
{
    // TODO(dmercadier): support more optimization of Untagged->Tagged->Untagged
    // and Tagged->Untagged->Tagged.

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
                                        AssemblerOpInterfaceWasmInJSInliningReducer::js_truncate_float64_to_word32(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                                AssemblerWasmInJSInliningReducer,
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
                                AssemblerOpInterfaceWasmInJSInliningReducer::word32_select_2::<
                                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                                    >,
                                    AssemblerWasmInJSInliningReducer,
                                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                                    WasmInJSInliningReducer,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(
                                        Self::asm::<AssemblerWasmInJSInliningReducer>(this),
                                    ),
                                    ConstOrV::<Word32, u32>::from_v(
                                        AssemblerOpInterfaceWasmInJSInliningReducer::word32_equal(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                                AssemblerWasmInJSInliningReducer,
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
                    return V::from_v::<Word32>(
                        AssemblerOpInterfaceWasmInJSInliningReducer::word32_constant_i32_graph_visitor(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmInJSInliningReducer>(this)),
                            0,
                        ),
                    );
                } else {
                    let mut hole = <Tagged<TheHole>>::new();
                    if try_cast::<TaggedHeapObject, Tagged<TheHole>, TheHole, HeapObject, (), (), (), (), (), (), false>(
                        cst.deref_heap_object(),
                        &raw mut hole,
                    ) {
                        // Holes are allowed for InputAssumptions::NumberOrOddballOrHole.
                        // Hole->Undefined->nan->0.
                        return V::from_v::<Word32>(
                            AssemblerOpInterfaceWasmInJSInliningReducer::word32_constant_i32_graph_visitor(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmInJSInliningReducer>(
                                    this,
                                )),
                                0,
                            ),
                        );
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
                            return V::from_v::<Word32>(
                                AssemblerOpInterfaceWasmInJSInliningReducer::word32_constant_i32_graph_visitor(
                                    rt::base_after::<AssemblerData, _, _>(
                                        Self::asm::<AssemblerWasmInJSInliningReducer>(this),
                                    ),
                                    double_to_int32(HeapNumber::value(heap_number.arrow())),
                                ),
                            );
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
                                return V::from_v::<Word32>(
                                    AssemblerOpInterfaceWasmInJSInliningReducer::word32_constant_i32_graph_visitor(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerWasmInJSInliningReducer,
                                        >(
                                            this
                                        )),
                                        double_to_int32(Oddball::to_number_raw(oddball.arrow())),
                                    ),
                                );
                            }
                        }
                    }
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>::reduce_truncate_js_primitive_to_untagged::<V<JSPrimitive>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>, AssemblerWasmInJSInliningReducer, GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>, WasmInJSInliningReducer, (), GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>, ()>(this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>, input, kind, input_assumptions))
    }

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_word32_or_deopt(
        this: *mut Self,
        input: V<JSPrimitive>,
        frame_state: V<EagerFrameState>,
        input_requirement: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        feedback: *const FeedbackSource,
    ) -> V<Word32> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            // Fold truncate_js_primitive_to_word32_or_deopt(convert_untagged_to_js_primitive(x))
            // -> x if the conversion kinds are compatible.
            let convert = (*(*this).matcher).try_cast::<ConvertUntaggedToJSPrimitiveOp, { OperationT::<ConvertUntaggedToJSPrimitiveOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v::<JSPrimitive>(input));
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
                            any_of::<
                                tuple<
                                    *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                                    *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                                    *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                                >,
                            >::new(
                                &ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi,
                                &ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number,
                                &ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumber,
                            ),
                        )
                    };
                if is_valid_conversion && eq((*convert).input_rep.base, RegisterRepresentation::word32().base) {
                    return ConvertUntaggedToJSPrimitiveOp::input::<Word32>(convert);
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>::reduce_truncate_js_primitive_to_word32_or_deopt::<V<JSPrimitive>, V<EagerFrameState>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>, AssemblerWasmInJSInliningReducer, GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>, WasmInJSInliningReducer, (), AssemblerWasmInJSInliningReducer, GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>, ()>(this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>, input, frame_state, input_requirement, *feedback))
    }

    #[inline]
    pub unsafe fn reduce_change_or_deopt(
        this: *mut Self,
        input: V<Untagged>,
        frame_state: V<EagerFrameState>,
        kind: ChangeOrDeoptOpKind,
        minus_zero_mode: CheckForMinusZeroMode,
        feedback: *const FeedbackSource,
    ) -> V<Untagged> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            if matches!(kind, ChangeOrDeoptOpKind::Float64ToInt32) {
                let mut cst = 0.0f64;
                if (*(*this).matcher).match_float64_constant(V::<Any>::from_v::<Untagged>(input), &raw mut cst)
                    && is_int32_double(cst)
                {
                    return V::from_v::<Word32>(
                        AssemblerOpInterfaceWasmInJSInliningReducer::word32_constant_i32_graph_visitor(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmInJSInliningReducer>(this)),
                            rt::f64_to_i32(cst),
                        ),
                    );
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>::reduce_change_or_deopt::<V<Untagged>, V<EagerFrameState>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>, AssemblerWasmInJSInliningReducer, GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>, WasmInJSInliningReducer, (), ()>(this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>, input, frame_state, kind, minus_zero_mode, *feedback))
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
                        return V::<Object>::from_v::<HeapNumber>(
                            AssemblerOpInterfaceWasmInJSInliningReducer::convert_int32_to_heap_number::<
                                ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                                >,
                                AssemblerWasmInJSInliningReducer,
                                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                                ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                                WasmInJSInliningReducer,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmInJSInliningReducer>(
                                    this,
                                )),
                                AssemblerOpInterfaceWasmInJSInliningReducer::untag_smi_smi_2::<
                                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                                    >,
                                    AssemblerWasmInJSInliningReducer,
                                    GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                                    ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                                    WasmInJSInliningReducer,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(
                                        Self::asm::<AssemblerWasmInJSInliningReducer>(this),
                                    ),
                                    V::<Smi>::cast::<Object>(input),
                                ),
                            ),
                        );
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
        V::from_op_index(
            UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>::reduce_convert::<
                V<Object>,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                AssemblerWasmInJSInliningReducer,
                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                WasmInJSInliningReducer,
                (),
                GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
                ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
                (),
            >(
                this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
                input,
                from,
                to,
            ),
        )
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
                        IsSmiDecision::True => {
                            return AssemblerOpInterfaceWasmInJSInliningReducer::word32_constant_i32_graph_visitor(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmInJSInliningReducer>(
                                    this,
                                )),
                                1,
                            )
                            .base;
                        }
                        IsSmiDecision::False => {
                            return AssemblerOpInterfaceWasmInJSInliningReducer::word32_constant_i32_graph_visitor(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmInJSInliningReducer>(
                                    this,
                                )),
                                0,
                            )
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
                    match AssemblerWasmInJSInliningReducer::decide_object_is_smi(
                        Self::asm::<AssemblerWasmInJSInliningReducer>(this),
                        input,
                    ) {
                        IsSmiDecision::True => {
                            return AssemblerOpInterfaceWasmInJSInliningReducer::word32_constant_i32_graph_visitor(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmInJSInliningReducer>(
                                    this,
                                )),
                                0,
                            )
                            .base;
                        }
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
                        IsSmiDecision::True => {
                            return AssemblerOpInterfaceWasmInJSInliningReducer::word32_constant_i32_graph_visitor(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmInJSInliningReducer>(
                                    this,
                                )),
                                1,
                            )
                            .base;
                        }
                        IsSmiDecision::False | IsSmiDecision::Unknown => {}
                    }
                }
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>::reduce_object_is::<
            V<Object>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
            AssemblerWasmInJSInliningReducer,
            GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
            AssemblerWasmInJSInliningReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerWasmInJSInliningReducer, List1>>>,
            WasmInJSInliningReducer,
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>,
            input,
            kind,
            input_assumptions,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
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
                                AssemblerOpInterfaceWasmInJSInliningReducer::word32_signed_add_deopt_on_overflow::<
                                    ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>,
                                    >,
                                    WasmInJSInliningReducer,
                                    AssemblerWasmInJSInliningReducer,
                                >(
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
    #[cfg(not(feature = "libv8.so"))]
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
    pub unsafe fn reduce_truncate_js_primitive_to_word32_or_deopt(
        this: *mut Self,
        input: V<JSPrimitive>,
        frame_state: V<EagerFrameState>,
        input_requirement: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        feedback: *const FeedbackSource,
    ) -> V<Word32> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            // Fold truncate_js_primitive_to_word32_or_deopt(convert_untagged_to_js_primitive(x))
            // -> x if the conversion kinds are compatible.
            let convert = (*(*this).matcher).try_cast::<ConvertUntaggedToJSPrimitiveOp, { OperationT::<ConvertUntaggedToJSPrimitiveOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v::<JSPrimitive>(input));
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
                            any_of::<
                                tuple<
                                    *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                                    *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                                    *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                                >,
                            >::new(
                                &ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi,
                                &ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number,
                                &ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumber,
                            ),
                        )
                    };
                if is_valid_conversion && eq((*convert).input_rep.base, RegisterRepresentation::word32().base) {
                    return ConvertUntaggedToJSPrimitiveOp::input::<Word32>(convert);
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>::reduce_truncate_js_primitive_to_word32_or_deopt::<V<JSPrimitive>, V<EagerFrameState>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>, AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>, BlockOriginTrackingReducer, (), AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>, ()>(this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>, input, frame_state, input_requirement, *feedback))
    }

    #[inline]
    pub unsafe fn reduce_change_or_deopt(
        this: *mut Self,
        input: V<Untagged>,
        frame_state: V<EagerFrameState>,
        kind: ChangeOrDeoptOpKind,
        minus_zero_mode: CheckForMinusZeroMode,
        feedback: *const FeedbackSource,
    ) -> V<Untagged> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            if matches!(kind, ChangeOrDeoptOpKind::Float64ToInt32) {
                let mut cst = 0.0f64;
                if (*(*this).matcher).match_float64_constant(V::<Any>::from_v::<Untagged>(input), &raw mut cst)
                    && is_int32_double(cst)
                {
                    return V::from_v::<Word32>(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_constant_i32_block_origin_tracking_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)), rt::f64_to_i32(cst)));
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>::reduce_change_or_deopt::<V<Untagged>, V<EagerFrameState>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>, AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>, BlockOriginTrackingReducer, (), ()>(this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>, input, frame_state, kind, minus_zero_mode, *feedback))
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
                    match AssemblerTurbolevEarlyLoweringReducer::decide_object_is_smi(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this), input) {
                        IsSmiDecision::True => return AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_constant_i32_block_origin_tracking_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)), 1).base,
                        IsSmiDecision::False => return AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_constant_i32_block_origin_tracking_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)), 0).base,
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
                    match AssemblerTurbolevEarlyLoweringReducer::decide_object_is_smi(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this), input) {
                        IsSmiDecision::True => return AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_constant_i32_block_origin_tracking_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)), 0).base,
                        IsSmiDecision::False | IsSmiDecision::Unknown => {}
                    }
                }
                ObjectIsOpKind::Number
                | ObjectIsOpKind::NumberOrUndefined
                | ObjectIsOpKind::NumberFitsInt32
                | ObjectIsOpKind::NumberOrBigInt => {
                    match AssemblerTurbolevEarlyLoweringReducer::decide_object_is_smi(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this), input) {
                        IsSmiDecision::True => return AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_constant_i32_block_origin_tracking_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)), 1).base,
                        IsSmiDecision::False | IsSmiDecision::Unknown => {}
                    }
                }
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>::reduce_object_is::<V<Object>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>, AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>, AssemblerTurbolevEarlyLoweringReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>, BlockOriginTrackingReducer, (), ()>(this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>, input, kind, input_assumptions)
    }

    #[cfg(not(feature = "libv8.so"))]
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
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::word32_signed_add_deopt_on_overflow::<
                                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                    >,
                                    BlockOriginTrackingReducer,
                                    AssemblerTurbolevEarlyLoweringReducer,
                                >(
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
                                3 => return V::<Untagged>::from_v::<Word32>(
                                    AssemblerOpInterfaceSimplifiedOptimizationReducer::js_truncate_float64_to_word32(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerSimplifiedOptimizationReducer,
                                        >(
                                            this
                                        )),
                                        ConstOrV::<Float64, f64>::from_v(ConvertUntaggedToJSPrimitiveOp::input::<
                                            Float64,
                                        >(
                                            convert
                                        )),
                                    ),
                                ),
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
                                AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_select_2::<
                                    SimplifiedOptimizationReducer<
                                        VariableReducer<
                                            EmitProjectionReducer<
                                                ValueNumberingReducer<
                                                    AssemblerOpInterfaceSimplifiedOptimizationReducer,
                                                >,
                                            >,
                                        >,
                                    >,
                                    ExplicitTruncationReducer,
                                    (),
                                    (),
                                    (),
                                    (),
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerSimplifiedOptimizationReducer,
                                    >(this)),
                                    ConstOrV::<Word32, u32>::from_v(
                                        AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_equal(
                                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                                AssemblerSimplifiedOptimizationReducer,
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
                    return V::from_v::<Word32>(AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_constant_i32_explicit_truncation_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)), 0));
                } else {
                    let mut hole = <Tagged<TheHole>>::new();
                    if try_cast::<TaggedHeapObject, Tagged<TheHole>, TheHole, HeapObject, (), (), (), (), (), (), false>(
                        cst.deref_heap_object(),
                        &raw mut hole,
                    ) {
                        // Holes are allowed for InputAssumptions::NumberOrOddballOrHole.
                        // Hole->Undefined->nan->0.
                        return V::from_v::<Word32>(AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_constant_i32_explicit_truncation_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)), 0));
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
                            return V::from_v::<Word32>(AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_constant_i32_explicit_truncation_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)), double_to_int32(HeapNumber::value(heap_number.arrow()))));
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
                                return V::from_v::<Word32>(AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_constant_i32_explicit_truncation_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)), double_to_int32(Oddball::to_number_raw(oddball.arrow()))));
                            }
                        }
                    }
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
        >::reduce_truncate_js_primitive_to_untagged::<
            V<JSPrimitive>,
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
            input,
            kind,
            input_assumptions,
        ))
    }

    #[inline]
    pub unsafe fn reduce_truncate_js_primitive_to_word32_or_deopt(
        this: *mut Self,
        input: V<JSPrimitive>,
        frame_state: V<EagerFrameState>,
        input_requirement: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        feedback: *const FeedbackSource,
    ) -> V<Word32> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            // Fold truncate_js_primitive_to_word32_or_deopt(convert_untagged_to_js_primitive(x))
            // -> x if the conversion kinds are compatible.
            let convert = (*(*this).matcher).try_cast::<ConvertUntaggedToJSPrimitiveOp, { OperationT::<ConvertUntaggedToJSPrimitiveOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v::<JSPrimitive>(input));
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
                            any_of::<
                                tuple<
                                    *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                                    *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                                    *const ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
                                >,
                            >::new(
                                &ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Smi,
                                &ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::Number,
                                &ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind::HeapNumber,
                            ),
                        )
                    };
                if is_valid_conversion && eq((*convert).input_rep.base, RegisterRepresentation::word32().base) {
                    return ConvertUntaggedToJSPrimitiveOp::input::<Word32>(convert);
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
        >::reduce_truncate_js_primitive_to_word32_or_deopt::<
            V<JSPrimitive>,
            V<EagerFrameState>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
            AssemblerSimplifiedOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
            GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
            (),
            AssemblerSimplifiedOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
            (),
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
            >,
            input,
            frame_state,
            input_requirement,
            *feedback,
        ))
    }

    #[inline]
    pub unsafe fn reduce_change_or_deopt(
        this: *mut Self,
        input: V<Untagged>,
        frame_state: V<EagerFrameState>,
        kind: ChangeOrDeoptOpKind,
        minus_zero_mode: CheckForMinusZeroMode,
        feedback: *const FeedbackSource,
    ) -> V<Untagged> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            if matches!(kind, ChangeOrDeoptOpKind::Float64ToInt32) {
                let mut cst = 0.0f64;
                if (*(*this).matcher).match_float64_constant(V::<Any>::from_v::<Untagged>(input), &raw mut cst)
                    && is_int32_double(cst)
                {
                    return V::from_v::<Word32>(AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_constant_i32_explicit_truncation_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)), rt::f64_to_i32(cst)));
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
        >::reduce_change_or_deopt::<
            V<Untagged>,
            V<EagerFrameState>,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
            AssemblerSimplifiedOptimizationReducer,
            GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
            ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>,
            GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>,
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
            >,
            input,
            frame_state,
            kind,
            minus_zero_mode,
            *feedback,
        ))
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
                        return V::<Object>::from_v::<HeapNumber>(
                            AssemblerOpInterfaceSimplifiedOptimizationReducer::convert_int32_to_heap_number::<
                                SimplifiedOptimizationReducer<
                                    VariableReducer<
                                        EmitProjectionReducer<
                                            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
                                        >,
                                    >,
                                >,
                                ExplicitTruncationReducer,
                                (),
                                (),
                                (),
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerSimplifiedOptimizationReducer,
                                >(this)),
                                AssemblerOpInterfaceSimplifiedOptimizationReducer::untag_smi_smi_2::<
                                    SimplifiedOptimizationReducer<
                                        VariableReducer<
                                            EmitProjectionReducer<
                                                ValueNumberingReducer<
                                                    AssemblerOpInterfaceSimplifiedOptimizationReducer,
                                                >,
                                            >,
                                        >,
                                    >,
                                    ExplicitTruncationReducer,
                                    (),
                                    (),
                                    (),
                                    (),
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerSimplifiedOptimizationReducer,
                                    >(this)),
                                    V::<Smi>::cast::<Object>(input),
                                ),
                            ),
                        );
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
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>,
        >::reduce_convert::<
            V<Object>,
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
                    match AssemblerSimplifiedOptimizationReducer::decide_object_is_smi(Self::asm::<AssemblerSimplifiedOptimizationReducer>(this), input) {
                        IsSmiDecision::True => return AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_constant_i32_explicit_truncation_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)), 1).base,
                        IsSmiDecision::False => return AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_constant_i32_explicit_truncation_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)), 0).base,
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
                    match AssemblerSimplifiedOptimizationReducer::decide_object_is_smi(Self::asm::<AssemblerSimplifiedOptimizationReducer>(this), input) {
                        IsSmiDecision::True => return AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_constant_i32_explicit_truncation_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)), 0).base,
                        IsSmiDecision::False | IsSmiDecision::Unknown => {}
                    }
                }
                ObjectIsOpKind::Number
                | ObjectIsOpKind::NumberOrUndefined
                | ObjectIsOpKind::NumberFitsInt32
                | ObjectIsOpKind::NumberOrBigInt => {
                    match AssemblerSimplifiedOptimizationReducer::decide_object_is_smi(Self::asm::<AssemblerSimplifiedOptimizationReducer>(this), input) {
                        IsSmiDecision::True => return AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_constant_i32_explicit_truncation_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerSimplifiedOptimizationReducer>(this)), 1).base,
                        IsSmiDecision::False | IsSmiDecision::Unknown => {}
                    }
                }
            }
        }
        UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>::reduce_object_is::<V<Object>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, AssemblerSimplifiedOptimizationReducer, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, AssemblerSimplifiedOptimizationReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>>, GraphEmitter<StackBottom<AssemblerSimplifiedOptimizationReducer, List1>>, (), ()>(this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>, input, kind, input_assumptions)
    }

    #[cfg(not(feature = "libv8.so"))]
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
                                AssemblerOpInterfaceSimplifiedOptimizationReducer::word32_signed_add_deopt_on_overflow::<
                                    SimplifiedOptimizationReducer<
                                        VariableReducer<
                                            EmitProjectionReducer<
                                                ValueNumberingReducer<
                                                    AssemblerOpInterfaceSimplifiedOptimizationReducer,
                                                >,
                                            >,
                                        >,
                                    >,
                                    ExplicitTruncationReducer,
                                    (),
                                    (),
                                >(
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

rt::forward!(SimplifiedOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>> as ReduceTruncateJsPrimitiveToUntagged<Word, Float>: reduce_truncate_js_primitive_to_untagged(this: *mut Self, input: V<JSPrimitive>, kind: TruncateJSPrimitiveToUntaggedOpUntaggedKind, input_assumptions: TruncateJSPrimitiveToUntaggedOpInputAssumptions) -> V<Untagged> = SimplifiedOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>>::reduce_truncate_js_primitive_to_untagged);
rt::forward!(SimplifiedOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>> as ReduceTruncateJsPrimitiveToWord32OrDeopt<Word32>: reduce_truncate_js_primitive_to_word32_or_deopt(this: *mut Self, input: V<JSPrimitive>, frame_state: V<EagerFrameState>, input_requirement: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, feedback: *const FeedbackSource) -> V<Word32> = SimplifiedOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>>::reduce_truncate_js_primitive_to_word32_or_deopt);
rt::forward!(SimplifiedOptimizationReducer<MachineOptimizationReducerGraphEmitter> as ReduceTruncateJsPrimitiveToWord32OrDeopt<Word32>: reduce_truncate_js_primitive_to_word32_or_deopt(this: *mut Self, input: V<JSPrimitive>, frame_state: V<EagerFrameState>, input_requirement: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind, feedback: *const FeedbackSource) -> V<Word32> = SimplifiedOptimizationReducer::<MachineOptimizationReducerGraphEmitter>::reduce_truncate_js_primitive_to_word32_or_deopt);
rt::forward!(SimplifiedOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>> as ReduceChangeOrDeopt: reduce_change_or_deopt(this: *mut Self, input: V<Untagged>, frame_state: V<EagerFrameState>, kind: ChangeOrDeoptOpKind, minus_zero_mode: CheckForMinusZeroMode, feedback: *const FeedbackSource) -> V<Untagged> = SimplifiedOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>>::reduce_change_or_deopt);
rt::forward!(SimplifiedOptimizationReducer<MachineOptimizationReducerGraphEmitter> as ReduceChangeOrDeopt: reduce_change_or_deopt(this: *mut Self, input: V<Untagged>, frame_state: V<EagerFrameState>, kind: ChangeOrDeoptOpKind, minus_zero_mode: CheckForMinusZeroMode, feedback: *const FeedbackSource) -> V<Untagged> = SimplifiedOptimizationReducer::<MachineOptimizationReducerGraphEmitter>::reduce_change_or_deopt);
rt::forward!(SimplifiedOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>> as ReduceConvert: reduce_convert(this: *mut Self, input: V<Object>, from: ConvertOpKind, to: ConvertOpKind) -> V<Object> = SimplifiedOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>>::reduce_convert);
rt::forward!(SimplifiedOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>> as ReduceObjectIs<OpIndex>: reduce_object_is(this: *mut Self, input: V<Object>, kind: ObjectIsOpKind, input_assumptions: ObjectIsOpInputAssumptions) -> OpIndex = SimplifiedOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>>::reduce_object_is);
rt::forward!(SimplifiedOptimizationReducer<MachineOptimizationReducerGraphEmitter> as ReduceObjectIs<OpIndex>: reduce_object_is(this: *mut Self, input: V<Object>, kind: ObjectIsOpKind, input_assumptions: ObjectIsOpInputAssumptions) -> OpIndex = SimplifiedOptimizationReducer::<MachineOptimizationReducerGraphEmitter>::reduce_object_is);
rt::forward!(SimplifiedOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>> as ReduceWordBinopDeoptOnOverflow: reduce_word_binop_deopt_on_overflow(this: *mut Self, left: V<Word>, right: V<Word>, frame_state: V<EagerFrameState>, kind: WordBinopDeoptOnOverflowOpKind, rep: WordRepresentation, feedback: FeedbackSource, mode: CheckForMinusZeroMode) -> V<Word> = SimplifiedOptimizationReducer::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmInJSInliningReducer>>>::reduce_word_binop_deopt_on_overflow);
rt::forward!(SimplifiedOptimizationReducer<MachineOptimizationReducerGraphEmitter> as ReduceWordBinopDeoptOnOverflow: reduce_word_binop_deopt_on_overflow(this: *mut Self, left: V<Word>, right: V<Word>, frame_state: V<EagerFrameState>, kind: WordBinopDeoptOnOverflowOpKind, rep: WordRepresentation, feedback: FeedbackSource, mode: CheckForMinusZeroMode) -> V<Word> = SimplifiedOptimizationReducer::<MachineOptimizationReducerGraphEmitter>::reduce_word_binop_deopt_on_overflow);

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/simplified_optimization_reducer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
