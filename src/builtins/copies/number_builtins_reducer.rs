// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/number-builtins-reducer-inl.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::tuple::{TupleBigIntV, TupleObjectV, TupleWord32VBool, tuple};
use crate::opaque::IsKnownTaggedPointerTag;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::AssemblerBytecodeHandlerReducer;
use crate::src::codegen::turboshaft_builtins_assembler::{BuiltinsReducer, FeedbackCollectorReducer};
use crate::src::common::globals::{BinaryOperationFeedbackType, BranchHint};
use crate::src::common::operation::Operation;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, ConditionWithHint, ControlFlowHelperIfState,
    GraphEmitterBytecodeHandlerReducer, Label, LabelBase, LabelBaseLikelyness, LabelBaseWord32NoLoop, ReducerBase,
};
use crate::src::compiler::turboshaft::index::{ConstOrVWord32, V, VNumber, WordWithBits};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::runtime_call_descriptors::{BigIntUnaryOpArguments, RuntimeBigIntUnaryOp};
use crate::src::execution::isolate::Isolate;
use crate::src::interpreter::interpreter_generator_tsa::BytecodeHandlerReducer;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::Union;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberBuiltinsReducer {
    pub base: BytecodeHandlerReducer,
    pub isolate: *mut Isolate,
}

impl NumberBuiltinsReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeHandlerReducer::construct(this as *mut BytecodeHandlerReducer);
        (*this).isolate = PipelineData::isolate(AssemblerBytecodeHandlerReducer::data(Self::asm(this)));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { BytecodeHandlerReducer::destroy(this as *mut BytecodeHandlerReducer); }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerBytecodeHandlerReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerBytecodeHandlerReducer
    }

    #[inline]
    pub unsafe fn bitwise_not(this: *mut Self, context: V<Context>, input: V<Object>) -> V<Object> {
        rt::object!(
            Label<Object>,
            done = Label::<Object>::construct::<Self, AssemblerBytecodeHandlerReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<WordWithBits<32>>,
            if_number = Label::<WordWithBits<32>>::construct::<Self, AssemblerBytecodeHandlerReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            Label<BigInt>,
            if_bigint = Label::<BigInt>::construct::<Self, AssemblerBytecodeHandlerReducer>(
                this,
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        BuiltinsReducer::tagged_to_word32_or_bigint_impl(
            &raw mut (*Self::asm(this)).base_reducer_stack as *mut BuiltinsReducer,
            context,
            input,
            StrongAlias::<IsKnownTaggedPointerTag, bool>::from_move(false),
            if_number,
            if_bigint,
            std::ptr::null_mut::<Label<BigInt>>(),
        );
        // Number case.
        let w32 = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind::<
            Label<WordWithBits<32>>,
            TupleWord32VBool,
            LabelBaseWord32NoLoop,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            if_number,
            SourceLocation::current_if_debug(),
        )
        .parts()
        .1;
        let temp = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::convert_int32_to_number(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::word32_bitwise_not(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                ConstOrVWord32::from_v(w32),
            ),
        );
        {
            let mut state = rt::room!(ControlFlowHelperIfState<ReducerBase<GraphEmitterBytecodeHandlerReducer>>);
            let mut iteration: i32 = 0;
            let mut bound = false as i32;
            while iteration < 3 {
                if iteration == 2 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_end_if_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                } else if iteration == 0
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind_if(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, ConditionWithHint::new(AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::is_smi(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, V::<Object>::from_v_number(temp)), BranchHint::None), &raw mut state) as i32;
                        bound
                    } != 0
                {
                    FeedbackCollectorReducer::combine_feedback(
                        &raw mut (*Self::asm(this)).base_reducer_stack as *mut FeedbackCollectorReducer,
                        BinaryOperationFeedbackType::SignedSmall as i32,
                    );
                } else if iteration == 1
                    && {
                        bound = AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind_else(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state) as i32;
                        bound
                    } != 0
                {
                    FeedbackCollectorReducer::combine_feedback(
                        &raw mut (*Self::asm(this)).base_reducer_stack as *mut FeedbackCollectorReducer,
                        BinaryOperationFeedbackType::Number as i32,
                    );
                }
                if bound != 0 {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_finish_if_block_bytecode_handler_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>, &raw mut state);
                }
                bound = false as i32;
                iteration += 1;
            }
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<
            Label<Object>,
            *const tuple<V<Object>>,
            tuple<V<Object>>,
            tuple<V<Object>>,
            LabelBase<false, Object>,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            done,
            &tuple::<V<Object>>::from_u::<VNumber, Union<Smi, HeapNumber>>(temp),
        );
        // BigInt case.
        let bigint_value =
            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind::<
                Label<BigInt>,
                TupleBigIntV,
                LabelBase<false, BigInt>,
            >(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                if_bigint,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .1;
        if FeedbackCollectorReducer::has_feedback_collector() {
            // Feedback has been set already in `tagged_to_word32_or_bigint_impl`.
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_goto::<
            Label<Object>,
            *const tuple<V<Object>>,
            tuple<V<Object>>,
            tuple<V<Object>>,
            LabelBase<false, Object>,
        >(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
            done,
            &tuple::<V<Object>>::from_u::<V<BigInt>, BigInt>(BuiltinsReducer::call_runtime::<
                BigIntUnaryOpArguments,
                BigInt,
                { RuntimeBigIntUnaryOp::FUNCTION as i32 },
                RuntimeBigIntUnaryOp,
            >(
                &raw mut (*Self::asm(this)).base_reducer_stack as *mut BuiltinsReducer,
                context,
                &BigIntUnaryOpArguments {
                    x: bigint_value,
                    opcode: AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::smi_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                        Smi::from_enum_operation(Operation::BitwiseNot),
                    ),
                },
            )),
        );
        let result =
            AssemblerOpInterface::<ReducerBase<GraphEmitterBytecodeHandlerReducer>>::control_flow_helper_bind::<
                Label<Object>,
                TupleObjectV,
                LabelBase<false, Object>,
            >(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBytecodeHandlerReducer>>,
                done,
                SourceLocation::current_if_debug(),
            )
            .parts()
            .1;
        result
    }
}
