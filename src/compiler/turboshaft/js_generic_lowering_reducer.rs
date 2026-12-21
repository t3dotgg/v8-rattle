// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/js-generic-lowering-reducer.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::tuple::TupleV;
use crate::src::base::strong_alias::LazyDeoptOnThrow;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, ConditionWithHint, Label, LabelBase, LabelBaseLikelyness,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{
    AddArguments, AddArguments_10, AddArguments_11, AddArguments_12, AddArguments_13, AddArguments_14, AddArguments_15,
    AddArguments_16, AddArguments_17, AddArguments_18, AddArguments_2, AddArguments_3, AddArguments_4, AddArguments_5,
    AddArguments_6, AddArguments_7, AddArguments_8, AddArguments_9, BitwiseAnd, BitwiseNot, BitwiseNotArguments,
    BitwiseNotArguments_2, BitwiseNotArguments_3, BitwiseNotArguments_4, BitwiseOr, BitwiseXor, BuiltinAdd,
    BuiltinDecrement, BuiltinDivide, BuiltinEqual, BuiltinExponentiate, BuiltinIncrement, BuiltinModulus,
    BuiltinMultiply, BuiltinNegate, BuiltinSubtract, GreaterThan, GreaterThanOrEqual, LessThan, LessThanOrEqual,
    ShiftLeft, ShiftRight, ShiftRightLogical, StrictEqual, ToNumber, ToNumberArguments, ToNumeric, ToNumericArguments,
};
use crate::src::compiler::turboshaft::dataview_lowering_reducer::DataViewLoweringReducer;
use crate::src::compiler::turboshaft::define_assembler_macros::goto_if_3;
use crate::src::compiler::turboshaft::fast_api_call_lowering_reducer::FastApiCallLoweringReducer;
use crate::src::compiler::turboshaft::index::{LazyFrameState, OpIndex, OptionalV, V};
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
use crate::src::compiler::turboshaft::operations::{
    GenericBinopOpKind, GenericUnopOpKind, ObjectIsOpInputAssumptions, ObjectIsOpKind,
};
use crate::src::compiler::turboshaft::variable_reducer::VariableReducerMachineOptimizationReducerSelectLoweringReducer;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::contexts::Context;
use crate::src::objects::objects::{Object, ObjectConversion};
use crate::src::objects::union::{Number, Numeric};
use rt::{Place as _, Ptr, Text as _};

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
    pub isolate: Ptr<Isolate>,
}

rt::derives!(JSGenericLoweringReducer, base: DataViewLoweringReducer<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>>);

impl JSGenericLoweringReducer {
    #[inline]
    pub unsafe fn construct(&self) {
        DataViewLoweringReducer::<
            MachineLoweringReducer<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >::construct(self);
        self.m().isolate = self.asm().data().isolate();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        DataViewLoweringReducer::<
            MachineLoweringReducer<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >,
        >::destroy(self);
    }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn reduce_generic_binop(
        &self,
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
            GenericBinopOpKind::Add => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).call_builtin_lazy_frame_state_context::<BuiltinAdd, _, Object, { BuiltinAdd::FUNCTION }, { BuiltinAdd::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut AddArguments { left, right }), lazy_deopt_on_throw),
            GenericBinopOpKind::Multiply => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).call_builtin_lazy_frame_state_context::<BuiltinMultiply, _, Object, { BuiltinMultiply::FUNCTION }, { BuiltinMultiply::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut AddArguments_13 { left, right }), lazy_deopt_on_throw),
            GenericBinopOpKind::Subtract => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).call_builtin_lazy_frame_state_context::<BuiltinSubtract, _, Object, { BuiltinSubtract::FUNCTION }, { BuiltinSubtract::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut AddArguments_18 { left, right }), lazy_deopt_on_throw),
            GenericBinopOpKind::Divide => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).call_builtin_lazy_frame_state_context::<BuiltinDivide, _, Object, { BuiltinDivide::FUNCTION }, { BuiltinDivide::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut AddArguments_5 { left, right }), lazy_deopt_on_throw),
            GenericBinopOpKind::Modulus => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).call_builtin_lazy_frame_state_context::<BuiltinModulus, _, Object, { BuiltinModulus::FUNCTION }, { BuiltinModulus::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut AddArguments_12 { left, right }), lazy_deopt_on_throw),
            GenericBinopOpKind::Exponentiate => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).call_builtin_lazy_frame_state_context::<BuiltinExponentiate, _, Object, { BuiltinExponentiate::FUNCTION }, { BuiltinExponentiate::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut AddArguments_7 { left, right }), lazy_deopt_on_throw),
            GenericBinopOpKind::BitwiseAnd => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).call_builtin_lazy_frame_state_context::<BitwiseAnd, _, Object, { BitwiseAnd::FUNCTION }, { BitwiseAnd::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut AddArguments_2 { left, right }), lazy_deopt_on_throw),
            GenericBinopOpKind::BitwiseOr => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).call_builtin_lazy_frame_state_context::<BitwiseOr, _, Object, { BitwiseOr::FUNCTION }, { BitwiseOr::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut AddArguments_3 { left, right }), lazy_deopt_on_throw),
            GenericBinopOpKind::BitwiseXor => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).call_builtin_lazy_frame_state_context::<BitwiseXor, _, Object, { BitwiseXor::FUNCTION }, { BitwiseXor::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut AddArguments_4 { left, right }), lazy_deopt_on_throw),
            GenericBinopOpKind::ShiftLeft => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).call_builtin_lazy_frame_state_context::<ShiftLeft, _, Object, { ShiftLeft::FUNCTION }, { ShiftLeft::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut AddArguments_14 { left, right }), lazy_deopt_on_throw),
            GenericBinopOpKind::ShiftRight => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).call_builtin_lazy_frame_state_context::<ShiftRight, _, Object, { ShiftRight::FUNCTION }, { ShiftRight::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut AddArguments_15 { left, right }), lazy_deopt_on_throw),
            GenericBinopOpKind::ShiftRightLogical => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).call_builtin_lazy_frame_state_context::<ShiftRightLogical, _, Object, { ShiftRightLogical::FUNCTION }, { ShiftRightLogical::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut AddArguments_16 { left, right }), lazy_deopt_on_throw),
            GenericBinopOpKind::Equal => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).call_builtin_lazy_frame_state_context::<BuiltinEqual, _, Object, { BuiltinEqual::FUNCTION }, { BuiltinEqual::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut AddArguments_6 { left, right }), lazy_deopt_on_throw),
            GenericBinopOpKind::StrictEqual => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).call_builtin_lazy_frame_state_context::<StrictEqual, _, Object, { StrictEqual::FUNCTION }, { StrictEqual::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut AddArguments_17 { left, right }), lazy_deopt_on_throw),
            GenericBinopOpKind::LessThan => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).call_builtin_lazy_frame_state_context::<LessThan, _, Object, { LessThan::FUNCTION }, { LessThan::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut AddArguments_10 { left, right }), lazy_deopt_on_throw),
            GenericBinopOpKind::LessThanOrEqual => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).call_builtin_lazy_frame_state_context::<LessThanOrEqual, _, Object, { LessThanOrEqual::FUNCTION }, { LessThanOrEqual::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut AddArguments_11 { left, right }), lazy_deopt_on_throw),
            GenericBinopOpKind::GreaterThan => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).call_builtin_lazy_frame_state_context::<GreaterThan, _, Object, { GreaterThan::FUNCTION }, { GreaterThan::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut AddArguments_8 { left, right }), lazy_deopt_on_throw),
            GenericBinopOpKind::GreaterThanOrEqual => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).call_builtin_lazy_frame_state_context::<GreaterThanOrEqual, _, Object, { GreaterThanOrEqual::FUNCTION }, { GreaterThanOrEqual::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut AddArguments_9 { left, right }), lazy_deopt_on_throw),
        }
    }

    #[inline]
    pub unsafe fn reduce_generic_unop(
        &self,
        input: V<Object>,
        frame_state: V<LazyFrameState>,
        context: V<Context>,
        kind: GenericUnopOpKind,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> V<Object> {
        match kind {
            GenericUnopOpKind::BitwiseNot => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).call_builtin_lazy_frame_state_context::<BitwiseNot, _, Object, { BitwiseNot::FUNCTION }, { BitwiseNot::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut BitwiseNotArguments { input }), lazy_deopt_on_throw),
            GenericUnopOpKind::Negate => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).call_builtin_lazy_frame_state_context::<BuiltinNegate, _, Object, { BuiltinNegate::FUNCTION }, { BuiltinNegate::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut BitwiseNotArguments_4 { input }), lazy_deopt_on_throw),
            GenericUnopOpKind::Increment => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).call_builtin_lazy_frame_state_context::<BuiltinIncrement, _, Object, { BuiltinIncrement::FUNCTION }, { BuiltinIncrement::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut BitwiseNotArguments_3 { input }), lazy_deopt_on_throw),
            GenericUnopOpKind::Decrement => rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).call_builtin_lazy_frame_state_context::<BuiltinDecrement, _, Object, { BuiltinDecrement::FUNCTION }, { BuiltinDecrement::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut BitwiseNotArguments_2 { input }), lazy_deopt_on_throw),
        }
    }

    #[inline]
    pub unsafe fn reduce_to_number_or_numeric(
        &self,
        input: V<Object>,
        frame_state: V<LazyFrameState>,
        context: V<Context>,
        kind: ObjectConversion,
        lazy_deopt_on_throw: LazyDeoptOnThrow,
    ) -> OpIndex {
        rt::object!(
            done = Label::<LabelBase<false, Object>>::construct_object(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // Avoid builtin call for Smis and HeapNumbers.
        goto_if_3!(
            self,
            ConditionWithHint::new(
                rt::base_after!(
                    self.asm(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .object_is(input, ObjectIsOpKind::Number, ObjectIsOpInputAssumptions::None),
                BranchHint::None
            ),
            done,
            input,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        );
        match kind {
            ObjectConversion::ToNumber => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).control_flow_helper_goto(done, Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, Number>(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).call_builtin_lazy_frame_state_context::<ToNumber, ToNumberArguments, Number, { ToNumber::FUNCTION }, { ToNumber::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut ToNumberArguments { input }), lazy_deopt_on_throw))));
            }
            ObjectConversion::ToNumeric => {
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).control_flow_helper_goto(done, Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, Numeric>(rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).call_builtin_lazy_frame_state_context::<ToNumeric, ToNumericArguments, Numeric, { ToNumeric::FUNCTION }, { ToNumeric::CAN_TRIGGER_LAZY_DEOPT }>(OptionalV::from_v(frame_state), context, Ptr::to(&mut ToNumericArguments { input }), lazy_deopt_on_throw))));
            }
        }
        let result = rt::base_after!(
            self.asm(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .control_flow_helper_bind(done, SourceLocation::current_if_debug())
        .parts()
        .1;
        result.base
    }
}
