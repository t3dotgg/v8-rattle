// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/js-generic-lowering-reducer.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::tuple::{TupleBoolV, TupleV};
use crate::src::base::strong_alias::LazyDeoptOnThrow;
use crate::src::base::template_meta_programming::list::List1MachineLoweringReducer;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::turboshaft::assembler::{
    Asm, AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, ConditionWithHint, Label, LabelBase, LabelBaseLikelyness,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{
    AddArguments, AddArguments_10, AddArguments_11, AddArguments_12, AddArguments_13, AddArguments_14, AddArguments_15,
    AddArguments_16, AddArguments_17, AddArguments_18, AddArguments_2, AddArguments_3, AddArguments_4, AddArguments_5,
    AddArguments_6, AddArguments_7, AddArguments_8, AddArguments_9, BitwiseAnd, BitwiseNot, BitwiseNotArguments,
    BitwiseNotArguments_2, BitwiseNotArguments_3, BitwiseNotArguments_4, BitwiseOr, BitwiseXor, BuiltinAdd,
    BuiltinDecrement, BuiltinDivide, BuiltinEqual, BuiltinExponentiate, BuiltinIncrement, BuiltinModulus,
    BuiltinMultiply, BuiltinNegate, BuiltinSubtract, GreaterThan, GreaterThanOrEqual, LessThan, LessThanOrEqual,
    ShiftLeft, ShiftRight, ShiftRightLogical, StrictEqual, ToNumberArguments, ToNumericArguments,
};
use crate::src::compiler::turboshaft::dataview_lowering_reducer::DataViewLoweringReducer;
use crate::src::compiler::turboshaft::fast_api_call_lowering_reducer::FastApiCallLoweringReducer;
use crate::src::compiler::turboshaft::index::{LazyFrameState, OpIndex, OptionalV, V};
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
use crate::src::compiler::turboshaft::operations::{
    GenericBinopOpKind, GenericUnopOpKind, ObjectIsOpInputAssumptions, ObjectIsOpKind,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducerMachineOptimizationReducerSelectLoweringReducer;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::contexts::Context;
use crate::src::objects::objects::{Object, ObjectConversion};
use crate::src::objects::union::{Number, Numeric};

// JSGenericLowering lowers JS operators to generic builtin calls (possibly with
// some small inlined fast paths).
//
// It should run after SimplifiedLowering, which should have already replaced
// most of the JS operations with lower levels (Simplified or Machine) more
// specialized operations. However, SimplifiedLowering won't be able to remove
// all JS operators; the remaining JS operations will thus be replaced by
// builtin calls here in JSGenericLowering.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGenericLoweringReducer {
    pub base: DataViewLoweringReducer<
        MachineLoweringReducer<
            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
        >,
    >,
    pub isolate: *mut Isolate,
}

impl JSGenericLoweringReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DataViewLoweringReducer::construct::<
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            List1MachineLoweringReducer,
        >(
            this as *mut DataViewLoweringReducer<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
            >,
        );
        (*this).isolate =
            PipelineData::isolate(AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::data(Self::asm(this)));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DataViewLoweringReducer::destroy(
            this as *mut DataViewLoweringReducer<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
            >,
        );
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerWasmLoweringReducerStringEscapeAnalysisReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>())
            as *mut AssemblerWasmLoweringReducerStringEscapeAnalysisReducer
    }

    #[inline]
    pub unsafe fn reduce_generic_binop(
        this: *mut Self,
        left: V<Object>,
        right: V<Object>,
        frame_state: V<LazyFrameState>,
        context: V<Context>,
        kind: GenericBinopOpKind,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> V<Object> {
        // Note that we're **not** calling the __WithFeedback variants of the
        // generic builtins, on purpose. There have been several experiments with
        // this in the past, and we always concluded that it wasn't worth it. The
        // latest experiment was ended with this commit:
        // https://crrev.com/c/4110858.
        match kind {
            GenericBinopOpKind::Add => AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context::<BuiltinAdd, _, Object, { BuiltinAdd::FUNCTION }, { BuiltinAdd::CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::from_v(frame_state), context, &AddArguments { left, right }, lazy_deopt_on_throw),
            GenericBinopOpKind::Multiply => AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context::<BuiltinMultiply, _, Object, { BuiltinMultiply::FUNCTION }, { BuiltinMultiply::CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::from_v(frame_state), context, &AddArguments_13 { left, right }, lazy_deopt_on_throw),
            GenericBinopOpKind::Subtract => AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context::<BuiltinSubtract, _, Object, { BuiltinSubtract::FUNCTION }, { BuiltinSubtract::CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::from_v(frame_state), context, &AddArguments_18 { left, right }, lazy_deopt_on_throw),
            GenericBinopOpKind::Divide => AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context::<BuiltinDivide, _, Object, { BuiltinDivide::FUNCTION }, { BuiltinDivide::CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::from_v(frame_state), context, &AddArguments_5 { left, right }, lazy_deopt_on_throw),
            GenericBinopOpKind::Modulus => AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context::<BuiltinModulus, _, Object, { BuiltinModulus::FUNCTION }, { BuiltinModulus::CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::from_v(frame_state), context, &AddArguments_12 { left, right }, lazy_deopt_on_throw),
            GenericBinopOpKind::Exponentiate => AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context::<BuiltinExponentiate, _, Object, { BuiltinExponentiate::FUNCTION }, { BuiltinExponentiate::CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::from_v(frame_state), context, &AddArguments_7 { left, right }, lazy_deopt_on_throw),
            GenericBinopOpKind::BitwiseAnd => AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context::<BitwiseAnd, _, Object, { BitwiseAnd::FUNCTION }, { BitwiseAnd::CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::from_v(frame_state), context, &AddArguments_2 { left, right }, lazy_deopt_on_throw),
            GenericBinopOpKind::BitwiseOr => AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context::<BitwiseOr, _, Object, { BitwiseOr::FUNCTION }, { BitwiseOr::CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::from_v(frame_state), context, &AddArguments_3 { left, right }, lazy_deopt_on_throw),
            GenericBinopOpKind::BitwiseXor => AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context::<BitwiseXor, _, Object, { BitwiseXor::FUNCTION }, { BitwiseXor::CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::from_v(frame_state), context, &AddArguments_4 { left, right }, lazy_deopt_on_throw),
            GenericBinopOpKind::ShiftLeft => AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context::<ShiftLeft, _, Object, { ShiftLeft::FUNCTION }, { ShiftLeft::CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::from_v(frame_state), context, &AddArguments_14 { left, right }, lazy_deopt_on_throw),
            GenericBinopOpKind::ShiftRight => AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context::<ShiftRight, _, Object, { ShiftRight::FUNCTION }, { ShiftRight::CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::from_v(frame_state), context, &AddArguments_15 { left, right }, lazy_deopt_on_throw),
            GenericBinopOpKind::ShiftRightLogical => AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context::<ShiftRightLogical, _, Object, { ShiftRightLogical::FUNCTION }, { ShiftRightLogical::CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::from_v(frame_state), context, &AddArguments_16 { left, right }, lazy_deopt_on_throw),
            GenericBinopOpKind::Equal => AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context::<BuiltinEqual, _, Object, { BuiltinEqual::FUNCTION }, { BuiltinEqual::CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::from_v(frame_state), context, &AddArguments_6 { left, right }, lazy_deopt_on_throw),
            GenericBinopOpKind::StrictEqual => AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context::<StrictEqual, _, Object, { StrictEqual::FUNCTION }, { StrictEqual::CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::from_v(frame_state), context, &AddArguments_17 { left, right }, lazy_deopt_on_throw),
            GenericBinopOpKind::LessThan => AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context::<LessThan, _, Object, { LessThan::FUNCTION }, { LessThan::CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::from_v(frame_state), context, &AddArguments_10 { left, right }, lazy_deopt_on_throw),
            GenericBinopOpKind::LessThanOrEqual => AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context::<LessThanOrEqual, _, Object, { LessThanOrEqual::FUNCTION }, { LessThanOrEqual::CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::from_v(frame_state), context, &AddArguments_11 { left, right }, lazy_deopt_on_throw),
            GenericBinopOpKind::GreaterThan => AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context::<GreaterThan, _, Object, { GreaterThan::FUNCTION }, { GreaterThan::CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::from_v(frame_state), context, &AddArguments_8 { left, right }, lazy_deopt_on_throw),
            GenericBinopOpKind::GreaterThanOrEqual => AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context::<GreaterThanOrEqual, _, Object, { GreaterThanOrEqual::FUNCTION }, { GreaterThanOrEqual::CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::from_v(frame_state), context, &AddArguments_9 { left, right }, lazy_deopt_on_throw),
        }
    }

    #[inline]
    pub unsafe fn reduce_generic_unop(
        this: *mut Self,
        input: V<Object>,
        frame_state: V<LazyFrameState>,
        context: V<Context>,
        kind: GenericUnopOpKind,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> V<Object> {
        match kind {
            GenericUnopOpKind::BitwiseNot => AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context::<BitwiseNot, _, Object, { BitwiseNot::FUNCTION }, { BitwiseNot::CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::from_v(frame_state), context, &BitwiseNotArguments { input }, lazy_deopt_on_throw),
            GenericUnopOpKind::Negate => AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context::<BuiltinNegate, _, Object, { BuiltinNegate::FUNCTION }, { BuiltinNegate::CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::from_v(frame_state), context, &BitwiseNotArguments_4 { input }, lazy_deopt_on_throw),
            GenericUnopOpKind::Increment => AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context::<BuiltinIncrement, _, Object, { BuiltinIncrement::FUNCTION }, { BuiltinIncrement::CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::from_v(frame_state), context, &BitwiseNotArguments_3 { input }, lazy_deopt_on_throw),
            GenericUnopOpKind::Decrement => AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_lazy_frame_state_context::<BuiltinDecrement, _, Object, { BuiltinDecrement::FUNCTION }, { BuiltinDecrement::CAN_TRIGGER_LAZY_DEOPT }>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::from_v(frame_state), context, &BitwiseNotArguments_2 { input }, lazy_deopt_on_throw),
        }
    }

    #[inline]
    pub unsafe fn reduce_to_number_or_numeric(
        this: *mut Self,
        input: V<Object>,
        frame_state: V<LazyFrameState>,
        context: V<Context>,
        kind: ObjectConversion,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> OpIndex {
        rt::object!(
            Label<LabelBase<false, Object>>,
            done = Label::<LabelBase<false, Object>>::construct::<
                Self,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            >(this, LabelBaseLikelyness::Unknown, SourceLocation::current_if_debug())
        );
        // Avoid builtin call for Smis and HeapNumbers.
        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto_if::<
            _,
            *const TupleV<V<Object>>,
            TupleV<V<Object>>,
            TupleV<V<Object>>,
            (),
            (),
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
            ConditionWithHint::new(
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::object_is(
                    rt::base_after::<AssemblerData, _, _>(Self::asm(this)),
                    input,
                    ObjectIsOpKind::Number,
                    ObjectIsOpInputAssumptions::None,
                ),
                BranchHint::None,
            ),
            done,
            &TupleV::from_value(input),
        );
        match kind {
            ObjectConversion::ToNumber => {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleV<V<Object>>, TupleV<V<Object>>, TupleV<V<Object>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<Object>>::from_value_2::<_, Number>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_by_pointer_lazy_frame_state_to_number_arguments(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::from_v(frame_state), context, &ToNumberArguments { input }, lazy_deopt_on_throw)));
            }
            ObjectConversion::ToNumeric => {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_goto::<_, *const TupleV<V<Object>>, TupleV<V<Object>>, TupleV<V<Object>>, (), (), List1MachineLoweringReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, &TupleV::<V<Object>>::from_value_2::<_, Numeric>(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::call_builtin_by_pointer_lazy_frame_state_to_numeric_arguments(rt::base_after::<AssemblerData, _, _>(Self::asm(this)), OptionalV::from_v(frame_state), context, &ToNumericArguments { input }, lazy_deopt_on_throw)));
            }
        }
        let result = AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind::<
            _,
            TupleBoolV<V<Object>>,
            List1MachineLoweringReducer,
        >(
            rt::base_after::<AssemblerData, _, _>(Self::asm(this)), done, SourceLocation::current_if_debug()
        )
        .parts()
        .1;
        result.base
    }
}

rt::forward!(JSGenericLoweringReducer as Asm<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>: asm(this: *mut Self) -> *mut AssemblerWasmLoweringReducerStringEscapeAnalysisReducer = Self::asm);
