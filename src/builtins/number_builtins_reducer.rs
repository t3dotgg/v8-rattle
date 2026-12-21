// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/number-builtins-reducer-inl.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::tuple::TupleV;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::AssemblerBytecodeHandlerReducer;
use crate::src::codegen::turboshaft_builtins_assembler::{BuiltinsReducer, FeedbackCollectorReducer};
use crate::src::common::globals::{BinaryOperationFeedbackType, BranchHint};
use crate::src::common::operation::Operation;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer, ConditionWithHint,
    ControlFlowHelperIfStateBytecodeHandlerReducer, Label, LabelBase, LabelBaseLikelyness,
};
use crate::src::compiler::turboshaft::index::{ConstOrV, V, Word32};
use crate::src::compiler::turboshaft::runtime_call_descriptors::{BigIntUnaryOpArguments, RuntimeBigIntUnaryOp};
use crate::src::execution::isolate::Isolate;
use crate::src::interpreter::interpreter_generator_tsa::BytecodeHandlerReducer;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::contexts::Context;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::Number;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberBuiltinsReducer {
    pub base: BytecodeHandlerReducer,
    pub isolate: Ptr<Isolate>,
}

rt::derives!(NumberBuiltinsReducer, base: BytecodeHandlerReducer);

impl NumberBuiltinsReducer {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeHandlerReducer::construct(self);
        self.m().isolate = self.asm().data().isolate();
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeHandlerReducer::destroy(self); }

    #[inline]
    pub unsafe fn asm(&self) -> Ptr<AssemblerBytecodeHandlerReducer> {
        self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast()
    }

    #[inline]
    pub unsafe fn bitwise_not(&self, context: V<Context>, input: V<Object>) -> V<Object> {
        rt::object!(
            done = Label::<LabelBase<false, Object>>::construct_variable_reducer(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            if_number = Label::<LabelBase<false, Word32>>::construct_variable_reducer(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::object!(
            if_bigint = Label::<LabelBase<false, BigInt>>::construct_variable_reducer(
                self.p(),
                LabelBaseLikelyness::Unknown,
                SourceLocation::current_if_debug()
            )
        );
        rt::base_after!(self.asm(), AssemblerData, BuiltinsReducer).tagged_to_word32_or_bigint_impl(
            context,
            input,
            StrongAlias::new(false),
            if_number,
            if_bigint,
            Ptr::null(),
        );
        // Number case.
        let w32 = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
            .control_flow_helper_bind(if_number, SourceLocation::current_if_debug())
            .parts()
            .1;
        let temp = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
            .convert_int32_to_number(
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .word32_bitwise_not(ConstOrV::from_v(w32)),
            );
        {
            let mut state = rt::room!(ControlFlowHelperIfStateBytecodeHandlerReducer);
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                .control_flow_helper_bind_if(
                    ConditionWithHint::new(
                        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                            .is_smi(V::<Object>::from_v_number(temp)),
                        BranchHint::None,
                    ),
                    state.p(),
                )
            {
                rt::base_after!(self.asm(), AssemblerData, FeedbackCollectorReducer)
                    .combine_feedback(BinaryOperationFeedbackType::SignedSmall as i32);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            if rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                .control_flow_helper_bind_else(state.p())
            {
                rt::base_after!(self.asm(), AssemblerData, FeedbackCollectorReducer)
                    .combine_feedback(BinaryOperationFeedbackType::Number as i32);
                rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                    .control_flow_helper_finish_if_block(state.p());
            }
            rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
                .control_flow_helper_end_if(state.p());
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
            .control_flow_helper_goto(done, Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, Number>(temp)));
        // BigInt case.
        let bigint_value = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
            .control_flow_helper_bind(if_bigint, SourceLocation::current_if_debug())
            .parts()
            .1;
        if FeedbackCollectorReducer::has_feedback_collector() {
            // Feedback has been set already in `tagged_to_word32_or_bigint_impl`.
        }
        rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).control_flow_helper_goto(done, Ptr::to(&mut TupleV::<V<Object>>::from_value_2::<_, BigInt>(rt::base_after!(self.asm(), AssemblerData, BuiltinsReducer).call_runtime::<RuntimeBigIntUnaryOp, BigIntUnaryOpArguments, BigInt, { RuntimeBigIntUnaryOp::FUNCTION as i32 }, { RuntimeBigIntUnaryOp::CAN_TRIGGER_LAZY_DEOPT }>(context, Ptr::to(&mut BigIntUnaryOpArguments { x: bigint_value, opcode: rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer).smi_constant(Smi::from_enum_operation(Operation::BitwiseNot)) })))));
        let result = rt::base_after!(self.asm(), AssemblerData, AssemblerOpInterfaceBytecodeHandlerReducer)
            .control_flow_helper_bind(done, SourceLocation::current_if_debug())
            .parts()
            .1;
        result
    }
}
