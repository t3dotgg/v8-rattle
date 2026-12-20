// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/js-generic-lowering-reducer.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::tuple::{TupleObjectV, tuple};
use crate::opaque::LazyDeoptOnThrowTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::number_builtins_reducer::Asm;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, ConditionWithHint,
    GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer, Label, LabelBase, LabelBaseLikelyness, ReducerBase,
};
use crate::src::compiler::turboshaft::builtin_call_descriptors::{
    AddArguments, AddArguments_10, AddArguments_11, AddArguments_12, AddArguments_13, AddArguments_14, AddArguments_15,
    AddArguments_16, AddArguments_17, AddArguments_18, AddArguments_2, AddArguments_3, AddArguments_4, AddArguments_5,
    AddArguments_6, AddArguments_7, AddArguments_8, AddArguments_9, BitwiseNotArguments, BitwiseNotArguments_2,
    BitwiseNotArguments_3, BitwiseNotArguments_4, ToNumberArguments, ToNumericArguments,
};
use crate::src::compiler::turboshaft::dataview_lowering_reducer::DataViewLoweringReducer;
use crate::src::compiler::turboshaft::index::{LazyFrameState, OpIndex, OptionalV, V, VNumber};
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducerAssemblerOpInterface;
use crate::src::compiler::turboshaft::operations::{
    GenericBinopOpKind, GenericUnopOpKind, ObjectIsOpInputAssumptions, ObjectIsOpKind,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::objects::{Object, ObjectConversion};
use crate::src::objects::smi::Smi;
use crate::src::objects::union::{Union, UnionHeapNumberBigInt_4};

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
    pub base: DataViewLoweringReducer<MachineLoweringReducerAssemblerOpInterface>,
    pub isolate: *mut Isolate,
}

impl JSGenericLoweringReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DataViewLoweringReducer::<MachineLoweringReducerAssemblerOpInterface>::construct::<
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
        >(this as *mut DataViewLoweringReducer<MachineLoweringReducerAssemblerOpInterface>);
        (*this).isolate =
            PipelineData::isolate(AssemblerWasmLoweringReducerStringEscapeAnalysisReducer::data(Self::asm(this)));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DataViewLoweringReducer::<MachineLoweringReducerAssemblerOpInterface>::destroy(
            this as *mut DataViewLoweringReducer<MachineLoweringReducerAssemblerOpInterface>,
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
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> V<Object> {
        // Note that we're **not** calling the __WithFeedback variants of the
        // generic builtins, on purpose. There have been several experiments with
        // this in the past, and we always concluded that it wasn't worth it. The
        // latest experiment was ended with this commit:
        // https://crrev.com/c/4110858.
        match kind {
            GenericBinopOpKind::Add => AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::call_builtin_lazy_frame_state_context_builtin_add(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                OptionalV::<LazyFrameState>::from_v(frame_state),
                context,
                &AddArguments { left, right },
                lazy_deopt_on_throw,
            ),
            GenericBinopOpKind::Multiply => AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::call_builtin_lazy_frame_state_context_builtin_multiply(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                OptionalV::<LazyFrameState>::from_v(frame_state),
                context,
                &AddArguments_13 { left, right },
                lazy_deopt_on_throw,
            ),
            GenericBinopOpKind::Subtract => AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::call_builtin_lazy_frame_state_context_builtin_subtract(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                OptionalV::<LazyFrameState>::from_v(frame_state),
                context,
                &AddArguments_18 { left, right },
                lazy_deopt_on_throw,
            ),
            GenericBinopOpKind::Divide => AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::call_builtin_lazy_frame_state_context_builtin_divide(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                OptionalV::<LazyFrameState>::from_v(frame_state),
                context,
                &AddArguments_5 { left, right },
                lazy_deopt_on_throw,
            ),
            GenericBinopOpKind::Modulus => AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::call_builtin_lazy_frame_state_context_builtin_modulus(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                OptionalV::<LazyFrameState>::from_v(frame_state),
                context,
                &AddArguments_12 { left, right },
                lazy_deopt_on_throw,
            ),
            GenericBinopOpKind::Exponentiate => AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::call_builtin_lazy_frame_state_context_builtin_exponentiate(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                OptionalV::<LazyFrameState>::from_v(frame_state),
                context,
                &AddArguments_7 { left, right },
                lazy_deopt_on_throw,
            ),
            GenericBinopOpKind::BitwiseAnd => AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::call_builtin_lazy_frame_state_context_bitwise_and(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                OptionalV::<LazyFrameState>::from_v(frame_state),
                context,
                &AddArguments_2 { left, right },
                lazy_deopt_on_throw,
            ),
            GenericBinopOpKind::BitwiseOr => AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::call_builtin_lazy_frame_state_context_bitwise_or(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                OptionalV::<LazyFrameState>::from_v(frame_state),
                context,
                &AddArguments_3 { left, right },
                lazy_deopt_on_throw,
            ),
            GenericBinopOpKind::BitwiseXor => AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::call_builtin_lazy_frame_state_context_bitwise_xor(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                OptionalV::<LazyFrameState>::from_v(frame_state),
                context,
                &AddArguments_4 { left, right },
                lazy_deopt_on_throw,
            ),
            GenericBinopOpKind::ShiftLeft => AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::call_builtin_lazy_frame_state_context_shift_left(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                OptionalV::<LazyFrameState>::from_v(frame_state),
                context,
                &AddArguments_14 { left, right },
                lazy_deopt_on_throw,
            ),
            GenericBinopOpKind::ShiftRight => AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::call_builtin_lazy_frame_state_context_shift_right(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                OptionalV::<LazyFrameState>::from_v(frame_state),
                context,
                &AddArguments_15 { left, right },
                lazy_deopt_on_throw,
            ),
            GenericBinopOpKind::ShiftRightLogical => AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::call_builtin_lazy_frame_state_context_shift_right_logical(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                OptionalV::<LazyFrameState>::from_v(frame_state),
                context,
                &AddArguments_16 { left, right },
                lazy_deopt_on_throw,
            ),
            GenericBinopOpKind::Equal => AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::call_builtin_lazy_frame_state_context_builtin_equal(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                OptionalV::<LazyFrameState>::from_v(frame_state),
                context,
                &AddArguments_6 { left, right },
                lazy_deopt_on_throw,
            ),
            GenericBinopOpKind::StrictEqual => AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::call_builtin_lazy_frame_state_context_strict_equal(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                OptionalV::<LazyFrameState>::from_v(frame_state),
                context,
                &AddArguments_17 { left, right },
                lazy_deopt_on_throw,
            ),
            GenericBinopOpKind::LessThan => AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::call_builtin_lazy_frame_state_context_less_than(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                OptionalV::<LazyFrameState>::from_v(frame_state),
                context,
                &AddArguments_10 { left, right },
                lazy_deopt_on_throw,
            ),
            GenericBinopOpKind::LessThanOrEqual => AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::call_builtin_lazy_frame_state_context_less_than_or_equal(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                OptionalV::<LazyFrameState>::from_v(frame_state),
                context,
                &AddArguments_11 { left, right },
                lazy_deopt_on_throw,
            ),
            GenericBinopOpKind::GreaterThan => AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::call_builtin_lazy_frame_state_context_greater_than(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                OptionalV::<LazyFrameState>::from_v(frame_state),
                context,
                &AddArguments_8 { left, right },
                lazy_deopt_on_throw,
            ),
            GenericBinopOpKind::GreaterThanOrEqual => AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::call_builtin_lazy_frame_state_context_greater_than_or_equal(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                OptionalV::<LazyFrameState>::from_v(frame_state),
                context,
                &AddArguments_9 { left, right },
                lazy_deopt_on_throw,
            ),
        }
    }

    #[inline]
    pub unsafe fn reduce_generic_unop(
        this: *mut Self,
        input: V<Object>,
        frame_state: V<LazyFrameState>,
        context: V<Context>,
        kind: GenericUnopOpKind,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> V<Object> {
        match kind {
            GenericUnopOpKind::BitwiseNot => AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::call_builtin_lazy_frame_state_context_bitwise_not(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                OptionalV::<LazyFrameState>::from_v(frame_state),
                context,
                &BitwiseNotArguments { input },
                lazy_deopt_on_throw,
            ),
            GenericUnopOpKind::Negate => AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::call_builtin_lazy_frame_state_context_builtin_negate(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                OptionalV::<LazyFrameState>::from_v(frame_state),
                context,
                &BitwiseNotArguments_4 { input },
                lazy_deopt_on_throw,
            ),
            GenericUnopOpKind::Increment => AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::call_builtin_lazy_frame_state_context_builtin_increment(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                OptionalV::<LazyFrameState>::from_v(frame_state),
                context,
                &BitwiseNotArguments_3 { input },
                lazy_deopt_on_throw,
            ),
            GenericUnopOpKind::Decrement => AssemblerOpInterface::<
                ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::call_builtin_lazy_frame_state_context_builtin_decrement(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                OptionalV::<LazyFrameState>::from_v(frame_state),
                context,
                &BitwiseNotArguments_2 { input },
                lazy_deopt_on_throw,
            ),
        }
    }

    #[inline]
    pub unsafe fn reduce_to_number_or_numeric(
        this: *mut Self,
        input: V<Object>,
        frame_state: V<LazyFrameState>,
        context: V<Context>,
        kind: ObjectConversion,
        lazy_deopt_on_throw: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        rt::object!(
            Label<Object>,
            done = Label::<Object>::construct::<Self, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        // Avoid builtin call for Smis and HeapNumbers.
        AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto_if::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::object_is(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, input, ObjectIsOpKind::Number, ObjectIsOpInputAssumptions::None), BranchHint::None), done, &tuple::<V<Object>>::from_u_2(input));
        match kind {
            ObjectConversion::ToNumber => {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, done, &tuple::<V<Object>>::from_u::<VNumber, Union<Smi, HeapNumber>>(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::call_builtin_lazy_frame_state_context_to_number(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, OptionalV::<LazyFrameState>::from_v(frame_state), context, &ToNumberArguments { input }, lazy_deopt_on_throw)));
            }
            ObjectConversion::ToNumeric => {
                AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_goto::<Label<Object>, *const tuple<V<Object>>, tuple<V<Object>>, tuple<V<Object>>, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, done, &tuple::<V<Object>>::from_u::<V<UnionHeapNumberBigInt_4>, UnionHeapNumberBigInt_4>(AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::call_builtin_lazy_frame_state_context_to_numeric(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, OptionalV::<LazyFrameState>::from_v(frame_state), context, &ToNumericArguments { input }, lazy_deopt_on_throw)));
            }
        }
        let result = AssemblerOpInterface::<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>::control_flow_helper_bind::<Label<Object>, TupleObjectV, LabelBase<false, Object>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterWasmLoweringReducerStringEscapeAnalysisReducer>>, done, SourceLocation::current_if_debug()).parts().1;
        result.base
    }
}

impl Asm<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer> for JSGenericLoweringReducer {
    #[inline(always)]
    unsafe fn asm(this: *mut Self) -> *mut AssemblerWasmLoweringReducerStringEscapeAnalysisReducer {
        JSGenericLoweringReducer::asm(this)
    }
}
